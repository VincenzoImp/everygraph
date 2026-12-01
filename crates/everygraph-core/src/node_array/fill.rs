// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A new segment of a [`NodeArray`](super::NodeArray), written in parallel.
//!
//! # Why `unsafe`
//!
//! A per-node array is written once, when it is made. Safe code can write a `Vec` in
//! parallel only after its elements exist, so it would first write every element on
//! one thread: a second pass, and every page touched by that one thread. That serial
//! pass is the work a kernel's parallel passes avoid, and on a fast kernel it is a large
//! share: components of orkut take about 20 ms at 16 threads
//! (`bench/specs/components-kcore.toml`), and the serial fill of their 12 MB of parents
//! would add to that what the parallel fill of the same bytes spreads over 16 threads.
//! So the elements are written in parallel into the vector's spare capacity, and one
//! `set_len` takes them. This is the core's only `unsafe` code (CONTRIBUTING.md,
//! "`unsafe`").

#![allow(unsafe_code)]

use std::alloc::Allocator;

use super::{GRAIN, Segment};
use crate::par;

/// A segment of `len` elements from `allocator`, element `k` being `f(start + k)`,
/// written in parallel; `None` if the allocator refused.
pub(super) fn segment<T, F>(
    allocator: &'static (dyn Allocator + Sync),
    start: usize,
    len: usize,
    f: &F,
) -> Option<Segment<T>>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    let mut segment = Vec::new_in(allocator);
    segment.try_reserve_exact(len).ok()?;
    par::for_each_chunk_mut(
        &mut segment.spare_capacity_mut()[..len],
        GRAIN,
        |at, chunk| {
            for (i, slot) in (start + at..).zip(chunk) {
                slot.write(f(i));
            }
        },
    );
    // SAFETY: the capacity is at least `len`, and every element of `0..len` is
    // initialized: `for_each_chunk_mut` hands out each element of the slice in exactly
    // one chunk, and returns after every call returned (a panic in `f` propagates before
    // this line). The elements need no drop, so none is lost if it never runs.
    unsafe { segment.set_len(len) };
    Some(segment)
}
