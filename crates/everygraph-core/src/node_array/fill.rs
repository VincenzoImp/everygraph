// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A new segment of a [`NodeArray`](super::NodeArray), written in parallel.
//!
//! # Why `unsafe`
//!
//! A per-node array is written once, when it is made. Safe code can write a `Vec` in
//! parallel only after its elements exist, so it would first write every element on
//! one thread: a second pass, and every page touched by that one thread. That costs
//! 1.70× the parallel fill at 2^24 four-byte elements and 2.12× at 2^27, at 16 threads
//! (exploratory, interleaved, on a loaded host; PR #527). At 3 M
//! elements the two are within noise. So the elements are written in parallel into the
//! vector's spare capacity, and one `set_len` takes them. This is the core's only
//! `unsafe` code (CONTRIBUTING.md, "`unsafe`").
//!
//! # Miri test
//!
//! `MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri test -p
//! everygraph-core --test node_array` (on rayon), and the core's Miri runs of `ci.yml`'s
//! `miri-core` job, without default features, on x86-64 and i686.

#![allow(unsafe_code)]

use std::alloc::Allocator;
use std::ops::Range;

use super::{GRAIN, Segment};
use crate::par;

/// A segment of `len` elements from `allocator`, the elements of each chunk `range` of
/// `start..start + len` being the items of `chunk(range)`, written in parallel; `None` if
/// the allocator refused.
///
/// # Panics
///
/// If an iterator gives fewer items than its range, before the segment takes them.
pub(super) fn segment<T, I, F>(
    allocator: &'static (dyn Allocator + Sync),
    start: usize,
    len: usize,
    chunk: &F,
) -> Option<Segment<T>>
where
    T: Send,
    I: Iterator<Item = T>,
    F: Fn(Range<usize>) -> I + Sync,
{
    let mut segment = Vec::new_in(allocator);
    segment.try_reserve_exact(len).ok()?;
    par::for_each_chunk_mut(
        &mut segment.spare_capacity_mut()[..len],
        GRAIN,
        |at, slots| {
            let first = start + at;
            let mut items = chunk(first..first + slots.len());
            for slot in slots {
                slot.write(items.next().expect("an item for each element of the range"));
            }
        },
    );
    // SAFETY: the capacity is at least `len`, and every element of `0..len` is
    // initialized: `for_each_chunk_mut` hands out each element of the slice in exactly
    // one chunk, each slot of a chunk is written or the call panics, and it returns after
    // every call returned (a panic propagates before this line). The elements need no
    // drop, so none is lost if it never runs.
    unsafe { segment.set_len(len) };
    Some(segment)
}
