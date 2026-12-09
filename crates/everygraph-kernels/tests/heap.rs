// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The drivers' and the traversals' heap beyond their reservations, as the counting
//! allocator sees it: what grows with the graph is reserved, and what is bounded instead
//! stays within its bound (`edge_map`, "Memory"; ADR 0035, decision 1). Here, and not
//! only in the no-OOM suite of `everygraph-memtest`, so that a mutant of this crate
//! meets it.
//!
//! Not run under Miri: the counting allocator's `unsafe` is checked in
//! `everygraph-memtest`.

#![cfg(not(miri))]
#![deny(unsafe_code)]
// Plain vectors hold the test graphs.
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::num::NonZeroUsize;
use std::sync::Arc;

use everygraph_core::{Memory, Pages};
use everygraph_kernels::edge_map::{EdgeMap, Error, Raw, Settings, all, blocks};
use everygraph_kernels::traversal::multi_bfs;

// The no-OOM suite's counting allocator and ledger, shared, as in `everygraph-format`'s
// `tests/heap.rs`: a global allocator needs `unsafe`, checked under Miri in
// `everygraph-memtest`.
#[path = "../../everygraph-memtest/src/counting.rs"]
#[allow(
    dead_code,
    reason = "the no-OOM suite uses all of it, this binary a part"
)]
mod counting;
#[path = "../../everygraph-memtest/src/ledger.rs"]
#[allow(
    dead_code,
    reason = "the no-OOM suite uses all of it, this binary a part"
)]
mod ledger;

#[global_allocator]
static HEAP: counting::Counting = counting::Counting;

/// The bound of a holder of a fixed size that the process's part of the reserve holds
/// (ADR 0035, decision 1).
const FIXED: u64 = 1 << 20;

/// What a call may allocate without a reservation besides: small values of its control
/// flow. The hop counts of the path below, unreserved, are about 2.2 MB.
const UNRESERVED: u64 = 64 << 10;

/// The lists of a path of `n` nodes, each node listing its neighbours.
fn path(n: u32) -> (Vec<u64>, Vec<u32>) {
    let (mut offsets, mut targets) = (vec![0], Vec::new());
    for v in 0..n {
        targets.extend((v > 0).then(|| v - 1));
        targets.extend((v + 1 < n).then_some(v + 1));
        offsets.push(targets.len() as u64);
    }
    (offsets, targets)
}

/// The most bytes beyond the ledger in any phase of `f`, run on `threads` threads with
/// a ledger of its own.
fn beyond(threads: usize, f: impl FnOnce(&Memory) + Send) -> u64 {
    let threads = NonZeroUsize::new(threads).unwrap();
    counting::scope(threads, || {
        let ledger = Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
        let memory = Memory::from(Arc::clone(&ledger));
        counting::start();
        f(&memory);
        let phases = counting::untracked_by_phase();
        phases
            .into_iter()
            .map(|(_, bytes)| bytes)
            .max()
            .unwrap_or(0)
    })
}

/// A bit-parallel search from 70 sources, in two batches, along a path of 4,000 nodes:
/// the counts of its 4,000 levels per source are reserved, at one thread and at four.
#[test]
fn hop_counts_are_reserved() {
    let n = 4000;
    let (offsets, targets) = path(n);
    let csr = Raw::new(&offsets, &targets).unwrap();
    let sources: Vec<u32> = (0..70).map(|k| k * 57 % n).collect();
    for threads in [1, 4] {
        let bytes = beyond(threads, |memory| {
            EdgeMap::with(&csr, memory, Settings::default(), |plan| {
                let hops = multi_bfs(&plan, &sources, None, memory).unwrap();
                assert!(hops.levels() > 3900, "{} levels", hops.levels());
            });
        });
        assert!(
            bytes <= UNRESERVED,
            "{threads} threads: {bytes} B beyond the ledger"
        );
    }
}

/// A scan with three outputs cut into the most tasks, 4,096: a path of 2^18 nodes has
/// more reduction blocks than that, and a task of one entry would hold one block. Beside
/// its reservations a scan holds, per task, its piece (the task's block starts, its
/// outputs, its partial values and its result, `edge_map/scan.rs`) and its entry in the
/// task list, room for two while the list grows: within [`FIXED`], at one thread and at
/// eight; and so does a bit-parallel search of two levels. The 5,119 tasks of one block
/// each, in pieces that grow by doubling, held 803 KB.
#[test]
fn the_most_tasks_stay_within_a_fixed_bound() {
    type Out<'a> = ((&'a mut [u32], &'a mut [u32]), &'a mut [usize]);
    let piece = size_of::<(&[u32], Option<Out<'_>>, &mut [u64], Result<(), Error>)>();
    let bound = (4097 * (piece + 2 * size_of::<(u32, u32)>())) as u64 + UNRESERVED;
    assert!(bound <= FIXED, "{bound}");
    let n = 1 << 18;
    let (offsets, targets) = path(n);
    let csr = Raw::new(&offsets, &targets).unwrap();
    assert!(blocks(n) > 4096, "{} blocks", blocks(n));
    let settings = Settings {
        chunk_entries: 1,
        ..Settings::default()
    };
    let (mut first, mut last, mut degree) = (
        vec![0; n as usize],
        vec![0; n as usize],
        vec![0; n as usize],
    );
    for threads in [1, 8] {
        let bytes = beyond(threads, |memory| {
            EdgeMap::with(&csr, memory, settings, |plan| {
                let out = (
                    (first.as_mut_slice(), last.as_mut_slice()),
                    degree.as_mut_slice(),
                );
                let sum = plan
                    .scan(out, all, |s: &mut u64, ((f, l), d), i, row, _| {
                        (f[i], l[i], d[i]) = (
                            row.list[0].get(),
                            row.list[row.list.len() - 1].get(),
                            row.list.len(),
                        );
                        *s += row.list.len() as u64;
                    })
                    .unwrap();
                assert_eq!(sum, targets.len() as u64);
                let hops = multi_bfs(&plan, &[0, n / 2], Some(2), memory).unwrap();
                assert_eq!(hops.count(2, 1), Some(2));
            });
        });
        assert!(
            bytes <= bound,
            "{threads} threads: {bytes} B beyond the ledger, {bound} B for the tasks"
        );
    }
}
