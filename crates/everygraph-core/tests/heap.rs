// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The core's heap against the rules that size it, as the counting allocator sees it: a
//! rule that says fewer bytes than its buffers hold is memory outside the ledger.
//! `par::scatter` holds what it reserves, and the offsets it returns are the caller's;
//! an `AlignedBuf` holds its length and the padding its caller reserves. Here, and not
//! only in the no-OOM suite of `everygraph-memtest`, so that a mutant of this crate
//! meets it.
//!
//! One test: under `cargo test` the tests of a binary share a process, and the counting
//! allocator counts a thread that another test starts while one measures.
//!
//! This root denies `unsafe_code` where the core's other roots forbid it: the counting
//! allocator it includes allows it for itself, and nothing here does
//! (`tools/check_core_portability.py`).

#![forbid(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]
#![deny(unsafe_code)]

use std::num::NonZeroUsize;
use std::sync::Arc;

use everygraph_core::par::{Sink, scatter};
use everygraph_core::{AlignedBuf, Memory, MemoryError, Pages, SEGMENT_ALIGN, widen};

// The no-OOM suite's counting allocator and ledger, shared, as in `everygraph-format`'s
// `tests/heap.rs`: a global allocator needs `unsafe`.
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

const BLOCKS: usize = 5;
const BUCKETS: usize = 12;
const PURPOSE: &str = "scatter table";

/// The items that block `block` sends to `bucket`: none to four.
const fn sent(block: usize, bucket: usize) -> usize {
    (block + 3 * bucket) % 5
}

/// The sum of `per_cell` over the cells of the table.
fn over_cells(per_cell: impl Fn(usize) -> usize) -> u64 {
    let cells = (0..BLOCKS).flat_map(|block| (0..BUCKETS).map(move |bucket| sent(block, bucket)));
    widen(cells.map(per_cell).sum())
}

/// Scatters [`sent`] into pieces of `piece` rows, or into one piece. The ledger and the
/// heap must move together: the heap is never above the ledger by more than the
/// returned offsets, and the ledger's peak is the heap's less those offsets. The ledger
/// holds the table of the documentation and, for each of the `further` parts of the
/// cells that cross a piece end, its bytes, at most twice while a list grows.
fn scatter_holds_what_it_reserves(piece: Option<usize>, further: u64) {
    type Part<'a> = &'a mut [u64];
    let rows = usize::try_from(over_cells(|items| items)).unwrap();
    let mut out = vec![0_u64; rows];
    let ledger = Arc::new(ledger::Ledger::new(None, Pages::HEAP, None));
    let memory = Memory::from(Arc::clone(&ledger));
    let emit = |block: usize, sink: &mut Sink<'_, Part<'_>>| {
        for bucket in 0..BUCKETS {
            for _ in 0..sent(block, bucket) {
                sink.push(bucket, 1);
            }
        }
        Ok::<_, MemoryError>(())
    };
    let buckets = NonZeroUsize::new(BUCKETS).unwrap();
    let pieces = out.chunks_mut(piece.unwrap_or(rows));

    let start = counting::start();
    let offsets = scatter(&memory, PURPOSE, BLOCKS, buckets, emit, pieces).unwrap();
    let heap = u64::try_from(counting::peak() - start).unwrap();
    let beyond = counting::untracked_by_phase();

    let returned = widen((BUCKETS + 1) * size_of::<usize>());
    assert_eq!(widen(offsets.capacity() * size_of::<usize>()), returned);
    assert_eq!(beyond, [(PURPOSE, returned)], "pieces of {piece:?} rows");
    let peak = ledger.budget().peak();
    assert_eq!(heap, peak + returned, "pieces of {piece:?} rows");

    let cell = size_of::<usize>() + size_of::<Part<'_>>();
    let list = size_of::<Vec<(usize, Part<'_>)>>();
    let job = size_of::<(&mut [Part<'_>], &mut Vec<(usize, Part<'_>)>)>();
    let table = widen(BLOCKS * BUCKETS * cell + BLOCKS * (list + job));
    let parts = further * widen(size_of::<(usize, Part<'_>)>());
    assert!(
        (table + parts..=table + 2 * parts).contains(&peak),
        "pieces of {piece:?} rows: a peak of {peak} B, a table of {table} B, {parts} B of parts"
    );
    assert!(out.iter().all(|&item| item == 1));
}

/// An aligned buffer holds its length and `SEGMENT_ALIGN - 1` bytes of padding: one
/// byte less than the edge-map window of `everygraph-kernels` reserves for its own.
fn an_aligned_buffer_holds_its_length_and_its_padding() {
    for len in [0, 1, SEGMENT_ALIGN, 5 * SEGMENT_ALIGN + 3] {
        let (buf, heap) = counting::peak_of(|| AlignedBuf::try_zeroed(len).unwrap());
        assert_eq!(
            (buf.len(), heap),
            (len, widen(len + SEGMENT_ALIGN - 1)),
            "a buffer of {len} B"
        );
    }
}

/// In a scope of the counting allocator on a pool of one thread: only the threads of
/// the calls count.
#[test]
fn the_core_holds_the_heap_that_its_rules_say() {
    counting::scope(NonZeroUsize::MIN, || {
        scatter_holds_what_it_reserves(None, 0);
        // Rows of their own: every item of a cell after its first is a further part.
        scatter_holds_what_it_reserves(Some(1), over_cells(|items| items.saturating_sub(1)));
        an_aligned_buffer_holds_its_length_and_its_padding();
    });
}
