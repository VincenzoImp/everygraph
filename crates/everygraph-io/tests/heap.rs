// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `Heap` as the global allocator of a process of its own (this test binary): what it
//! counts beyond the ledger, the bytes of blocks resized across the size from which they
//! are mapped, and what the process holds after large blocks are freed. One test, so
//! that no other test of the binary allocates meanwhile.

#![forbid(unsafe_code)]
#![allow(
    clippy::disallowed_methods,
    reason = "test code sizes its buffers directly"
)]

use std::sync::{Arc, Barrier};

use everygraph_core::{Budget, MemoryAccountant, MemoryKind, untracked};
use everygraph_io::{Heap, LARGE_BLOCK, PAGES};
use everygraph_oracle::rng::SplitMix64;

#[global_allocator]
static HEAP: Heap = Heap;

const MIB: usize = 1 << 20;

/// The most the count may be off: [`LARGE_BLOCK`] for each thread that may hold an
/// uncounted part (the workers, the thread that starts them, this one and the
/// harness's), and a few blocks of the harness.
fn slack(threads: usize) -> u64 {
    u64::try_from((threads + 3) * LARGE_BLOCK + 64 * 1024).unwrap()
}

/// A block of `MIB` bytes, mapped: the count is exact for it, and it makes the
/// allocator report.
fn probe() -> Vec<u8> {
    std::hint::black_box(vec![1_u8; MIB])
}

/// What a fresh measure sees while one mapped block of `MIB` bytes is held: the bytes
/// allocated now beyond the ledger, plus `MIB`. Only while no other measure lives:
/// measures that overlap share one window, and this would read its peak. Without
/// `mremap` (macOS) a resized block and its copy are both held for a moment, so that
/// peak passes the bytes held at the end.
fn now() -> u64 {
    let measure = untracked::Measure::start();
    let block = probe();
    let seen = measure.peak().expect("Heap counts");
    drop(block);
    seen - u64::try_from(MIB).unwrap()
}

/// Blocks of random sizes on both sides of [`LARGE_BLOCK`], each filled with its own
/// value, made, grown, shrunk and checked by `threads` threads at once.
fn churn(seed: u64, threads: usize, held: &Barrier, freed: &Barrier) -> u64 {
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut rng = SplitMix64::new(seed ^ (t as u64) << 32);
                    let mut blocks: Vec<Vec<u8>> = Vec::new();
                    for k in 0..48 {
                        let len = match rng.below(4) {
                            0 => rng.below(4096),
                            1 => rng.below(LARGE_BLOCK as u64 * 2),
                            2 => LARGE_BLOCK as u64 - 2 + rng.below(4),
                            _ => rng.below(3 * MIB as u64),
                        };
                        let value = u8::try_from(k % 251).unwrap();
                        let mut block = vec![value; usize::try_from(len).unwrap()];
                        // Grown or shrunk, the bytes stay.
                        match rng.below(3) {
                            0 => block.resize(block.len() * 2 + 1, value),
                            1 => {
                                block.truncate(block.len() / 3);
                                block.shrink_to_fit();
                            }
                            _ => {}
                        }
                        assert!(block.iter().all(|&b| b == value), "{len} bytes");
                        blocks.push(block);
                    }
                    // A mapped block holds whole pages, as `PAGES` rounds its blocks.
                    let rounding = PAGES.rounding();
                    let bytes: u64 = blocks
                        .iter()
                        .map(|b| rounding.block(b.capacity() as u64))
                        .sum();
                    held.wait();
                    freed.wait();
                    drop(blocks);
                    bytes
                })
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).sum()
    })
}

