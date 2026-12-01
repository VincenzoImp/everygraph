// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `pin_heap` by its effect, in a process of its own (this test binary has one test):
//! once a large block from the heap is freed, blocks below it still go back to the
//! system when they are freed. Unpinned, glibc raises its mmap threshold to the freed
//! block's size and keeps the later blocks in its heap.

#![cfg(all(target_os = "linux", target_env = "gnu"))]
#![forbid(unsafe_code)]

/// `RssAnon` of this process, in bytes.
fn rss_anon() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    status
        .lines()
        .find_map(|l| l.strip_prefix("RssAnon:"))
        .and_then(|v| v.trim().strip_suffix("kB"))
        .and_then(|kib| kib.trim().parse::<u64>().ok())
        .expect("RssAnon")
        << 10
}

#[test]
fn freed_blocks_below_a_freed_large_block_go_back_to_the_system() {
    everygraph_io::pin_heap();
    drop(std::hint::black_box(vec![1_u8; 8 << 20]));
    let before = rss_anon();
    let blocks: Vec<Vec<u8>> = (0..32).map(|_| vec![1_u8; 1 << 20]).collect();
    // A block after them in the heap, still held, so that the heap cannot shrink past
    // them: larger than any free piece before them.
    let after = std::hint::black_box(vec![1_u8; 512 << 10]);
    drop(std::hint::black_box(blocks));
    let kept = rss_anon().saturating_sub(before);
    drop(after);
    assert!(kept < 8 << 20, "{kept} bytes kept of 32 MiB freed");
}
