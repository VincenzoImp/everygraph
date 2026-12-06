// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`PAGES`]: buffers of [`LARGE_BLOCK`] bytes or more get pages of their own.
//!
//! A general allocator keeps blocks that were freed and hands them out again. glibc does
//! that for every block below its mmap threshold, which starts at 128 KiB and rises
//! after each free of a mapped block, up to 32 MiB (mallopt(3)). In the dictionary
//! builds of PR #158 and PR #203 the process held 1.2–2.3× the budget while the ledger
//! stayed within it (exploratory runs). Here a large block is mapped on its own, so what
//! the process keeps of freed blocks is a choice this module makes and a ledger can see.
//! Smaller blocks go to the global allocator; glibc maps none of them, so the blocks that
//! come through here never raise its threshold. Blocks that other code takes from the
//! global allocator directly still can, unless that allocator is [`Heap`](crate::Heap),
//! which maps them as this module does.
//!
//! **Freed blocks are kept for reuse** (`Kept`), at most [`KEPT_BLOCKS`] of them. A
//! kernel called again, or one that makes and drops its arrays at every level, then gets
//! pages that are already faulted in. Unmapping every freed block made `wcc` called 9
//! times on orkut 1.10× slower than with glibc's reuse, and Leiden on roadNet-CA 1.08×
//! slower, with 116,155 minor page faults against 18,225 (exploratory A/B, PR #527 and
//! the review of PR #536). A request takes the smallest kept block that holds it, and
//! the tail it does not need is unmapped. A root [`Budget`](everygraph_core::Budget)
//! counts the kept bytes as held: after every reservation made in it, by itself or by a
//! budget inside it (a call's claim included), it has blocks given back until the ledger
//! and the kept blocks together are within its limit. A block is mapped only after the
//! reservation that pays for it, and a free turns a live block into a kept one, so what
//! the process maps stays within the root's limit, as long as every budget that uses
//! these pages is the process's one root or inside it.
//!
//! Two costs come with mapping:
//!
//! - A mapped block holds its size rounded up to whole pages: at most one page more per
//!   block, 3.1 % at the smallest mapped size. [`PAGES`] states the rule
//!   ([`Pages::rounding`](everygraph_core::Pages::rounding)): a `NodeArray` reserves
//!   its blocks so rounded, a kept block cut to a request keeps the same whole pages,
//!   and a plan adds the most the rounding can add to the arrays it counts. A growing
//!   `SegVec` reserves its capacity; the reserve carries its last page.
//! - Every live or kept mapped block is one kernel mapping, unless it touches a
//!   neighbour. A process may hold `vm.max_map_count` mappings (65,530 by default on
//!   Linux); past that, `mmap` fails and so does the allocation. The containers that use
//!   these pages allocate fallibly, so a build then ends with `AllocationFailed` instead
//!   of an abort. Reaching the limit takes about 65,000 live blocks, 8 GiB or more of
//!   them.
//!
//! Why safe code is not enough: std has no anonymous maps, and an allocator is an
//! `unsafe impl`. Each `unsafe` block is one call: `mmap`, `mremap` or `munmap` of a
//! region this module mapped, `sysconf`, a copy between two live blocks, zeroing a kept
//! block, or the global allocator's `deallocate`, `grow` or `shrink` with the caller's
//! pointer.
//!
//! Miri test: `cargo +nightly miri test -p everygraph-io --lib pages::`, and the
//! crate's `--test pages` and `--test page_blocks`. Miri has `mmap` and `munmap` of
//! whole regions; the 2 MiB trim and `mremap` are left out under Miri and reached by
//! the native tests and by `everygraph-ingest`'s `tests/retention.rs`.

#![allow(unsafe_code)]

use std::alloc::{AllocError, Allocator, Global, Layout};
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use everygraph_core::{Kept, Pages, Rounding};

use crate::written;

/// Blocks of this size or more are mapped on their own: 128 KiB, glibc's own mmap
/// threshold before it rises. At 1 MiB the blocks between the two stayed in glibc's
/// arenas, and the 500 M-key dictionary build held 1.08–1.10× its ledger against 0.95×
/// at 128 KiB (exploratory A/B, PR #219).
pub const LARGE_BLOCK: usize = 128 << 10;

