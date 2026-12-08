// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Blocks of the page backend and of [`Heap`] on both sides of the large-block threshold:
//! zeroed, they hold what is written, and they are grown and shrunk across it; large
//! ones are aligned for huge pages, and the ledger counts their whole pages.
//!
//! Why safe code is not enough: the page backend is an `Allocator`, whose blocks are raw
//! pointers; reading and writing them, and giving them back, is `unsafe`.
//!
//! Miri test: `cargo +nightly miri test -p everygraph-io --test page_blocks`.

#![allow(unsafe_code)]
#![allow(
    clippy::disallowed_methods,
    reason = "test code sizes its buffers directly"
)]

use std::alloc::{AllocError, Allocator, Global, GlobalAlloc, Layout};
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;

use everygraph_core::{Budget, Memory, MemoryError, NodeArray, Pages, Rounding};
use everygraph_io::{Heap, LARGE_BLOCK, PAGES};

/// Where huge pages can back a map: 2 MiB.
#[cfg(unix)]
const HUGE_PAGE: usize = 2 << 20;

fn pages() -> &'static (dyn Allocator + Sync) {
    PAGES.allocator()
}

/// The bytes a test checks in a block of `size`: the ends and a few between, so
/// that the test runs in seconds under Miri, which interprets every byte it reads.
fn probes(size: usize) -> impl Iterator<Item = usize> {
    (0..16).map(move |i| i * (size - 1) / 15)
}

/// Blocks on both sides of the threshold start zeroed, hold what is written to
/// them, and are freed without error.
#[test]
fn blocks_below_and_above_the_threshold_work() {
    for size in [
        1,
        4096,
        LARGE_BLOCK - 1,
        LARGE_BLOCK,
        LARGE_BLOCK + 1,
        3 << 20,
    ] {
        let layout = Layout::from_size_align(size, 8).unwrap();
        let block = pages().allocate_zeroed(layout).unwrap();
        let start = block.cast::<u8>().as_ptr();
        // SAFETY: `at < size`: every byte is inside the block, which nothing else uses.
        let byte = |at: usize| unsafe { start.add(at) };
        for at in probes(size) {
            // SAFETY: as above.
            assert_eq!(unsafe { byte(at).read() }, 0);
        }
        for at in probes(size) {
            // SAFETY: as above.
            unsafe { byte(at).write(7) };
        }
        for at in probes(size) {
            // SAFETY: as above.
            assert_eq!(unsafe { byte(at).read() }, 7);
        }
        // SAFETY: allocated above with `layout`, and not used again.
        unsafe { pages().deallocate(block.cast(), layout) };
    }
}

/// A vector that grows across the threshold, grows again, and shrinks back below
/// it keeps its bytes: each step frees the old block the way it was made.
#[test]
fn growth_and_shrinking_cross_the_threshold() {
    let mut v: Vec<u8, _> = Vec::new_in(pages());
    v.extend_from_slice(b"pages");
    for capacity in [LARGE_BLOCK, 3 << 20, 9 << 20] {
        v.try_reserve_exact(capacity - v.len()).unwrap();
        assert_eq!(v.capacity(), capacity);
        assert_eq!(&v[..5], b"pages");
    }
    v.shrink_to(2 << 20);
    assert_eq!(&v[..5], b"pages");
    v.shrink_to_fit();
    assert_eq!((v.capacity(), &v[..]), (5, &b"pages"[..]));
}

/// The core's containers allocate from the accountant's pages: their large buffers
/// start on a 2 MiB boundary, which glibc's `malloc` never gives (its blocks start
/// 16 bytes into a page).
#[test]
#[cfg(unix)]
#[cfg_attr(miri, ignore = "Miri's maps are page-aligned only")]
fn the_core_containers_allocate_from_the_budget_s_pages() {
    use everygraph_core::ScratchPool;

    let memory = Memory::from(Arc::new(Budget::unlimited().with_pages(PAGES)));
    assert_eq!(memory.pages().name(), PAGES.name());
    let ranks = NodeArray::try_from_fn(&memory, "ranks", 1 << 20, |_| 0_u32).unwrap();
    assert_eq!(ranks.as_slice().unwrap().as_ptr().addr() % HUGE_PAGE, 0);
    let pool = ScratchPool::try_new(&memory, "tables", 2, 1 << 20, 0_u32).unwrap();
    let lent = pool.with(|buffer| buffer.as_ptr().addr()).unwrap();
    assert_eq!(lent % HUGE_PAGE, 0);
}

