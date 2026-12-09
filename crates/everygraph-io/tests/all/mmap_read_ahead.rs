// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `MmapSource::read_at` out of a cold file into a page-aligned buffer keeps the
//! kernel's read-ahead: it takes about as many major faults as a walk over the pages
//! front to back. A copy that runs back to front takes many more (`docs/FINDINGS.md`,
//! "Memory and native I/O"). The advice of a source reaches the kernel's read-ahead for
//! the range it names.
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
use std::ops::Range;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

use everygraph_core::{AccessHint, ByteSource, ReadModes};
use everygraph_io::{FileRange, FileSource, MmapSource, memory_backed};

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

/// Drops the file's pages from the page cache and checks that none is left. No map of it
/// may be live. A drop skips a page still under read (an earlier `WillNeed` returns
/// before its read ends) or held by another CPU's batch; reading the file waits for every
/// read in flight, so a later drop takes those pages.
fn evict(path: &Path) {
    let file = File::open(path).unwrap();
    file.sync_all().unwrap();
    let len = file.metadata().unwrap().len();
    for _ in 0..8 {
        // SAFETY: `posix_fadvise` takes the descriptor of `file`, open for the whole
        // call, and integers; it touches no memory of ours.
        let status =
            unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
        assert_eq!(status, 0);
        let left = FileRange::new(&file, 0..len)
            .unwrap()
            .cached_bytes()
            .unwrap();
        if left == 0 {
            return;
        }
        std::io::copy(&mut File::open(path).unwrap(), &mut std::io::sink()).unwrap();
    }
    panic!("{} stays in the page cache", path.display());
}

/// A directory of this process alone: worktrees share the target directory, and another
/// run of the same test would touch the page cache of its file.
fn private(name: &str) -> PathBuf {
    scratch::scratch(&format!("{name}-{}", std::process::id()))
}

fn byte(at: usize) -> u8 {
    u8::try_from(at % 251).unwrap()
}

#[test]
#[expect(clippy::print_stderr, reason = "a skipped test says why")]
fn a_copy_out_of_a_cold_map_reads_ahead() {
    let dir = private("read-ahead");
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
    std::fs::remove_dir_all(dir).unwrap();
}

/// Advice reaches the page cache for the range it names, on a file read through the cache
/// or mapped, each step from a file with no page cached. `WillNeed` reads the range in,
/// forward from its start (`posix_fadvise(2)`, `madvise(2)`), and an empty range nothing.
/// Under `Random` a read or a touch of a map reads in its page without read-ahead. Under
/// `Sequential` a touch of a map reads on from its page, none before it. A direct source
/// takes no advice. The source of truth is the kernel's page cache (`cachestat` or
/// `mincore`, through `FileRange::cached_bytes`). The bounds leave the kernel room to
/// round a read to its folios, never to read ahead.
#[test]
#[expect(clippy::print_stderr, reason = "a skipped test says why")]
fn advice_reaches_the_page_cache_for_the_range_it_names() {
    let dir = private("advice");
    if memory_backed(&dir) {
        eprintln!("skipped: {} keeps its files in memory", dir.display());
        return;
    }
    let path = dir.join("cold");
    std::fs::write(&path, (0..FILE).map(byte).collect::<Vec<u8>>()).unwrap();
    let file = File::open(&path).unwrap();
    let cached = |range: Range<usize>| {
        let range = range.start as u64..range.end as u64;
        FileRange::new(&file, range)
            .unwrap()
            .cached_bytes()
            .unwrap()
    };
    // A few pages in the middle, fewer than the kernel reads ahead at most for advice.
    let at = 4 * READ;
    let named = at..at + 4 * PAGE;
    let page = |at: usize| at..at + 1;
    let advised = |source: &dyn ByteSource, range: Range<usize>, hint: AccessHint| {
        source.advise(range.start as u64..range.end as u64, hint);
    };
    for name in ["pread", "mmap"] {
        let open = |path: &Path| -> Box<dyn ByteSource> {
            if name == "pread" {
                Box::new(FileSource::open(path).unwrap())
            } else {
                Box::new(MmapSource::open(path).unwrap())
            }
        };
        evict(&path);
        let source = open(&path);
        advised(&*source, at + 100..at + 100, AccessHint::WillNeed);
        assert_eq!(cached(0..FILE), 0, "{name}: an empty range");
        advised(&*source, named.clone(), AccessHint::WillNeed);
        assert_eq!(cached(named.clone()), 4 * PAGE as u64, "{name}: the range");
        assert_eq!(cached(0..at), 0, "{name}: nothing before the range");
        // `at` starts a 2 MiB folio, the largest the page cache holds.
        assert!(cached(0..FILE) <= 2 * READ as u64, "{name}: near the range");
        drop(source);

        evict(&path);
        let source = open(&path);
        advised(&*source, 0..FILE, AccessHint::Random);
        // At the start of the file, where the kernel's first read-ahead is widest.
        match source.as_slice() {
            Some(bytes) => assert_eq!(std::hint::black_box(bytes[0]), byte(0)),
            None => source.read_at(0, &mut [0; PAGE]).unwrap(),
        }
        // Without the advice, the kernel reads at least 4 pages for this first read
        // under its default 128 KiB window (`get_init_ra_size` in mm/readahead.c), and
        // around the page for a fault.
        let random = cached(0..FILE);
        assert!(
            (PAGE as u64..4 * PAGE as u64).contains(&random),
            "{name}: one page at random, {random} bytes cached"
        );
        drop(source);
    }
    // Sequential on a map: the read-ahead starts at the page touched; without the advice,
    // the kernel reads around it.
    evict(&path);
    let map = MmapSource::open(&path).unwrap();
    advised(&map, 0..FILE, AccessHint::Sequential);
    assert_eq!(std::hint::black_box(map.mapped()[at]), byte(at));
    assert_eq!(cached(0..at), 0, "nothing before the page touched");
    assert!(cached(page(at)) > 0);
    drop(map);

    evict(&path);
    let direct = FileSource::open_direct(&path).unwrap();
    assert!(direct.is_direct());
    advised(&direct, named, AccessHint::WillNeed);
    assert_eq!(cached(0..FILE), 0, "a direct source takes no advice");
    drop(direct);
    std::fs::remove_dir_all(dir).unwrap();
}
