// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A root budget gives back kept memory on the thread that reserves, and for written
//! files that may wait for the drive (`everygraph_io::PAGES`). The wait holds no lock of
//! the call that reserves: its other reservations and releases go on meanwhile. Here,
//! because the core's tests start no threads.

#![forbid(unsafe_code)]

use std::alloc::Global;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use everygraph_core::{Budget, Kept, Memory, MemoryKind, Pages};

const ANON: MemoryKind = MemoryKind::Anonymous;

/// Kept bytes whose `give_back` waits until another thread of the same call has
/// released: a stand-in for a writeback that waits for the drive.
struct Waiting {
    kept: AtomicU64,
    /// 0 before the give-back, 1 inside it, 2 once the release is done.
    step: Mutex<u8>,
    moved: Condvar,
}

impl Waiting {
    /// Waits until the step is `step`. A wait that never ends is a deadlock: the test
    /// fails instead of hanging.
    fn wait_for(&self, step: u8) {
        let guard = self.step.lock().unwrap();
        let (guard, waited) = self
            .moved
            .wait_timeout_while(guard, Duration::from_secs(60), |now| *now != step)
            .unwrap();
        assert!(
            !waited.timed_out(),
            "step {step} never came: a release waits behind the root's give-back"
        );
        drop(guard);
    }

    fn step(&self, step: u8) {
        *self.step.lock().unwrap() = step;
        self.moved.notify_all();
    }
}

impl Kept for Waiting {
    fn bytes(&self) -> u64 {
        self.kept.load(Ordering::Relaxed)
    }

    fn give_back(&self, bytes: u64) {
        self.step(1);
        self.wait_for(2);
        let kept = self.kept.load(Ordering::Relaxed);
        self.kept
            .store(kept.saturating_sub(bytes), Ordering::Relaxed);
    }
}

static WAITING: Waiting = Waiting {
    kept: AtomicU64::new(0),
    step: Mutex::new(0),
    moved: Condvar::new(),
};

/// While a reservation of a call has its root give back kept memory, which may wait for
/// the drive, the call's other releases go on: the give-back holds no lock of the call.
#[test]
fn a_call_releases_while_its_root_gives_back() {
    let pages = Pages::new("waiting", &Global).keeping(&WAITING);
    let root = Arc::new(Budget::new(1_000).with_pages(pages));
    let call = Arc::new(Budget::within(&root, 1_000, 600).unwrap());
    let memory = Memory::from(Arc::clone(&call));
    let early = memory.reserve("early", ANON, 100).unwrap();
    WAITING.kept.store(500, Ordering::Relaxed);
    std::thread::scope(|s| {
        s.spawn(|| {
            WAITING.wait_for(1);
            drop(early);
            WAITING.step(2);
        });
        // 550 held and 500 kept: 50 are given back, and the give-back waits for the
        // release above.
        let late = memory.reserve("late", ANON, 450).unwrap();
        assert_eq!(WAITING.bytes(), 450);
        drop(late);
    });
    drop((memory, call));
    assert_eq!(root.used(), 0);
}