#[test]
fn the_heap_counts_its_blocks_and_gives_large_ones_back() {
    let threads = 8;
    let base = now();

    // Blocks made on many threads are counted, within the slack, while they are held,
    // and no longer once they are freed.
    for seed in 0..3 {
        let held = Arc::new(Barrier::new(threads + 1));
        let freed = Arc::new(Barrier::new(threads + 1));
        let (h, f) = (Arc::clone(&held), Arc::clone(&freed));
        let worker = std::thread::spawn(move || churn(seed, threads, &h, &f));
        held.wait();
        let seen = now();
        // A measure that spans the frees keeps its largest figure: one allocation while
        // the blocks are held, then only frees.
        let measure = untracked::Measure::start();
        drop(probe());
        freed.wait();
        let bytes = worker.join().unwrap();
        let peak = measure.peak().unwrap();
        drop(measure);
        let expected = base + bytes;
        assert!(
            seen.abs_diff(expected) <= slack(threads),
            "seed {seed}: {seen} counted, {expected} held"
        );
        assert!(
            peak + slack(threads) >= expected,
            "seed {seed}: peak {peak}"
        );
        let after = now();
        assert!(
            after.abs_diff(base) <= slack(threads),
            "seed {seed}: {after} after, {base} before"
        );
    }

    // What a root ledger holds is not counted beyond it: blocks from the heap and from
    // the page backend, reserved first. The blocks the page backend keeps after a free
    // are left out, as the root counts them itself.
    let root = Arc::new(Budget::new(1 << 30).with_pages(PAGES));
    let reserved = 24 * MIB;
    root.try_reserve("blocks", MemoryKind::Anonymous, reserved as u64)
        .unwrap();
    let heap_part = vec![3_u8; 16 * MIB];
    let mut pages_part: Vec<u8, _> = Vec::with_capacity_in(8 * MIB, PAGES.allocator());
    pages_part.resize(8 * MIB, 4);
    let seen = now();
    assert!(
        seen.abs_diff(base) <= slack(1),
        "{seen} beyond, {base} before"
    );
    drop((heap_part, pages_part));
    root.release("blocks", MemoryKind::Anonymous, reserved as u64);
    let after = now();
    assert!(
        after.abs_diff(base) <= slack(1),
        "{after} after, {base} before"
    );
    // A kept block given out again is counted when it is taken.
    let measure = untracked::Measure::start();
    let again: Vec<u8, _> = Vec::with_capacity_in(8 * MIB, PAGES.allocator());
    let seen = measure.peak().unwrap();
    let expected = base + (8 << 20);
    assert!(
        seen.abs_diff(expected) <= slack(1),
        "{seen} beyond, {expected} held"
    );
    drop((again, measure));

    // A call's claim on the root is not counted as reserved: what the call reserves
    // is. Here the call holds 8 MiB more than it reserved.
    let call = Budget::within(&root, 1 << 30, 32 << 20).unwrap();
    call.try_reserve("part", MemoryKind::Anonymous, 8 << 20)
        .unwrap();
    let block = vec![5_u8; 16 * MIB];
    let seen = now();
    let expected = base + (8 << 20);
    assert!(
        seen.abs_diff(expected) <= slack(1),
        "{seen} beyond, {expected} held beyond"
    );
    drop(block);
    call.release("part", MemoryKind::Anonymous, 8 << 20);
    drop(call);

    // Freed large blocks go back to the system, also once a large block was freed:
    // glibc alone raises its mmap threshold to that block's size, and its heap then
    // keeps the later blocks (`docs/FINDINGS.md`, "Memory and native I/O").
    #[cfg(target_os = "linux")]
    {
        drop(std::hint::black_box(vec![1_u8; 8 * MIB]));
        let before = rss_anon();
        let blocks: Vec<Vec<u8>> = (0..32).map(|_| vec![1_u8; MIB]).collect();
        // A block after them, still held, so that a heap could not shrink past them.
        let later = std::hint::black_box(vec![1_u8; 512 << 10]);
        drop(std::hint::black_box(blocks));
        let kept = rss_anon().saturating_sub(before);
        drop(later);
        assert!(kept < 8 << 20, "{kept} bytes kept of 32 MiB freed");
    }
}

/// `RssAnon` of this process, in bytes.
#[cfg(target_os = "linux")]
fn rss_anon() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    status
        .lines()
        .find_map(|l| l.strip_prefix("RssAnon:"))
        .and_then(|v| v.trim().strip_suffix("kB"))
        .and_then(|kib| kib.trim().parse::<u64>().ok())
        .expect("RssAnon")
        << 10
}
