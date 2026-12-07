// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `MmapSource::read_at` out of a cold file into a page-aligned buffer keeps the
//! kernel's read-ahead: it takes about as many major faults as a walk over the pages
//! front to back. A copy that runs back to front takes many more: one `memcpy` per
//! read took 960 here where the walk took 1 (exploratory, #589).
//!
//! Why safe code is not enough: dropping a file's pages from the page cache is
//! `posix_fadvise`, a foreign call, and a buffer that starts on a page is an allocation
//! with that alignment, which a `Vec` cannot ask for.
//!
//! Miri test: none possible. Miri cannot run foreign calls, map files or count page
//! faults; the test runs natively on Linux.

#![cfg(target_os = "linux")]
#![allow(unsafe_code)]

use crate::scratch;

use std::alloc::Layout;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::Path;

use everygraph_core::ByteSource;
use everygraph_io::{MmapSource, memory_backed};

const PAGE: usize = 4096;
const READ: usize = 1 << 20;
const FILE: usize = 64 * READ;

/// Major faults of the calling thread: field 12 of `/proc/thread-self/stat` (proc(5)).
fn major_faults() -> u64 {
    let stat = std::fs::read_to_string("/proc/thread-self/stat").unwrap();
    // The fields after the command name, which ends at the last ')': state is field 3.
    let mut fields = stat[stat.rfind(')').unwrap() + 1..].split_whitespace();
    fields.nth(9).unwrap().parse().unwrap()
}

/// Drops the file's pages from the page cache. No map of it may be live.
fn evict(path: &Path) {
    let file = File::open(path).unwrap();
    file.sync_all().unwrap();
    // SAFETY: `posix_fadvise` takes the descriptor of `file`, open for the whole call,
    // and integers; it touches no memory of ours.
    let status = unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    assert_eq!(status, 0);
}

fn byte(at: usize) -> u8 {
    u8::try_from(at % 251).unwrap()
}

#[test]
#[expect(clippy::print_stderr, reason = "a skipped test says why")]
fn a_copy_out_of_a_cold_map_reads_ahead() {
    let dir = scratch::scratch("read-ahead");
    if memory_backed(&dir) {
        eprintln!("skipped: {} keeps its files in memory", dir.display());
        return;
    }
    let path = dir.join("cold");
    std::fs::write(&path, (0..FILE).map(byte).collect::<Vec<u8>>()).unwrap();

    // The read-ahead rate of this machine: one byte of each page, front to back.
    evict(&path);
    let map = MmapSource::open(&path).unwrap();
    let before = major_faults();
    let walked = map
        .mapped()
        .iter()
        .step_by(PAGE)
        .fold(0_u64, |sum, &b| sum + u64::from(std::hint::black_box(b)));
    let forward = major_faults() - before;
    drop(map);
    assert_eq!(
        walked,
        (0..FILE)
            .step_by(PAGE)
            .map(|at| u64::from(byte(at)))
            .sum::<u64>()
    );
    assert!(forward > 0, "the file stayed in the page cache");

    // The same file through `read_at`, into a buffer that starts on a page, as each
    // piece of the file does.
    let layout = Layout::from_size_align(READ, PAGE).unwrap();
    // SAFETY: the layout's size is above zero.
    let block = unsafe { std::alloc::alloc_zeroed(layout) };
    assert!(!block.is_null());
    // SAFETY: `block` is `READ` zeroed bytes, live until the `dealloc` below, used only
    // through this slice.
    let buf = unsafe { std::slice::from_raw_parts_mut(block, READ) };
    evict(&path);
    let map = MmapSource::open(&path).unwrap();
    let before = major_faults();
    for at in (0..FILE).step_by(READ) {
        map.read_at(at as u64, buf).unwrap();
        assert!(buf.iter().enumerate().all(|(i, &b)| b == byte(at + i)));
    }
    let copied = major_faults() - before;
    drop(map);
    // SAFETY: allocated above with this layout; `buf` is not used again.
    unsafe { std::alloc::dealloc(block, layout) };

    let reads = (FILE / READ) as u64;
    assert!(
        copied <= 2 * forward + reads,
        "{copied} major faults to copy {FILE} bytes, against {forward} to walk them"
    );
}
