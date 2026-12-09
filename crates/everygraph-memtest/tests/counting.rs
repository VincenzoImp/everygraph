// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The counting allocator's counts, and every one of its `unsafe` blocks (CONTRIBUTING.md,
//! "`unsafe`": `cargo +nightly miri test -p everygraph-memtest --test counting`). One
//! test, on the only thread of the process ([`harness`]) until it starts threads of its
//! own: any other thread would allocate and free while it counts outside a scope.

#![forbid(unsafe_code)]

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Barrier, Mutex};

use everygraph_core::{Memory, MemoryKind, Pages, par};
use everygraph_memtest::counting::{self, Counting};
use everygraph_memtest::harness;
use everygraph_memtest::ledger::Ledger;

#[global_allocator]
static HEAP: Counting = Counting;

fn main() {
    harness::main(
        stringify!(every_block_is_counted_and_each_phase_keeps_its_untracked_bytes),
        every_block_is_counted_and_each_phase_keeps_its_untracked_bytes,
    );
}

fn every_block_is_counted_and_each_phase_keeps_its_untracked_bytes() {
    assert!(counting::installed());
    // The first block counted beyond the ledger reads this thread's phase tag, whose
    // first use may allocate (it does under Miri): before the counts below.
    counting::start();
    drop(std::hint::black_box(vec![0_u8; 1]));
    let base = counting::start();
    let mut v: Vec<u8> = Vec::with_capacity(1000);
    assert_eq!(counting::live() - base, 1000);
    v.resize(1000, 1);
    v.reserve_exact(3000);
    // Growth by `realloc`: the old and the new block both count at the peak.
    assert_eq!(counting::live() - base, 4000);
    assert_eq!(counting::peak() - base, 5000);
    v.truncate(10);
    v.shrink_to_fit();
    assert_eq!(counting::live() - base, 10);
    let zeroed = vec![0_u64; 64];
    assert_eq!(counting::live() - base, 10 + 512);
    drop((v, zeroed));
    assert_eq!(counting::live(), base);

    let ledger = Arc::new(Ledger::new(Some(1 << 20), Pages::HEAP, Some(3)));
    let memory = Memory::from(Arc::clone(&ledger));
    counting::start();
    let before = vec![0_u8; 100];
    let held = memory
        .reserve("first", MemoryKind::Anonymous, 1000)
        .unwrap();
    let covered = vec![0_u8; 1000];
    let second = memory.reserve("second", MemoryKind::Anonymous, 10).unwrap();
    let beyond = vec![0_u8; 5000];
    let phases = counting::untracked_by_phase();
    let of = |name: &str| phases.iter().find(|p| p.0 == name).map(|p| p.1);
    assert_eq!(of("(before any reservation)"), Some(100));
    // Above the start: `before` (100) and `covered` (1000) beyond the 1000 reserved.
    assert_eq!(of("first"), Some(100));
    assert_eq!(of("second"), Some(100 + 5000 - 10));
    // The third reservation is refused, as asked, and recorded.
    assert!(memory.reserve("third", MemoryKind::Anonymous, 1).is_err());
    assert_eq!(
        (ledger.refused(), ledger.reservations()),
        (Some("third"), 3)
    );
    drop((before, held, covered, second, beyond));
    assert_eq!(ledger.budget().used(), 0);

    // A reservation released before the buffer it covers is freed, with no allocation
    // in between: the release is the moment the buffer is beyond the ledger.
    counting::start();
    let early = memory
        .reserve("early", MemoryKind::Anonymous, 2000)
        .unwrap();
    let buffer = vec![0_u8; 2000];
    drop(early);
    drop(buffer);
    assert_eq!(counting::untracked_by_phase(), [("early", 2000)]);

    only_the_threads_of_a_scope_count();
    a_scope_of_its_pool_counts_no_thread_it_does_not_name();
}

