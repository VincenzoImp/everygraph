// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Leiden's reservations against the heap they cover, as the counting allocator sees
//! it: a rule that says fewer bytes than its buffers hold is memory outside the ledger.
//! Here, and not only in the no-OOM suite of `everygraph-memtest`, so that a mutant of
//! this crate meets it.
//!
//! Not run under Miri: the counting allocator's `unsafe` is checked in
//! `everygraph-memtest`.

#![cfg(not(miri))]
// The shared test support reads files and sizes plain vectors.
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    clippy::cast_possible_truncation
)]

mod support;

use std::num::NonZeroUsize;
use std::sync::Arc;

use everygraph_community::{Mode, Options, leiden};
use everygraph_core::{Memory, Pages};
use everygraph_kernels::edge_map::Settings;
use support::{Plain, sparse_planted};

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

/// What a run may allocate without a reservation: small vectors of its control flow. A
/// frontier rule 4 B per id short is up to 256 KiB at 2^16 nodes.
const UNRESERVED: u64 = 8 << 10;

/// Leiden, in each mode, holds no heap beyond its reservations at any phase, on a graph
/// of 2^16 nodes. The frontiers it filters (`level/schedule.rs`, `take`) are the largest buffers
/// sized by a rule of their own. In a scope of the counting allocator on a pool of one
/// thread, which counts only that pool's thread: Leiden starts no thread of its own,
/// and a thread outside the run that first allocates while a joining scope is open
/// would count in it.
#[test]
fn leiden_holds_no_heap_beyond_its_reservations() {
    let (n, pairs) = sparse_planted(256, 256, 8, 2, 7);
    let lists = Plain::from_pairs(n, &pairs);
    let csr = lists.csr();
    counting::scope_of_pool(NonZeroUsize::MIN, || {
        for mode in [Mode::Deterministic, Mode::Fast] {
            let options = Options {
                mode,
                ..Options::default()
            };
            let ledger = Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
            let memory = Memory::from(Arc::clone(&ledger));
            counting::start();
            let communities = leiden(&csr, &memory, Settings::default(), &options).unwrap();
            for (phase, bytes) in counting::untracked_by_phase() {
                assert!(
                    bytes <= UNRESERVED,
                    "{mode:?}: {bytes} B beyond the ledger in {phase:?}"
                );
            }
            drop(communities);
        }
    });
}
