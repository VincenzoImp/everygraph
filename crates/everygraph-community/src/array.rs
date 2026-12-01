// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The crate's per-node, per-community and per-entry arrays: [`NodeArray`]s in one
//! segment, taken as slices; and parallel prefix sums.

use std::num::NonZeroUsize;

use everygraph_core::{Memory, MemoryError, NodeArray, par};

/// Elements per task when an array is summed or scanned.
pub(crate) const GRAIN: NonZeroUsize = NonZeroUsize::new(1 << 14).expect("non-zero");

/// `[f(0), …, f(len - 1)]`, made in parallel after its size is reserved.
///
/// The crate's loops index slices, so an array is one segment: always on 64-bit
/// targets. On wasm32 a segment holds a power of two of elements, at most 1 GiB
/// (768 MiB of 12-byte elements), and a longer array is refused after it is made.
pub(crate) fn array<T: Send>(
    memory: &Memory,
    purpose: &'static str,
    len: usize,
    f: impl Fn(usize) -> T + Send + Sync,
) -> Result<NodeArray<T>, MemoryError> {
    let out = NodeArray::try_from_fn(memory, purpose, len, f)?;
    match out.as_slice() {
        Some(_) => Ok(out),
        None => Err(MemoryError::AllocationFailed {
            purpose,
            bytes: out.reserved_bytes(),
        }),
    }
}

/// The values `load` reads from the counters `cells`, in an array of their own. A sum
/// that threads add to is held as atomics from the start: a `u64` array cannot be viewed
/// as `AtomicU64`s on 32-bit x86, where an `AtomicU64` is aligned to 8 bytes and a `u64`
/// to 4.
pub(crate) fn settled<A: Sync, T: Send>(
    memory: &Memory,
    purpose: &'static str,
    cells: &NodeArray<A>,
    load: impl Fn(&A) -> T + Send + Sync,
) -> Result<NodeArray<T>, MemoryError> {
    let cells = cells.whole();
    array(memory, purpose, cells.len(), |i| load(&cells[i]))
}

/// The values of an array made by [`array`], as one slice.
pub(crate) trait Whole<T> {
    fn whole(&self) -> &[T];
    fn whole_mut(&mut self) -> &mut [T];
}

impl<T> Whole<T> for NodeArray<T> {
    #[inline]
    fn whole(&self) -> &[T] {
        self.as_slice().expect("one segment, as `array` makes them")
    }

    #[inline]
    fn whole_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
            .expect("one segment, as `array` makes them")
    }
}

/// `[0, c(0), c(0) + c(1), …]`: the `len + 1` offsets of runs of `c(i)` elements, by a
/// parallel prefix sum. `count` is called twice for each `i`.
pub(crate) fn offsets(
    memory: &Memory,
    purpose: &'static str,
    len: usize,
    count: impl Fn(usize) -> u64 + Send + Sync,
) -> Result<NodeArray<u64>, MemoryError> {
    let sums = par::map_ranges(len, GRAIN, |r| r.map(&count).sum::<u64>());
    let starts: Vec<u64> = sums
        .iter()
        .scan(0, |at, &s| {
            let start = *at;
            *at += s;
            Some(start)
        })
        .collect();
    let mut out = array(memory, purpose, len + 1, |_| 0)?;
    let all = out.whole_mut();
    all[len] = sums.iter().sum();
    par::for_each_chunk_mut(&mut all[..len], GRAIN, |first, chunk| {
        let mut at = starts[first / GRAIN];
        for (i, o) in (first..).zip(chunk) {
            *o = at;
            at += count(i);
        }
    });
    Ok(out)
}