/// Freed blocks kept for reuse, at most. A kernel makes a few dozen per-node arrays and
/// per-thread buffers at a time; the kept blocks stay far below `vm.max_map_count`.
pub const KEPT_BLOCKS: usize = 256;

/// The page backend of a native build: give it to
/// [`Budget::with_pages`](everygraph_core::Budget::with_pages).
///
/// On Unix, blocks of [`LARGE_BLOCK`] bytes or more are anonymous private maps, at a
/// multiple of 2 MiB from 2 MiB on; a freed one is kept for reuse (module
/// documentation) or unmapped. Smaller blocks, and blocks aligned to more than a page,
/// come from the global allocator. Elsewhere every block does: on Windows the heap
/// commits a large block when it is allocated, and the ledger has reserved it before
/// (ADR 0002).
pub static PAGES: Pages = Pages::new("anonymous maps", &Maps)
    .keeping(&SHELF)
    .with_rounding(rounding);

/// The size of a page.
#[cfg(target_os = "linux")]
pub(crate) fn page_size() -> usize {
    sys::page()
}

/// How [`PAGES`] rounds a block aligned to at most a page: a mapped block holds whole
/// pages, and the transparent huge pages that may back a map lie inside it. On Windows
/// the heap's own rounding is not counted (ADR 0034).
fn rounding() -> Rounding {
    if cfg!(unix) {
        Rounding {
            from: everygraph_core::widen(LARGE_BLOCK),
            page: everygraph_core::widen(sys::page()),
        }
    } else {
        Rounding::NONE
    }
}

struct Maps;

/// The freed blocks kept for reuse, and their bytes.
static SHELF: Shelf = Shelf {
    blocks: Mutex::new(Vec::new()),
    bytes: AtomicU64::new(0),
};

struct Shelf {
    /// Each block's start and length, a whole number of pages as [`sys::map`] mapped.
    blocks: Mutex<Vec<Block>>,
    bytes: AtomicU64,
}

struct Block {
    start: NonNull<u8>,
    len: usize,
}

// SAFETY: a kept block is owned by the shelf alone: no reference to its pages exists
// until `take` hands it out, so its pointer can move between threads.
unsafe impl Send for Block {}

impl Shelf {
    fn lock(&self) -> MutexGuard<'_, Vec<Block>> {
        self.blocks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The smallest kept block of at least `len` bytes (a whole number of pages), cut to
    /// `len`; `None` if no block is that large.
    fn take(&self, len: usize) -> Option<NonNull<u8>> {
        let mut blocks = self.lock();
        // Miri unmaps only whole regions, so there a block is reused at its own length.
        // A block moved by `mremap` may not start on a huge page, which a map of that
        // size does.
        let fits = |b: &Block| {
            (b.len == len || (b.len > len && !cfg!(miri)))
                && (len < sys::HUGE_PAGE
                    || cfg!(miri)
                    || b.start.addr().get().is_multiple_of(sys::HUGE_PAGE))
        };
        let (at, _) = blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| fits(b))
            .min_by_key(|(_, b)| b.len)?;
        let block = blocks.swap_remove(at);
        drop(blocks);
        if block.len > len {
            // SAFETY: `len` and `block.len` are whole pages, so the tail is the end of
            // the block's map, page-aligned, and nothing refers to it.
            unsafe { sys::unmap_tail(block.start, block.len, len) };
        }
        // After the unmap (`maps_in_use`).
        self.bytes
            .fetch_sub(everygraph_core::widen(block.len), Ordering::Release);
        allocated();
        Some(block.start)
    }

    /// Keeps the freed block at `start` of `len` bytes, a whole number of pages; `false`
    /// when [`KEPT_BLOCKS`] are kept already.
    fn keep(&self, start: NonNull<u8>, len: usize) -> bool {
        let mut blocks = self.lock();
        if blocks.len() >= KEPT_BLOCKS {
            return false;
        }
        blocks.push(Block { start, len });
        self.bytes
            .fetch_add(everygraph_core::widen(len), Ordering::Relaxed);
        true
    }

    /// Unmaps kept blocks, the largest first (the fewest maps to undo), until `bytes` are
    /// unmapped or none is left; returns the bytes unmapped.
    fn unmap(&self, bytes: u64) -> u64 {
        let mut given = 0;
        while given < bytes {
            let block = {
                let mut blocks = self.lock();
                let Some((at, _)) = blocks.iter().enumerate().max_by_key(|(_, b)| b.len) else {
                    break;
                };
                blocks.swap_remove(at)
            };
            let len = everygraph_core::widen(block.len);
            // SAFETY: the shelf owned the block, a whole map of `block.len` bytes that
            // `sys::map` made; nothing refers to it.
            unsafe { sys::unmap_block(block.start, block.len) };
            // After the unmap (`maps_in_use`).
            self.bytes.fetch_sub(len, Ordering::Release);
            given += len;
        }
        given
    }
}

