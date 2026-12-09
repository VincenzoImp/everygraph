// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::fs::File;
#[cfg(target_os = "linux")]
use std::io;
use std::ops::Range;

/// Bytes of `range` of `file` that the page cache holds now: `cachestat` (Linux 6.5),
/// else `mincore` over a map of the range. `None` where neither can say: on other
/// platforms, and for a file this process neither owns nor may write, where Linux keeps
/// the page cache to itself (`cachestat` fails with `EPERM`, and `mincore` calls every
/// page resident).
pub(crate) fn cached_bytes(file: &File, range: Range<u64>) -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        match cachestat(file, range.clone()) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.raw_os_error() == Some(libc::EPERM) => None,
            Err(_) => may_see_cache(file)
                .then(|| mincore(file, range).ok())
                .flatten(),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (file, range);
        None
    }
}

/// Whether Linux tells this process which pages of `file` are cached: it does for a file
/// the process owns or may write (`can_do_mincore`, `mm/mincore.c`).
#[cfg(target_os = "linux")]
pub(super) fn may_see_cache(file: &File) -> bool {
    use std::os::fd::AsRawFd;
    let owned =
        rustix::fs::fstat(file).is_ok_and(|s| s.st_uid == rustix::process::geteuid().as_raw());
    let writable = rustix::fs::accessat(
        rustix::fs::CWD,
        format!("/proc/self/fd/{}", file.as_raw_fd()),
        rustix::fs::Access::WRITE_OK,
        rustix::fs::AtFlags::EACCESS,
    )
    .is_ok();
    owned || writable
}

/// The `cachestat` system call: 451 on every Linux architecture (the numbers from 424 on
/// are shared); on MIPS, whose numbers start at 4000, it is no call and fails. The libc
/// crate does not name it for most targets.
#[cfg(target_os = "linux")]
pub(super) const SYS_CACHESTAT: libc::c_long = 451;

/// `struct cachestat_range` of `linux/mman.h`.
#[cfg(target_os = "linux")]
#[repr(C)]
struct CachestatRange {
    off: u64,
    len: u64,
}

/// `struct cachestat` of `linux/mman.h`: counts of pages.
#[cfg(target_os = "linux")]
#[repr(C)]
#[derive(Default)]
struct Cachestat {
    nr_cache: u64,
    nr_dirty: u64,
    nr_writeback: u64,
    nr_evicted: u64,
    nr_recently_evicted: u64,
}

/// Bytes of `range` of `file` in the page cache, by `cachestat`. It fails with `ENOSYS`
/// before Linux 6.5, and with `EPERM` under a seccomp filter that does not know it.
#[cfg(target_os = "linux")]
pub(crate) fn cachestat(file: &File, range: Range<u64>) -> io::Result<u64> {
    use std::os::fd::AsRawFd;
    // A length of 0 asks for everything to the end of the file.
    if range.is_empty() {
        return Ok(0);
    }
    let asked = CachestatRange {
        off: range.start,
        len: range.end - range.start,
    };
    let mut stat = Cachestat::default();
    // SAFETY: `cachestat` takes the descriptor of `file`, open for the whole call, a
    // pointer to a live `cachestat_range` that it reads, a pointer to a live `cachestat`
    // that it writes, both of the layout of `linux/mman.h`, and flags that must be 0.
    let status = unsafe {
        libc::syscall(
            SYS_CACHESTAT,
            file.as_raw_fd(),
            &raw const asked,
            &raw mut stat,
            0_u32,
        )
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    let page = crate::pages::page_size() as u64;
    Ok(stat.nr_cache.saturating_mul(page).min(asked.len))
}

/// Bytes of `range` of `file` in the page cache, by `mincore` over read-only maps of at
/// most 16 MiB of the range, one at a time. Linux answers for the page cache only to a
/// process that owns the file or may write it ([`may_see_cache`]); to others it calls
/// every page resident.
#[cfg(target_os = "linux")]
pub(crate) fn mincore(file: &File, range: Range<u64>) -> io::Result<u64> {
    const PIECE_PAGES: usize = 4096;
    if range.is_empty() {
        return Ok(0);
    }
    let page = crate::pages::page_size() as u64;
    let mut resident = [0_u8; PIECE_PAGES];
    let mut cached = 0;
    let mut at = range.start / page * page;
    while at < range.end {
        let len = (range.end - at).min(PIECE_PAGES as u64 * page);
        let pages = usize::try_from(len.div_ceil(page)).unwrap_or(PIECE_PAGES);
        // A raw map hands out no reference to the bytes, and none is read below.
        let map = memmap2::MmapOptions::new()
            .offset(at)
            .len(usize::try_from(len).map_err(|_| io::ErrorKind::InvalidInput)?)
            .map_raw_read_only(file)?;
        // SAFETY: `map` is a live map of `len` bytes from `at`, a multiple of the page
        // size, so its address is the start of a page; `resident` has a byte for each
        // of its `pages ≤ PIECE_PAGES` pages, which is all that `mincore` writes.
        let status =
            unsafe { libc::mincore(map.as_mut_ptr().cast(), map.len(), resident.as_mut_ptr()) };
        if status != 0 {
            return Err(io::Error::last_os_error());
        }
        for (i, r) in resident[..pages].iter().enumerate() {
            if r & 1 == 1 {
                let start = at + i as u64 * page;
                let end = (start + page).min(range.end);
                cached += end - start.max(range.start);
            }
        }
        at += len;
    }
    Ok(cached)
}
