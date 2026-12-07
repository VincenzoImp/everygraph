// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Blocks of the page backend on both sides of the large-block threshold: zeroed, they
//! hold what is written, and they are grown and shrunk across it.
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

use std::alloc::{Allocator, Layout};

use everygraph_io::{LARGE_BLOCK, PAGES};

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