/// The kept blocks, and the bytes written to files and not yet on the drive
/// ([`written`]): both are memory the process holds beside its ledger and can give back.
impl Kept for Shelf {
    fn bytes(&self) -> u64 {
        self.bytes.load(Ordering::Relaxed) + written::unsynced()
    }

    fn give_back(&self, bytes: u64) {
        let given = self.unmap(bytes);
        if given < bytes {
            // A writeback that fails here fails the next write of its file.
            let _ = written::give_back(bytes - given);
        }
    }

    fn room(&self, bytes: u64) {
        written::set_room(if bytes == u64::MAX {
            bytes
        } else {
            bytes.saturating_sub(self.bytes.load(Ordering::Relaxed))
        });
    }
}

/// Bytes of the kept blocks alone: anonymous memory, unlike the written bytes that
/// [`PAGES`] counts with them.
pub(crate) fn kept_blocks() -> u64 {
    SHELF.bytes.load(Ordering::Acquire)
}

/// Unmaps every kept block, and returns their bytes. The written bytes stay: a
/// writeback does not lower the process's anonymous memory.
pub(crate) fn give_back_blocks() -> u64 {
    SHELF.unmap(u64::MAX)
}

/// Whether a block of `layout` is mapped on its own.
pub(crate) fn mapped(layout: Layout) -> bool {
    cfg!(unix) && layout.size() >= LARGE_BLOCK && layout.align() <= sys::page()
}

/// Whether a mapped block is resized in place by the kernel (`mremap`, Linux only; not
/// under Miri, which does not have it).
pub(crate) const REMAP: bool = cfg!(any(target_os = "linux", target_os = "android")) && !cfg!(miri);

// SAFETY: a block is mapped exactly when `mapped(layout)`, a function of the layout
// alone, and `deallocate` gets the layout the block was allocated with (or one of the
// same size and alignment), so it frees each block the way it was made. A mapped block
// is `layout.size()` bytes of fresh pages, zeroed, page-aligned, owned by no one else
// until it is unmapped. `grow` and `shrink` pass a block that is not mapped before or
// after to `Global`, move a mapped block to a mapped size with `mremap`, which keeps
// its bytes and gives the same kind of block, and make any other change by allocate,
// copy, deallocate, which keeps the rule too.
unsafe impl Allocator for Maps {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if !mapped(layout) {
            return Global.allocate(layout);
        }
        let start = map_or_reuse(layout.size()).ok_or(AllocError)?.0;
        Ok(NonNull::slice_from_raw_parts(start, layout.size()))
    }

    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if !mapped(layout) {
            return Global.allocate_zeroed(layout);
        }
        let (start, reused) = map_or_reuse(layout.size()).ok_or(AllocError)?;
        if reused {
            // SAFETY: the block is `layout.size()` bytes or more, and the caller gets it
            // only after this.
            unsafe { start.as_ptr().write_bytes(0, layout.size()) };
        }
        // Fresh anonymous pages are zero.
        Ok(NonNull::slice_from_raw_parts(start, layout.size()))
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        if mapped(layout) {
            let len = layout.size().next_multiple_of(sys::page());
            if !SHELF.keep(ptr, len) {
                // SAFETY: the block is mapped, so `allocate` made it with `sys::map` of
                // this size or took a kept block cut to it; the caller guarantees it is
                // live and not used again.
                unsafe { sys::unmap_block(ptr, layout.size()) };
            }
        } else {
            // SAFETY: the block is not mapped, so `allocate` took it from `Global` with
            // this layout; the caller guarantees it is live and not used again.
            unsafe { Global.deallocate(ptr, layout) };
        }
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if !mapped(old) && !mapped(new) {
            // SAFETY: the block came from `Global` with `old`; the caller's guarantees
            // for `grow` are passed on unchanged.
            return unsafe { Global.grow(ptr, old, new) };
        }
        if REMAP && mapped(old) && mapped(new) {
            // SAFETY: `ptr` is a mapped block of `old.size()` bytes (the caller's
            // guarantee and `mapped(old)`), and the caller gives it up on success.
            return unsafe { sys::remap(ptr, old.size(), new.size()) }
                .map(|start| NonNull::slice_from_raw_parts(start, new.size()))
                .ok_or(AllocError);
        }
        // SAFETY: the caller's guarantees for `grow`, passed on unchanged.
        unsafe { default_resize(self, ptr, old, new) }
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if !mapped(old) && !mapped(new) {
            // SAFETY: as in `grow`, for `shrink`.
            return unsafe { Global.shrink(ptr, old, new) };
        }
        if REMAP && mapped(old) && mapped(new) {
            // SAFETY: as in `grow`.
            return unsafe { sys::remap(ptr, old.size(), new.size()) }
                .map(|start| NonNull::slice_from_raw_parts(start, new.size()))
                .ok_or(AllocError);
        }
        // SAFETY: the caller's guarantees for `shrink`, passed on unchanged.
        unsafe { default_resize(self, ptr, old, new) }
    }
}

