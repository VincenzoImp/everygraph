// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Heap`]: the global allocator of the command line and of the Python module, which
//! counts what it holds.
//!
//! Why safe code is not enough: replacing the global allocator is an `unsafe impl
//! GlobalAlloc`. Blocks of 128 KiB or more are mapped and unmapped through
//! `src/pages.rs`; smaller blocks go to `System`, and their bytes are counted per
//! thread. The `unsafe` blocks: `System.alloc`, `alloc_zeroed`, `dealloc` and `realloc`
//! with the caller's arguments; the `mmap`, `munmap` and `mremap` of `src/pages.rs` for
//! mapped blocks; the copy of a resize between the two kinds; the layout of a
//! `realloc`; and the `unsafe impl` itself.
//!
//! Miri test: `cargo +nightly miri test -p everygraph-io --lib heap::` (the resizes
//! across the threshold, called directly). `mremap` is left out under Miri and reached
//! by `tests/heap.rs`, which installs `Heap` as the global allocator and checks its
//! count against the blocks held on 8 threads.

#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use crate::LARGE_BLOCK;
use crate::pages::{self, REMAP, mapped, sys};

/// A global allocator for a program or an extension module built on Everygraph. A block
/// of [`LARGE_BLOCK`] bytes or more is an anonymous map of its own, as the blocks of
/// [`PAGES`](crate::PAGES) are, and it is unmapped when it is freed. A smaller block
/// comes from the system allocator. Where blocks are not mapped (see `PAGES`) every
/// block comes from the system allocator.
///
/// ```
/// #[global_allocator]
/// static HEAP: everygraph_io::Heap = everygraph_io::Heap;
/// ```
///
/// **Why large blocks are mapped.** `PAGES` serves the buffers that a ledger counts.
/// Other code takes large blocks from the global allocator: a section parsed whole, a
/// hash set of std, the columns of a piece of text. glibc raises its mmap and trim
/// thresholds each time such a block is freed (mallopt(3)), and each thread's heap then
/// keeps what it frees below them, outside every ledger: a directed ingest on 16 threads
/// held 64 MiB in its thread heaps and was OOM-killed at a budget it fits (exploratory,
/// PR #576). This allocator gives glibc no large block of the Rust code it serves. In
/// the command line, which has no other code, no threshold then moves. In a Python
/// process the host's own code (the interpreter and its libraries) still frees large
/// glibc blocks and raises the thresholds for the whole process; glibc may then keep the
/// small blocks of this allocator too, outside every count, and the reserve covers that
/// (`docs/ux-contract.md` P-21). It sets nothing for the process (no `mallopt`), so an
/// extension module can use it.
///
/// **What it counts.** The bytes of the blocks in use, mapped or not, less what the
/// ledger holds, is a fact of each run (`everygraph_core::untracked`). Mapped blocks are
/// counted exactly. Smaller blocks are counted by each thread and added to the total
/// when the thread's count has moved by more than [`LARGE_BLOCK`] bytes, as Polars and
/// `ClickHouse` count theirs: the total is within `LARGE_BLOCK` bytes a live thread of
/// the truth, and an allocation costs one add to a thread-local count. A thread adds
/// what is left when its thread-locals are destroyed. What it frees after that stays in
/// its count, so each ended thread can leave up to `LARGE_BLOCK` bytes uncounted.
///
/// **Resizes.** On Linux a mapped block grows or shrinks with `mremap`, which keeps its
/// pages. Elsewhere (macOS) each resize of a mapped block maps a new block and copies
/// the bytes; that cost is not measured.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heap;

/// Bytes of the blocks below [`LARGE_BLOCK`] in use, as the threads have added them.
static SMALL: AtomicI64 = AtomicI64::new(0);

/// Whether [`Heap`] serves this process: it has added a count.
static SERVES: AtomicBool = AtomicBool::new(false);

/// The count of a thread that has not added to [`SMALL`] yet. Far from zero, so that the
/// thread's first allocation adds, which registers [`AtExit`].
const UNREGISTERED: i64 = i64::MIN / 2;

