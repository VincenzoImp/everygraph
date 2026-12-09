// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The monitor (`everygraph_io::Monitor`) in a scope of its own: a process that holds
//! memory outside its ledger beyond the reserve is seen at the monitor's first or second
//! step after the memory is held, 100 ms apart, so within 200 ms; and the kept blocks of
//! `PAGES` are given back, but not the bytes written and not yet on the drive, which are
//! no anonymous memory. Before that, a live array in the ledger, kept blocks, written
//! bytes and memory outside the ledger within the reserve are no drift. The source of
//! truth is the kernel: the process's `RssAnon`, which the monitor compares, and the
//! control group's `anon`, which it reads. A monitor that trims (the command line's)
//! has glibc give back its free heap memory at a drift: freed small blocks below a live
//! one leave `RssAnon`.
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

use std::fs::File;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use everygraph_core::{Budget, FileBytes, Memory, NodeArray, reserve};
use everygraph_io::{Monitor, PAGES, ScratchFile, Seen, unsynced};
use everygraph_memtest::cgroup;

/// The allocator of the command line.
#[global_allocator]
static HEAP: everygraph_io::Heap = everygraph_io::Heap;

const TEST: &str = "memory_outside_the_ledger_is_seen_within_two_steps_and_kept_blocks_go_back";
/// Set in the child.
const CHILD: &str = "EVERYGRAPH_MEMTEST_MONITOR_CHILD";
const MIB: u64 = 1 << 20;
const LEDGER: u64 = 512 * MIB;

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

/// How long [`until`] waits before it calls the wait a hang: the checks count the
/// monitor's steps, not time, so a loaded runner only makes the wait longer.
const HANG: Duration = Duration::from_secs(120);

/// Waits until what the monitor saw passes `done`.
fn until(monitor: &Monitor, done: impl Fn(&Seen) -> bool) -> Seen {
    let start = Instant::now();
    while start.elapsed() < HANG {
        let seen = monitor.seen();
        if done(&seen) {
            return seen;
        }
        std::thread::sleep(Monitor::INTERVAL / 4);
    }
    panic!("the monitor never got there: {:?}", monitor.seen());
}

/// `bytes` of touched memory that no ledger counts.
fn untracked(bytes: u64) -> Vec<u8> {
    vec![1; usize::try_from(bytes).unwrap()]
}

fn child() {
    let group = everygraph_io::own_group().expect("a cgroup v2 membership");
    let reserve = reserve(1, FileBytes::NONE, LEDGER);
    let root = Arc::new(Budget::new(LEDGER).with_pages(PAGES));
    let memory = Memory::from(Arc::clone(&root));
    let words = |bytes: u64| usize::try_from(bytes / 8).unwrap();
    // A live array in the ledger for the whole test, every page written: a monitor that
    // left the ledger out would see it as a drift.
    let live = NodeArray::try_from_fn(&memory, "live", words(64 * MIB), |i| i as u64).unwrap();
    // Kept blocks: an array of 64 MiB through the root's pages, written and freed.
    drop(NodeArray::try_from_fn(&memory, "kept", words(64 * MIB), |i| i as u64).unwrap());
    let kept = PAGES.kept();
    assert!(kept >= 64 * MIB, "{kept} bytes kept");
    // Bytes written and not yet on the drive, more than the drift below: `PAGES` counts
    // them with its kept blocks, but they are page cache, and a monitor that counted
    // them as anonymous memory would see no drift.
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join(format!("eg-monitor-{}", std::process::id()));
    let file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("a file");
    std::fs::remove_file(&path).expect("unlinked");
    let mut spill = ScratchFile::new(file);
    spill.write_all(&vec![b'w'; 96 << 20]).expect("a write");
    let written = unsynced();
    assert_eq!(written, 96 * MIB, "nothing written back yet");
    assert_eq!(PAGES.kept(), kept + written);

    // Memory outside the ledger, within the reserve: a monitor that left the reserve
    // out would see it as a drift.
    let within = untracked(reserve / 2);
    let monitor = Monitor::start(Arc::clone(&root), reserve, false);
    let calm = until(&monitor, |s| s.steps >= 3);
    assert_eq!(calm.drifts, 0, "{calm:?}");
    assert_eq!(PAGES.kept(), kept + written);

    // Beyond the reserve by 64 MiB.
    let beyond = untracked(reserve - reserve / 2 + 64 * MIB);
    let held = Instant::now();
    let at = monitor.seen().steps;
    // A step may read the process's memory while it is still being written, and under
    // load the kernel's count of it lags (it is kept per processor): the size is
    // checked at the step that sees it all, the time at the first step that sees any.
    let seen = until(&monitor, |s| s.largest_drift >= 64 * MIB - 8 * MIB);
    let waited = held.elapsed();
    let first = seen.first_drift.unwrap();
    assert!(
        first <= at + 2,
        "held after step {at}, seen at step {first}: {seen:?}"
    );
    assert!((1..=seen.steps - at).contains(&seen.drifts), "{seen:?}");
    // The kept blocks are unmapped; the written bytes wait for the drive as before.
    assert_eq!(seen.given_back, kept, "{seen:?}");
    assert_eq!(PAGES.kept(), written, "{seen:?}");
    assert_eq!(unsynced(), written, "{seen:?}");
    // The control group's reading counts the memory too.
    let reading = seen.last.expect("a reading of the process's group");
    let outside = (within.len() + beyond.len()) as u64;
    assert!(reading.anon >= outside, "{reading:?}");
    assert!(reading.current >= reading.anon, "{reading:?}");
    eprintln!(
        "monitor: seen at step {first}, {} after step {at}; all of it seen {} ms after the \
         memory was held (exploratory); largest drift {} MiB; {} MiB given back; group {}: {reading:?}",
        first - at,
        waited.as_millis(),
        seen.largest_drift / MIB,
        seen.given_back / MIB,
        group.display(),
    );
    std::hint::black_box((&live, &within, &beyond, &spill));
    drop((monitor, within, beyond));

    // 160 MiB of small blocks, freed below a live one: glibc keeps their pages until
    // a trim gives them back. No block is kept, so only the trim can lower the memory.
    let small: Vec<Box<[u8; 1000]>> = (0..160_000).map(|_| Box::new([1; 1000])).collect();
    let top = Box::new([1_u8; 1000]);
    drop(small);
    PAGES.give_back(u64::MAX);
    let anon = || everygraph_io::own_anon().expect("RssAnon");
    let before = anon();
    let monitor = Monitor::start(Arc::clone(&root), 0, true);
    let trimmed = until(&monitor, |s| s.drifts > 0 && anon() + 100 * MIB < before);
    eprintln!(
        "monitor: trimmed from {} MiB to {} MiB at step {:?}",
        before / MIB,
        anon() / MIB,
        trimmed.first_drift,
    );
    std::hint::black_box((&live, &spill, &top));
}