/// Bytes of every map this module made, live or kept.
static MAPPED: AtomicU64 = AtomicU64::new(0);

/// Records that the maps of this module grew by `grown` bytes and shrank by `shrunk`.
#[cfg(unix)]
fn remapped(grown: usize, shrunk: usize) {
    // One change, so that no reader sees both sizes counted.
    if grown >= shrunk {
        MAPPED.fetch_add(everygraph_core::widen(grown - shrunk), Ordering::Relaxed);
    } else {
        MAPPED.fetch_sub(everygraph_core::widen(shrunk - grown), Ordering::Relaxed);
    }
    allocated();
}

/// Bytes of the maps in use: every map less the kept blocks. A kept block leaves the
/// shelf's count only after its unmap has left [`MAPPED`] (`Release`), and the count is
/// read first (`Acquire`), so during an unmap the figure can read low but never high.
fn maps_in_use() -> u64 {
    let kept = SHELF.bytes.load(Ordering::Acquire);
    MAPPED.load(Ordering::Relaxed).saturating_sub(kept)
}

/// Tells the ledgers of the process what it has allocated (`everygraph_core::untracked`),
/// when [`Heap`](crate::Heap) is its global allocator: the blocks the heap counts and the
/// maps in use, but not the kept blocks, which a root ledger counts as held itself.
pub(crate) fn allocated() {
    if let Some(small) = crate::heap::small() {
        everygraph_core::untracked::allocated(small.saturating_add(maps_in_use()));
    }
}

/// A block of `size` bytes, rounded up to whole pages: a kept one if one is large enough
/// (`true`), else a fresh map.
fn map_or_reuse(size: usize) -> Option<(NonNull<u8>, bool)> {
    let len = size.checked_next_multiple_of(sys::page())?;
    match SHELF.take(len) {
        Some(start) => Some((start, true)),
        None => sys::map(size).map(|start| (start, false)),
    }
}

/// Moves a block of `old` to a new block of `new`: allocate, copy the smaller of the
/// two sizes, deallocate. What the trait's `grow` and `shrink` do by default.
///
/// # Safety
///
/// `ptr` is a live block of `maps` with layout `old`; on success the caller uses only
/// the new block.
unsafe fn default_resize(
    maps: &Maps,
    ptr: NonNull<u8>,
    old: Layout,
    new: Layout,
) -> Result<NonNull<[u8]>, AllocError> {
    let block = maps.allocate(new)?;
    // SAFETY: both blocks are live, at least this long, and distinct (the new one was
    // just allocated).
    unsafe {
        ptr::copy_nonoverlapping(
            ptr.as_ptr(),
            block.cast::<u8>().as_ptr(),
            old.size().min(new.size()),
        );
    };
    // SAFETY: the caller's guarantee: `ptr` is live with layout `old`, and is not used
    // again.
    unsafe { maps.deallocate(ptr, old) };
    Ok(block)
}