thread_local! {
    /// What this thread allocated (or freed, below zero) since it last added to the total.
    static DRIFT: Cell<i64> = const { Cell::new(UNREGISTERED) };
    /// Adds what is left of the thread's count when the thread ends. A second
    /// thread-local, because one with a destructor is slower to reach.
    static AT_EXIT: AtExit = const { AtExit(Cell::new(false)) };
}

struct AtExit(Cell<bool>);

impl Drop for AtExit {
    fn drop(&mut self) {
        add_drift();
    }
}

/// Bytes of the blocks below [`LARGE_BLOCK`] in use; `None` when [`Heap`] does not serve
/// this process.
pub(crate) fn small() -> Option<u64> {
    SERVES
        .load(Ordering::Relaxed)
        .then(|| u64::try_from(SMALL.load(Ordering::Relaxed)).unwrap_or(0))
}

/// Counts `bytes` allocated by this thread (freed, below zero).
#[inline]
fn count(bytes: i64) {
    // After the thread-local is gone (a destructor that frees, at thread exit) the bytes
    // go to the total at once.
    let counted = DRIFT.try_with(|drift| {
        let now = drift.get().wrapping_add(bytes);
        drift.set(now);
        if now.unsigned_abs() > LARGE_BLOCK as u64 {
            add_drift();
        }
    });
    if counted.is_err() {
        add(bytes);
    }
}

/// Adds what this thread counted to the total.
#[cold]
#[inline(never)]
fn add_drift() {
    let Ok(mut bytes) = DRIFT.try_with(|drift| drift.replace(0)) else {
        return;
    };
    // The first time, register the thread's last addition and remove the offset.
    if AT_EXIT
        .try_with(|first| !first.0.replace(true))
        .unwrap_or(false)
    {
        bytes = bytes.wrapping_sub(UNREGISTERED);
    }
    add(bytes);
}

fn add(bytes: i64) {
    SMALL.fetch_add(bytes, Ordering::Relaxed);
    // A load first: a store on every addition would write a line all threads read.
    if !SERVES.load(Ordering::Relaxed) {
        SERVES.store(true, Ordering::Relaxed);
    }
    pages::allocated();
}

/// The size of a block as a count.
fn signed(size: usize) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}