/// In a scope, the threads of its pool count, and so do the threads they start; a
/// thread that allocated before it opened counts neither its blocks nor its
/// reservations, until it closes.
fn only_the_threads_of_a_scope_count() {
    const OUTSIDE: usize = 1 << 20;
    let step = Arc::new(Barrier::new(2));
    let outsider = {
        let step = Arc::clone(&step);
        let memory = Memory::from(Arc::new(Ledger::new(None, Pages::HEAP, None)));
        std::thread::spawn(move || {
            let mut grown = std::hint::black_box(vec![0_u8; 1]);
            step.wait();
            // In the scope: a block, a zeroed block, a grown one and a reservation.
            step.wait();
            let block = vec![1_u8; OUTSIDE];
            let zeroed = vec![0_u8; OUTSIDE];
            grown.reserve_exact(OUTSIDE);
            let held = memory
                .reserve("outside", MemoryKind::Anonymous, 1 << 30)
                .unwrap();
            step.wait();
            step.wait();
            drop((block, zeroed, grown, held));
            step.wait();
            // After it: a block.
            step.wait();
            let block = vec![1_u8; OUTSIDE];
            step.wait();
            step.wait();
            drop(block);
        })
    };
    step.wait();
    let two = NonZeroUsize::new(2).unwrap();
    counting::scope(two, || {
        let slots: Vec<Mutex<Vec<u8>>> = (0..2).map(|_| Mutex::new(Vec::new())).collect();
        let next = AtomicUsize::new(0);
        let base = counting::start();
        step.wait();
        step.wait();
        // 1000 bytes outside any ledger on each thread of the pool, one of them other
        // than this one, and 3000 on a thread started in the scope.
        par::sum_over_threads(|| {
            *slots[next.fetch_add(1, Relaxed)].lock().unwrap() = vec![2_u8; 1000];
            Some(0)
        });
        let started = std::thread::scope(|s| s.spawn(|| vec![3_u8; 3000]).join().unwrap());
        assert_eq!(counting::live() - base, 2000 + 3000);
        assert!(counting::peak() - base < OUTSIDE.cast_signed());
        let phases = counting::untracked_by_phase();
        assert!(
            phases
                .iter()
                .any(|p| p.0 == "(before any reservation)" && p.1 >= 2000 + 3000),
            "{phases:?}"
        );
        step.wait();
        step.wait();
        // Its frees of 3 MiB do not count either; the pool's idle threads may have
        // allocated a little meanwhile.
        assert!((counting::live() - base).abs_diff(2000 + 3000) < 64 << 10);
        drop((slots, started));
    });
    // The threads of the scope's pool may still free their state as they end.
    let base = counting::start();
    step.wait();
    step.wait();
    assert!(counting::peak() - base >= (OUTSIDE - (64 << 10)).cast_signed());
    step.wait();
    outsider.join().unwrap();
}

/// In a scope of its pool, the threads of the pool count; a thread that first allocates
/// while it is open does not, as another test's thread under `cargo test`.
fn a_scope_of_its_pool_counts_no_thread_it_does_not_name() {
    const STARTED: usize = 1 << 20;
    let two = NonZeroUsize::new(2).unwrap();
    counting::scope_of_pool(two, || {
        let slots: Vec<Mutex<Vec<u8>>> = (0..2).map(|_| Mutex::new(Vec::new())).collect();
        let next = AtomicUsize::new(0);
        let base = counting::start();
        par::sum_over_threads(|| {
            *slots[next.fetch_add(1, Relaxed)].lock().unwrap() = vec![2_u8; 1000];
            Some(0)
        });
        assert_eq!(counting::live() - base, 2000);
        // Starting the thread allocates on this one (its handle, its closure); its 1 MiB
        // does not count.
        let started = std::thread::scope(|s| s.spawn(|| vec![3_u8; STARTED]).join().unwrap());
        assert!(
            counting::peak() - base < (64 << 10),
            "{}",
            counting::peak() - base
        );
        drop((slots, started));
    });
}