#[cfg(unix)]
pub(crate) mod sys {
    use std::ptr::{self, NonNull};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Maps of this size or more start at a multiple of it, so that the kernel can back
    /// them with transparent huge pages where it is allowed to.
    pub(super) const HUGE_PAGE: usize = 2 << 20;

    /// The size of a page, read once.
    pub(super) fn page() -> usize {
        static PAGE: AtomicUsize = AtomicUsize::new(0);
        let mut page = PAGE.load(Ordering::Relaxed);
        if page == 0 {
            // SAFETY: `sysconf` takes an integer and returns one; it touches no memory
            // of ours.
            let read = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
            page = usize::try_from(read)
                .ok()
                .filter(|p| p.is_power_of_two())
                .unwrap_or(4096);
            PAGE.store(page, Ordering::Relaxed);
        }
        page
    }

    /// Maps `len` bytes of fresh pages, read-write; at a multiple of [`HUGE_PAGE`]
    /// when `len` is at least that. The region is `len` rounded up to whole pages,
    /// which [`unmap_block`] frees.
    pub(crate) fn map(len: usize) -> Option<NonNull<u8>> {
        let rounded = len.checked_next_multiple_of(page())?;
        // Miri unmaps only whole regions, so under Miri maps are page-aligned only.
        if rounded < HUGE_PAGE || cfg!(miri) {
            return raw_map(rounded).inspect(|_| super::remapped(rounded, 0));
        }
        let padded = rounded.checked_add(HUGE_PAGE)?;
        let base = raw_map(padded)?.as_ptr();
        let head = base.addr().wrapping_neg() % HUGE_PAGE;
        let start = base.wrapping_add(head);
        let tail = padded - head - rounded;
        // Head and tail are whole pages, because `base`, `HUGE_PAGE` and `rounded` are.
        if head > 0 {
            // SAFETY: `base .. start` is the start of the map made above, outside the
            // block that is returned. A refusal leaves pages outside the count.
            let _ = unsafe { unmap(base, head) };
        }
        if tail > 0 {
            // SAFETY: the `tail` bytes after the block are the end of the same map.
            let _ = unsafe { unmap(start.wrapping_add(rounded), tail) };
        }
        super::remapped(rounded, 0);
        NonNull::new(start)
    }

    /// Frees a block of `len` bytes that [`map`] returned.
    ///
    /// # Safety
    ///
    /// `start` came from `map(len)`, and nothing uses the block any more.
    pub(crate) unsafe fn unmap_block(start: NonNull<u8>, len: usize) {
        let rounded = len.next_multiple_of(page());
        // SAFETY: the caller's guarantee: `map(len)` mapped `rounded` bytes at `start`.
        if unsafe { unmap(start.as_ptr(), rounded) } {
            super::remapped(0, rounded);
        }
    }

    /// Unmaps the pages of a block of `len` bytes after its first `keep` bytes.
    ///
    /// # Safety
    ///
    /// `start` is a map of `len` bytes that this module made, `keep < len`, both whole
    /// pages, and nothing refers to the pages after `keep`.
    pub(super) unsafe fn unmap_tail(start: NonNull<u8>, len: usize, keep: usize) {
        // SAFETY: the caller's guarantee.
        if unsafe { unmap(start.as_ptr().wrapping_add(keep), len - keep) } {
            super::remapped(0, len - keep);
        }
    }

    fn raw_map(len: usize) -> Option<NonNull<u8>> {
        // SAFETY: an anonymous private map at an address the kernel chooses overlaps
        // nothing the process holds; no file descriptor is involved (`-1`, offset 0).
        let start = unsafe {
            libc::mmap(
                ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            )
        };
        if start == libc::MAP_FAILED {
            return None;
        }
        NonNull::new(start.cast())
    }