// SAFETY: a block is mapped exactly when `mapped(layout)`, a function of the layout
// alone, and `dealloc` and `realloc` get the layout the block was made with, so each
// block is freed or resized the way it was made. A mapped block is `layout.size()` bytes
// of fresh, zeroed pages, page-aligned, owned by no one else until it is unmapped.
// `realloc` passes a block that is small before and after to `System`, moves a mapped
// block to a mapped size with `mremap`, which keeps its bytes, and makes any other
// change by allocate, copy, free. Counting touches no block and allocates nothing. No
// method unwinds.
//
// Not inlined: they are called from every allocation site. Inlined, they made the
// Python extension 2.0 MB larger than with the system allocator; called, 0.2 MB
// (stripped, exploratory, #582).
unsafe impl GlobalAlloc for Heap {
    #[inline(never)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if mapped(layout) {
            return sys::map(layout.size()).map_or(ptr::null_mut(), NonNull::as_ptr);
        }
        // SAFETY: the caller's guarantee for `alloc`, passed on unchanged.
        let block = unsafe { System.alloc(layout) };
        if !block.is_null() {
            count(signed(layout.size()));
        }
        block
    }

    #[inline(never)]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if mapped(layout) {
            // Fresh anonymous pages are zero.
            return sys::map(layout.size()).map_or(ptr::null_mut(), NonNull::as_ptr);
        }
        // SAFETY: the caller's guarantee for `alloc_zeroed`, passed on unchanged.
        let block = unsafe { System.alloc_zeroed(layout) };
        if !block.is_null() {
            count(signed(layout.size()));
        }
        block
    }

    #[inline(never)]
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        match NonNull::new(block) {
            // SAFETY: the block is mapped, so `alloc` or `realloc` made it with
            // `sys::map` or `sys::remap` at this size; the caller guarantees it is live
            // and not used again.
            Some(start) if mapped(layout) => unsafe { sys::unmap_block(start, layout.size()) },
            _ => {
                count(-signed(layout.size()));
                // SAFETY: the block is not mapped, so it came from `System` with this
                // layout; the caller's guarantee for `dealloc`.
                unsafe { System.dealloc(block, layout) };
            }
        }
    }

    #[inline(never)]
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller guarantees that `new_size`, rounded up to the alignment,
        // fits an `isize`; the alignment is that of a valid layout.
        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        match (mapped(layout), mapped(new), NonNull::new(block)) {
            (false, false, _) => {
                // SAFETY: the block came from `System` with `layout`; the caller's
                // guarantee for `realloc`.
                let moved = unsafe { System.realloc(block, layout, new_size) };
                if !moved.is_null() {
                    count(signed(new_size) - signed(layout.size()));
                }
                moved
            }
            (true, true, Some(start)) if REMAP => {
                // SAFETY: `start` is a mapped block of `layout.size()` bytes, which the
                // caller gives up on success.
                let moved = unsafe { sys::remap(start, layout.size(), new_size) };
                moved.map_or(ptr::null_mut(), NonNull::as_ptr)
            }
            _ => {
                // SAFETY: `new` is a valid layout of a size above zero (one of the two
                // is mapped, and the caller gives no size of zero).
                let moved = unsafe { self.alloc(new) };
                if !moved.is_null() {
                    let kept = layout.size().min(new_size);
                    // SAFETY: both blocks are live, at least this long, and distinct.
                    unsafe { ptr::copy_nonoverlapping(block, moved, kept) };
                    // SAFETY: the caller's guarantee: the old block is live with
                    // `layout`, and is not used again.
                    unsafe { self.dealloc(block, layout) };
                }
                moved
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block resized through every kind of change (small to small, small to mapped,
    /// mapped to mapped, mapped to small) keeps its bytes, and a zeroed block starts
    /// zeroed on both sides of the threshold. Called directly, not as the global
    /// allocator, so that Miri runs it. It still counts, so in this test binary the
    /// counts say that `Heap` serves the process: a test of the counts goes in a binary
    /// whose global allocator is `Heap` (`tests/heap.rs`).
    #[test]
    fn blocks_keep_their_bytes_across_the_threshold() {
        let _alone = crate::pages::tests::alone();
        let layout = |size| Layout::from_size_align(size, 8).unwrap();
        // The bytes checked: the same places at every size, so that Miri runs it in
        // seconds.
        let places = |size: usize| {
            [
                0,
                63,
                4095,
                LARGE_BLOCK - 2,
                LARGE_BLOCK,
                1 << 20,
                (3 << 20) - 1,
            ]
            .into_iter()
            .filter(move |&at| at < size)
        };
        // SAFETY: the callers pass a live block of `size` initialized bytes (zeroed, or
        // moved from a zeroed block), which nothing else uses while the slice lives.
        let bytes = |block: *mut u8, size| unsafe { std::slice::from_raw_parts_mut(block, size) };
        let mut size = 64;
        // SAFETY: a layout of a size above zero.
        let mut block = unsafe { Heap.alloc_zeroed(layout(size)) };
        assert!(!block.is_null());
        for new in [
            4096,
            LARGE_BLOCK - 1,
            LARGE_BLOCK + 1,
            3 << 20,
            LARGE_BLOCK,
            4096,
            64,
        ] {
            for at in places(size) {
                bytes(block, size)[at] = 7;
            }
            // SAFETY: the block was made with `layout(size)`, and `new` is above zero and
            // far below `isize::MAX`.
            block = unsafe { Heap.realloc(block, layout(size), new) };
            assert!(!block.is_null());
            for at in places(size.min(new)) {
                assert_eq!(bytes(block, new)[at], 7, "{size} to {new}");
            }
            size = new;
        }
        // SAFETY: the block has `layout(size)` since the last `realloc`, and is not used
        // again.
        unsafe { Heap.dealloc(block, layout(size)) };
        for size in [LARGE_BLOCK - 1, LARGE_BLOCK] {
            // SAFETY: a layout of a size above zero.
            let block = unsafe { Heap.alloc_zeroed(layout(size)) };
            assert!(!block.is_null());
            assert!(places(size).all(|at| bytes(block, size)[at] == 0));
            // SAFETY: made above with this layout, and not used again.
            unsafe { Heap.dealloc(block, layout(size)) };
        }
    }
}
