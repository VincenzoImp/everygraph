// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The monitor (`everygraph_io::Monitor`) in a scope of its own: a process that holds
//! memory outside its ledger beyond the reserve is seen at the monitor's first or second
//! step after the memory is held, 100 ms apart, so within 200 ms; and the page backend's
//! kept blocks are given back. The source of truth is the kernel: the process's
//! `RssAnon`, which the monitor compares, and the control group's `anon`, which it reads.
//!
//! The test runs again in a child process inside `systemd-run --user --scope
//! -p MemoryMax=… -p MemorySwapMax=0`, as `tests/cgroup.rs` does, and is skipped
//! where `EVERYGRAPH_MEMTEST_NO_CGROUP=1`.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]
#![expect(
    clippy::print_stderr,
    reason = "the child's figures are the test's report"
)]

use std::sync::Arc;
use std::time::Instant;

use everygraph_core::{Budget, Memory, NodeArray, reserve};
use everygraph_io::{Monitor, PAGES, Seen};
use everygraph_memtest::cgroup;

/// The allocator of the command line.
#[global_allocator]
static HEAP: everygraph_io::Heap = everygraph_io::Heap;

const TEST: &str = "memory_outside_the_ledger_is_seen_within_two_steps_and_kept_blocks_go_back";
/// Set in the child.
const CHILD: &str = "EVERYGRAPH_MEMTEST_MONITOR_CHILD";
const MIB: u64 = 1 << 20;
const LEDGER: u64 = 256 * MIB;

#[test]
fn memory_outside_the_ledger_is_seen_within_two_steps_and_kept_blocks_go_back() {
    if std::env::var_os(CHILD).is_some() {
        child();
        return;
    }
    if !cgroup::required() {
        return;
    }
    let out = cgroup::scoped(TEST, 1 << 30, &[(CHILD, "1")]);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "the child failed: {text}");
    assert!(text.contains("monitor: seen"), "{text}");
    for line in text.lines().filter(|l| l.starts_with("monitor:")) {
        eprintln!("{line}");
    }
}

/// Waits, at most 100 steps, until what the monitor saw passes `done`.
fn until(monitor: &Monitor, done: impl Fn(&Seen) -> bool) -> Seen {
    for _ in 0..400 {
        let seen = monitor.seen();
        if done(&seen) {
            return seen;
        }
        std::thread::sleep(Monitor::INTERVAL / 4);
    }
    panic!("the monitor never got there: {:?}", monitor.seen());
}

fn child() {
    let group = everygraph_io::own_group().expect("a cgroup v2 membership");
    let reserve = reserve(1, 0, LEDGER);
    let root = Arc::new(Budget::new(LEDGER).with_pages(PAGES));
    let memory = Memory::from(Arc::clone(&root));
    // Kept blocks: an array of 64 MiB through the root's pages, written and freed.
    let words = usize::try_from(64 * MIB / 8).unwrap();
    drop(NodeArray::try_from_fn(&memory, "kept", words, |i| i as u64).unwrap());
    let kept = PAGES.kept();
    assert!(kept >= 64 * MIB, "{kept} bytes kept");

    let monitor = Monitor::start(Arc::clone(&root), reserve, false);
    // What the ledger, the kept blocks and the reserve account for is no drift.
    let calm = until(&monitor, |s| s.steps >= 3);
    assert_eq!(calm.drifts, 0, "{calm:?}");
    assert_eq!(PAGES.kept(), kept);

    // Memory nobody reserved, beyond the reserve, every page written.
    let outside = vec![1_u8; usize::try_from(reserve + 64 * MIB).unwrap()];
    let held = Instant::now();
    let at = monitor.seen().steps;
    let seen = until(&monitor, |s| s.first_drift.is_some());
    let waited = held.elapsed();
    let first = seen.first_drift.unwrap();
    assert!(
        first <= at + 2,
        "held after step {at}, seen at step {first}"
    );
    assert!(seen.largest_drift >= 64 * MIB - 8 * MIB, "{seen:?}");
    assert_eq!(PAGES.kept(), 0, "{seen:?}");
    assert!(seen.given_back >= kept, "{seen:?}");
    // The control group's reading counts the memory too.
    let reading = seen.last.expect("a reading of the process's group");
    assert!(reading.anon >= outside.len() as u64, "{reading:?}");
    assert!(reading.current >= reading.anon, "{reading:?}");
    eprintln!(
        "monitor: seen at step {first}, {} after step {at}, {} ms after the memory was \
         held (exploratory); largest drift {} MiB; {} MiB given back; group {}: {reading:?}",
        first - at,
        waited.as_millis(),
        seen.largest_drift / MIB,
        seen.given_back / MIB,
        group.display(),
    );
    assert_eq!(std::hint::black_box(&outside)[0], 1);
}