    /// Resizes a block of `old_len` bytes that [`map`] returned to `new_len` bytes,
    /// keeping its bytes; the kernel may move it. `None` if it could not, and then the
    /// old block is unchanged.
    ///
    /// # Safety
    ///
    /// `start` came from `map(old_len)`; on success the caller uses only the new block.
    pub(crate) unsafe fn remap(
        start: NonNull<u8>,
        old_len: usize,
        new_len: usize,
    ) -> Option<NonNull<u8>> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            let old = old_len.next_multiple_of(page());
            let new = new_len.checked_next_multiple_of(page())?;
            // SAFETY: the caller's guarantee: `start` is a map of `old` bytes; with
            // `MREMAP_MAYMOVE` the kernel picks the new place itself.
            let moved =
                unsafe { libc::mremap(start.as_ptr().cast(), old, new, libc::MREMAP_MAYMOVE) };
            if moved == libc::MAP_FAILED {
                return None;
            }
            super::remapped(new, old);
            NonNull::new(moved.cast())
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        {
            let _ = (start, old_len, new_len);
            unreachable!("mremap is Linux only")
        }
    }

    /// Unmaps the pages of `start .. start + len`.
    ///
    /// # Safety
    ///
    /// This module mapped the region, `start` is page-aligned, and nothing refers to
    /// the region any more.
    ///
    /// `false` when the kernel refused: `ENOMEM` when the unmap would split a mapping
    /// and the process is at `vm.max_map_count`. The pages then stay mapped, and are
    /// lost to the process. No panic: this runs inside the global allocator.
    unsafe fn unmap(start: *mut u8, len: usize) -> bool {
        #[cfg(test)]
        super::tests::unmapping();
        // SAFETY: the caller's guarantee.
        unsafe { libc::munmap(start.cast(), len) == 0 }
    }
}

#[cfg(not(unix))]
pub(crate) mod sys {
    use std::ptr::NonNull;

    pub(super) const HUGE_PAGE: usize = 2 << 20;

    pub(super) fn page() -> usize {
        unreachable!("only Unix maps blocks")
    }

    pub(crate) fn map(_: usize) -> Option<NonNull<u8>> {
        unreachable!("only Unix maps blocks")
    }

    pub(crate) unsafe fn unmap_block(_: NonNull<u8>, _: usize) {
        unreachable!("only Unix maps blocks")
    }

    pub(super) unsafe fn unmap_tail(_: NonNull<u8>, _: usize, _: usize) {
        unreachable!("only Unix maps blocks")
    }

    pub(crate) unsafe fn remap(_: NonNull<u8>, _: usize, _: usize) -> Option<NonNull<u8>> {
        unreachable!("only Unix maps blocks")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::sync::atomic::AtomicBool;

    /// Held by each test that maps blocks, so that the counts move only with its own.
    static ALONE: Mutex<()> = Mutex::new(());

    fn alone() -> MutexGuard<'static, ()> {
        ALONE.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(unix)]
    static WATCHING: AtomicBool = AtomicBool::new(false);
    #[cfg(unix)]
    static HIGHEST: AtomicU64 = AtomicU64::new(0);

    /// Called by `sys::unmap` before each `munmap`: what an allocation on another thread
    /// would count at that moment.
    #[cfg(unix)]
    pub(super) fn unmapping() {
        if WATCHING.load(Ordering::Relaxed) {
            HIGHEST.fetch_max(maps_in_use(), Ordering::Relaxed);
        }
    }

    /// The highest count of maps in use seen while `run` unmaps.
    #[cfg(unix)]
    fn highest_while(run: impl FnOnce()) -> u64 {
        HIGHEST.store(0, Ordering::Relaxed);
        WATCHING.store(true, Ordering::Relaxed);
        run();
        WATCHING.store(false, Ordering::Relaxed);
        HIGHEST.load(Ordering::Relaxed)
    }