/// A backend with pages of a forced size, larger than any host's: each block is
/// its size rounded up to whole pages, and it counts the bytes it holds.
struct Forced;

const FORCED_PAGE: u64 = 1 << 16;

static HELD: AtomicU64 = AtomicU64::new(0);

fn forced() -> Rounding {
    Rounding {
        from: 1,
        page: FORCED_PAGE,
    }
}

fn whole_pages(layout: Layout) -> Layout {
    let size = usize::try_from(forced().block(layout.size() as u64)).unwrap();
    Layout::from_size_align(size, layout.align()).unwrap()
}

// SAFETY: every block comes from `Global` with the rounded layout, and goes back to
// it with the same rounded layout.
unsafe impl Allocator for Forced {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let block = Global.allocate(whole_pages(layout))?;
        HELD.fetch_add(block.len() as u64, Relaxed);
        Ok(NonNull::slice_from_raw_parts(block.cast(), layout.size()))
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        let whole = whole_pages(layout);
        HELD.fetch_sub(whole.size() as u64, Relaxed);
        // SAFETY: `allocate` took the block from `Global` with `whole`.
        unsafe { Global.deallocate(ptr, whole) };
    }
}

/// The ledger counts page rounding: with pages of a forced size, a `NodeArray`'s
/// reservation is at least the bytes its segments hold, and a budget that has
/// room for the elements but not for their pages refuses the array.
#[test]
fn the_ledger_counts_whole_pages() {
    static FORCED: Forced = Forced;
    let pages = Pages::new("forced", &FORCED).with_rounding(forced);
    // Every length up to three segments, at segment sizes below, at and above a page.
    let shapes = [10, 13, 15].into_iter().flat_map(|bits: u32| {
        let lens = (0..=3 << bits).step_by((1 << bits) / 16 + 1);
        lens.chain([1 << bits, (1 << bits) + 1, 3 << bits])
            .map(move |len| (len, bits))
    });
    // Miri interprets every byte written: a few shapes there.
    for (len, bits) in shapes.take(if cfg!(miri) { 6 } else { usize::MAX }) {
        let budget = Arc::new(Budget::unlimited().with_pages(pages));
        let memory = Memory::from(Arc::clone(&budget));
        let before = HELD.load(Relaxed);
        let array =
            NodeArray::try_from_fn_segmented(&memory, "test", len, bits, |_| 0_u64).unwrap();
        let held = HELD.load(Relaxed) - before;
        let rounded = array.reserved_bytes() > 8 * len as u64;
        assert!(array.reserved_bytes() >= held, "{len} in 2^{bits}");
        assert_eq!(rounded, held > 8 * len as u64, "{len} in 2^{bits}");
        drop(array);

        let tight = Memory::from(Arc::new(Budget::new(8 * len as u64).with_pages(pages)));
        let made = NodeArray::try_from_fn_segmented(&tight, "test", len, bits, |_| 0_u64);
        assert_eq!(matches!(made, Err(MemoryError::Budget(_))), rounded);
    }

    // The page backend of a native build: a block below `LARGE_BLOCK` holds its
    // size, a mapped one whole pages.
    let memory = Memory::from(Arc::new(Budget::unlimited().with_pages(PAGES)));
    let small = NodeArray::try_from_fn(&memory, "small", 3, |_| 0_u8).unwrap();
    assert_eq!(small.reserved_bytes(), 3);
    let large = NodeArray::try_from_fn(&memory, "large", LARGE_BLOCK + 1, |_| 0_u8).unwrap();
    let page = if cfg!(unix) { PAGES.rounding().page } else { 1 };
    assert_eq!(
        large.reserved_bytes(),
        (LARGE_BLOCK as u64 + 1).next_multiple_of(page)
    );
}

/// A block of [`Heap`] resized through every kind of change (small to small, small to
/// mapped, mapped to mapped, mapped to small) keeps its bytes, and a zeroed block starts
/// zeroed on both sides of the threshold. Called directly, not as the global allocator,
/// so that Miri runs it. It still counts, so the counts of this binary say nothing: a
/// test of the counts goes in a binary whose global allocator is `Heap`
/// (`tests/heap.rs`).
#[test]
fn blocks_keep_their_bytes_across_the_threshold() {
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
