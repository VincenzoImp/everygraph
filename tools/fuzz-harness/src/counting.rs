// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Counting`], a global allocator that passes every call to `System` and counts the
//! bytes requested: the bytes in use and their peak.
//!
//! `everygraph-memtest` has a richer one, but depending on it turns on the core's
//! `parallel` feature, which the fuzz builds leave off (one thread per input).
//!
//! Why safe code is not enough: safe code cannot replace the global allocator. Each
//! `unsafe` block is one call to `System`.
//!
//! Miri test: `tools/fuzz.sh miri adjacency` (the replay installs it).

#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// Whether [`Counting`] is the global allocator of this program.
pub(crate) fn installed() -> bool {
    // Nothing else changes the counter, and the program has allocated by now.
    std::hint::black_box(Box::new(0_u8));
    LIVE.load(Relaxed) > 0
}

/// Restarts the peak from the bytes in use now, which are returned.
pub(crate) fn start() -> usize {
    let now = LIVE.load(Relaxed);
    PEAK.store(now, Relaxed);
    now
}

/// The most bytes in use since [`start`].
pub(crate) fn peak() -> usize {
    PEAK.load(Relaxed)
}

fn grew(bytes: usize) {
    let now = LIVE.fetch_add(bytes, Relaxed) + bytes;
    PEAK.fetch_max(now, Relaxed);
}

/// The counting allocator (module documentation).
#[derive(Debug)]
pub struct Counting;

// SAFETY: every block comes from `System` and goes back to it with the layout it was
// allocated with; the counters do not touch the blocks, and counting allocates nothing.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract for `alloc` is passed on unchanged.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as for `alloc`.
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: `ptr` was allocated by `System` with `layout`.
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // The old and the new block may both exist while the data moves.
        grew(new_size);
        // SAFETY: `ptr` was allocated by `System` with `layout`, and the caller
        // guarantees that `new_size` is valid for it.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if p.is_null() {
            LIVE.fetch_sub(new_size, Relaxed);
        } else {
            LIVE.fetch_sub(layout.size(), Relaxed);
        }
        p
    }
}