    /// While a kept block is unmapped, given back or cut to a request, the maps in use
    /// never count more than before or after: the block's bytes leave the kept count
    /// only once they have left the maps. The source of truth is the count when no unmap
    /// runs. With the kept count lowered first, as in run 47673675906 of the no-OOM
    /// job, the figure rose by the block's size.
    #[test]
    #[cfg(unix)]
    fn an_unmap_never_raises_the_maps_in_use() {
        let _alone = alone();
        let pages = PAGES.allocator();
        let size = 4 << 20;
        let block = pages
            .allocate(Layout::from_size_align(size, 8).unwrap())
            .unwrap();
        // SAFETY: allocated above with this layout, not used again.
        unsafe { pages.deallocate(block.cast(), Layout::from_size_align(size, 8).unwrap()) };
        let before = maps_in_use();
        let during = highest_while(|| {
            give_back_blocks();
        });
        assert!(during <= before, "{during} > {before} while given back");
        assert_eq!(maps_in_use(), before);

        // Miri unmaps only whole regions, so it never cuts a kept block.
        if cfg!(miri) {
            return;
        }
        let block = pages
            .allocate(Layout::from_size_align(size, 8).unwrap())
            .unwrap();
        // SAFETY: as above.
        unsafe { pages.deallocate(block.cast(), Layout::from_size_align(size, 8).unwrap()) };
        let cut = Layout::from_size_align(LARGE_BLOCK, 8).unwrap();
        let mut taken = None;
        let during = highest_while(|| taken = Some(pages.allocate(cut).unwrap()));
        let after = maps_in_use();
        assert_eq!(after, before + LARGE_BLOCK as u64);
        assert!(during <= after, "{during} > {after} while cut");
        // SAFETY: allocated above with `cut`, not used again.
        unsafe { pages.deallocate(taken.unwrap().cast(), cut) };
        give_back_blocks();
    }

    /// Maps of 2 MiB or more start on a 2 MiB boundary, where huge pages can back them;
    /// a block aligned to more than a page is not mapped and still aligned.
    #[test]
    #[cfg(unix)]
    #[cfg_attr(miri, ignore = "Miri's maps are page-aligned only")]
    fn large_maps_are_aligned_for_huge_pages() {
        let _alone = alone();
        let pages = || PAGES.allocator();
        use sys::HUGE_PAGE;
        for size in [HUGE_PAGE, 5 << 20] {
            let mut v: Vec<u8, _> = Vec::new_in(pages());
            v.try_reserve_exact(size).unwrap();
            assert_eq!(v.as_ptr().addr() % HUGE_PAGE, 0);
        }
        let wide = Layout::from_size_align(LARGE_BLOCK, 1 << 16).unwrap();
        assert!(!mapped(wide));
        let block = pages().allocate(wide).unwrap();
        assert_eq!(block.cast::<u8>().as_ptr().addr() % (1 << 16), 0);
        // SAFETY: allocated above with `wide`, and not used again.
        unsafe { pages().deallocate(block.cast(), wide) };
    }

    /// The core's containers allocate from the accountant's pages: their large buffers
    /// start on a 2 MiB boundary, which glibc's `malloc` never gives (its blocks start
    /// 16 bytes into a page).
    #[test]
    #[cfg(unix)]
    #[cfg_attr(miri, ignore = "Miri's maps are page-aligned only")]
    fn the_core_containers_allocate_from_the_budget_s_pages() {
        let _alone = alone();
        use everygraph_core::{Budget, Memory, NodeArray, ScratchPool};
        use std::sync::Arc;
        use sys::HUGE_PAGE;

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

    static HELD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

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
            HELD.fetch_add(block.len() as u64, std::sync::atomic::Ordering::Relaxed);
            Ok(NonNull::slice_from_raw_parts(block.cast(), layout.size()))
        }

        unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
            let whole = whole_pages(layout);
            HELD.fetch_sub(whole.size() as u64, std::sync::atomic::Ordering::Relaxed);
            // SAFETY: `allocate` took the block from `Global` with `whole`.
            unsafe { Global.deallocate(ptr, whole) };
        }
    }

    /// The ledger counts page rounding: with pages of a forced size, a `NodeArray`'s
    /// reservation is at least the bytes its segments hold, and a budget that has
    /// room for the elements but not for their pages refuses the array.
    #[test]
    fn the_ledger_counts_whole_pages() {
        let _alone = alone();
        use everygraph_core::{Budget, Memory, MemoryError, NodeArray};
        use std::sync::Arc;
        use std::sync::atomic::Ordering::Relaxed;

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
        let page = if cfg!(unix) { sys::page() } else { 1 };
        assert_eq!(
            large.reserved_bytes(),
            (LARGE_BLOCK + 1).next_multiple_of(page) as u64
        );
    }
}
