// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Everything that differs between operating systems, and every `unsafe` block of the
//! crate.
//!
//! Why safe code is not enough: std has no memory maps, no way to preallocate a file,
//! no `posix_fadvise`, no `F_NOCACHE`, no way to ask what the page cache holds, and no
//! way to read what memory macOS has free or Windows can commit. Each `unsafe` block
//! below is one call into the C library, the Mach interface or the Windows API (or
//! memmap2's `MmapOptions::map`, which is one `mmap`). A map of a range of a file is
//! sound under the invariant that no writer modifies the mapped bytes or truncates the
//! file into them (`design/DECISIONS.md`, "Memory-mapped files are read through a safe
//! constructor" and "Range maps of a graph file"); in the process, the sinks refuse
//! every write that would reach a mapped range (`src/claim.rs`).
//! The Unix calls pass no pointer, but for three: their arguments are a file descriptor
//! this module borrows from a live `File`, and integers. `cachestat` also passes
//! pointers to two local structures of the layout it is told, `mincore` the address
//! of a live raw map, whose bytes nothing reads, and a local array of a byte per page,
//! and `clock_gettime` a local `timespec`. The Windows calls of [`windows_memory`] and
//! the macOS calls of [`mach_memory`] and the process's peaks of [`windows_peak_commit`]
//! and [`mach_peak_resident`] pass a pointer to a local structure of the size they are
//! told, and `GetThreadTimes` pointers to four local `FILETIME`s. `malloc_trim` takes an
//! integer ([`trim_heap`]).
//!
//! Miri test: none possible. Miri cannot run foreign calls or map files, nor model the
//! real hazard of a map, a writer outside the process (accepted in the review of PR
//! #151). The crate's tests reach every block natively instead: `tests/all/conformance.rs`
//! (and that `fallocate` allocated the blocks on Linux); `tests/all/written.rs`
//! (`sync_file_range`); `sys::tests::cached_bytes_follow_the_page_cache` (`cachestat`
//! and `mincore` against a read and `POSIX_FADV_DONTNEED`);
//! `sinks_refuse_a_mapped_file_and_maps_refuse_a_file_being_written` and
//! `a_file_sink_writes_beside_a_range_map_and_never_into_it` (the guard);
//! `tests/all/container.rs` (the lock across processes,
//! `a_second_writer_is_refused_while_the_first_lives_and_not_after_kill_9`, and a range
//! map against another process's commits); and, on the macOS and Windows runners of
//! `ci.yml`'s platforms job, `tests/all/memory_query.rs` (the process's peak against an array
//! it wrote, the figures against `sysctl` and `vm_stat`, and against
//! `GlobalMemoryStatusEx`), `tests/all/commit_limit.rs` and `tests/all/job_memory_limit.rs`.
//! `malloc_trim` is reached by `everygraph-cli`'s runs, through the monitor.
//!
//! Platforms: Linux and Android bypass the page cache with `O_DIRECT`, macOS and iOS
//! with `F_NOCACHE` (no `O_DIRECT` there), Windows with `FILE_FLAG_NO_BUFFERING`.
//! Elsewhere, and wherever the file system refuses, files are read through the cache
//! and the caller is told so.

#![allow(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use everygraph_core::AccessHint;
use memmap2::Mmap;

/// Fills `buf` from `offset`, looping over short reads.
pub(crate) fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
    }
    #[cfg(windows)]
    {
        let (mut buf, mut offset) = (buf, offset);
        while !buf.is_empty() {
            match std::os::windows::fs::FileExt::seek_read(file, buf, offset) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => {
                    buf = &mut buf[n..];
                    offset += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, buf, offset);
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Reads into `buf` from an aligned `offset` of a file opened for direct I/O, until
/// `buf` is full or the file ends; returns the number of bytes read.
///
/// A direct read comes back short of a whole block only at the end of the file, and the
/// next read would start at an unaligned offset, which Windows refuses (error 87) where
/// Linux returns 0. So a short read that is not a whole number of blocks ends the loop.
pub(crate) fn read_up_to(file: &File, buf: &mut [u8], offset: u64) -> io::Result<usize> {
    read_up_to_with(buf, offset, |piece, at| {
        #[cfg(unix)]
        let result = std::os::unix::fs::FileExt::read_at(file, piece, at);
        #[cfg(windows)]
        let result = std::os::windows::fs::FileExt::seek_read(file, piece, at);
        #[cfg(not(any(unix, windows)))]
        let result: io::Result<usize> = {
            let _ = (file, piece, at);
            Err(io::ErrorKind::Unsupported.into())
        };
        result
    })
}

/// The loop of [`read_up_to`], over any positional read (a test passes a fake one).
fn read_up_to_with(
    buf: &mut [u8],
    offset: u64,
    mut read: impl FnMut(&mut [u8], u64) -> io::Result<usize>,
) -> io::Result<usize> {
    let mut done = 0;
    while done < buf.len() {
        match read(&mut buf[done..], offset + done as u64) {
            Ok(0) => break,
            Ok(n) => {
                done += n;
                if n % everygraph_core::SEGMENT_ALIGN != 0 {
                    break;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(done)
}

/// Writes all of `buf` at `offset`.
pub(crate) fn write_all_at(file: &File, buf: &[u8], offset: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::FileExt::write_all_at(file, buf, offset)
    }
    #[cfg(windows)]
    {
        let (mut buf, mut offset) = (buf, offset);
        while !buf.is_empty() {
            match std::os::windows::fs::FileExt::seek_write(file, buf, offset) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => {
                    buf = &buf[n..];
                    offset += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, buf, offset);
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Opens `path` with `options`, bypassing the page cache where the platform and the
/// file system allow it. The flag says whether they did.
pub(crate) fn open_uncached(options: &OpenOptions, path: &Path) -> io::Result<(File, bool)> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut direct = options.clone();
        direct.custom_flags(libc::O_DIRECT);
        match direct.open(path) {
            Ok(file) => Ok((file, true)),
            // The file system does not support O_DIRECT.
            Err(e) if e.raw_os_error() == Some(libc::EINVAL) => Ok((options.open(path)?, false)),
            Err(e) => Err(e),
        }
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        use std::os::fd::AsRawFd;
        let file = options.open(path)?;
        // SAFETY: `fcntl(F_NOCACHE)` takes the descriptor of `file`, which is open for
        // the whole call, and an integer; it touches no memory of ours.
        let status = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_NOCACHE, 1) };
        Ok((file, status != -1))
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_NO_BUFFERING (winbase.h). Offsets, lengths and buffer addresses must
        // then be multiples of the sector size; 4 KiB is.
        const FILE_FLAG_NO_BUFFERING: u32 = 0x2000_0000;
        let mut direct = options.clone();
        direct.custom_flags(FILE_FLAG_NO_BUFFERING);
        match direct.open(path) {
            Ok(file) => Ok((file, true)),
            Err(e) if e.kind() == io::ErrorKind::InvalidInput => Ok((options.open(path)?, false)),
            Err(e) => Err(e),
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        windows
    )))]
    {
        Ok((options.open(path)?, false))
    }
}

/// Opens the file of `file` again, for direct reads that bypass the page cache: Linux
/// only, and not on a file system held in memory, where every byte is cached and a
/// direct read is a copy from the cache (tmpfs takes `O_DIRECT` since Linux 6.6). The
/// open goes through `/proc/self/fd`, so it is the same file even if its path now names
/// another. One aligned block is read at once: a file system may take the open and refuse
/// the reads (a device whose blocks are larger than 4 KiB), and a run must learn that
/// before it starts, not in its first pass.
pub(crate) fn reopen_direct(file: &File) -> Result<File, everygraph_core::NoDirect> {
    #[cfg(target_os = "linux")]
    {
        use everygraph_core::{AlignedBuf, NoDirect, SEGMENT_ALIGN};
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::OpenOptionsExt;
        if crate::memory_probe::memory_backed_file(file) {
            return Err(NoDirect::MemoryBacked);
        }
        let direct = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECT)
            .open(format!("/proc/self/fd/{}", file.as_raw_fd()))
            .map_err(|e| match e.raw_os_error() {
                Some(libc::EINVAL) => NoDirect::Refused,
                _ => NoDirect::Unopened,
            })?;
        let mut block = AlignedBuf::try_zeroed(SEGMENT_ALIGN).map_err(|_| NoDirect::Refused)?;
        read_up_to(&direct, block.as_mut_slice(), 0).map_err(|_| NoDirect::Refused)?;
        Ok(direct)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = file;
        Err(everygraph_core::NoDirect::Platform)
    }
}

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
fn may_see_cache(file: &File) -> bool {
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
const SYS_CACHESTAT: libc::c_long = 451;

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

/// Makes `file` `len` bytes long with its blocks allocated, so that writers filling it
/// in parallel do not contend on block allocation. Where the file system cannot
/// allocate ahead (or `off_t` is too narrow), the file is extended sparsely instead.
pub(crate) fn preallocate(file: &File, len: u64) -> io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::fd::AsRawFd;
        if let Ok(off_len) = libc::off_t::try_from(len) {
            if off_len > 0 {
                // SAFETY: `fallocate` takes the descriptor of `file`, open for the whole
                // call, and integers; it touches no memory of ours.
                let status = unsafe { libc::fallocate(file.as_raw_fd(), 0, 0, off_len) };
                if status == 0 {
                    return Ok(());
                }
                let error = io::Error::last_os_error();
                if !matches!(error.raw_os_error(), Some(libc::EOPNOTSUPP | libc::ENOSYS)) {
                    return Err(error);
                }
            }
        }
    }
    file.set_len(len)
}

/// Starts writing the dirty pages of `file` to the drive, and with `wait` also waits
/// until every page dirty before the call is written (`sync_file_range` on Linux: data
/// only, so the pages become clean without a journal commit; not durable). Elsewhere it
/// does nothing.
pub(crate) fn write_back(file: &File, wait: bool) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let flags = if wait {
            libc::SYNC_FILE_RANGE_WAIT_BEFORE
                | libc::SYNC_FILE_RANGE_WRITE
                | libc::SYNC_FILE_RANGE_WAIT_AFTER
        } else {
            libc::SYNC_FILE_RANGE_WRITE
        };
        // SAFETY: `sync_file_range` takes the descriptor of `file`, open for the whole
        // call, and integers; it touches no memory of ours.
        if unsafe { libc::sync_file_range(file.as_raw_fd(), 0, 0, flags) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (file, wait);
    }
    Ok(())
}

/// The most files the process may hold open: the soft `RLIMIT_NOFILE` on Linux,
/// unbounded elsewhere.
pub(crate) fn open_file_limit() -> usize {
    #[cfg(target_os = "linux")]
    {
        rustix::process::getrlimit(rustix::process::Resource::Nofile)
            .current
            .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX))
    }
    #[cfg(not(target_os = "linux"))]
    {
        usize::MAX
    }
}

/// Passes an access hint for `range` of `file` on to the kernel's page cache. Advice
/// only: failures are ignored.
pub(crate) fn fadvise(file: &File, range: Range<u64>, hint: AccessHint) {
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "freebsd"))]
    {
        use std::os::fd::AsRawFd;
        let advice = match hint {
            AccessHint::Sequential => libc::POSIX_FADV_SEQUENTIAL,
            AccessHint::Random => libc::POSIX_FADV_RANDOM,
            AccessHint::WillNeed => libc::POSIX_FADV_WILLNEED,
            _ => libc::POSIX_FADV_NORMAL,
        };
        let (Ok(offset), Ok(len)) = (
            libc::off_t::try_from(range.start),
            libc::off_t::try_from(range.end - range.start),
        ) else {
            return;
        };
        // SAFETY: `posix_fadvise` takes the descriptor of `file`, open for the whole
        // call, and integers; it touches no memory of ours.
        let _ = unsafe { libc::posix_fadvise(file.as_raw_fd(), offset, len, advice) };
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
    {
        let _ = (file, range, hint);
    }
}

/// Maps `len` bytes of `file` from `offset`, read-only. memmap2 maps from the page
/// boundary at or below `offset` and hands out exactly the bytes asked for.
///
/// Sound only under the invariant of `design/DECISIONS.md`, "Memory-mapped files are read
/// through a safe constructor", which `MmapSource` documents: no writer, in this process
/// or any other, modifies the mapped bytes or truncates the file into them while they
/// are mapped.
pub(crate) fn map(file: &File, offset: u64, len: usize) -> io::Result<Mmap> {
    let mut options = memmap2::MmapOptions::new();
    options.offset(offset).len(len);
    // SAFETY: `map` is sound while nothing modifies the mapped bytes or truncates the
    // file into them for the life of the map: the bytes are handed out as `&[u8]`, and a
    // write by anyone (this process included) would change them under that borrow, a
    // truncation would make reading them raise SIGBUS. That is not enforced against
    // other processes or against `std::fs` writes in this one; it is the invariant
    // accepted by the decision above. Inside the process the sinks of this crate refuse
    // to write a mapped range (`claim`). The caller (`MmapSource`) holds that claim
    // before calling this, and read the file's length and checked the range under the
    // claim's lock, so that `offset + len` is inside the file and no sink of this
    // process can shorten the file into the range from then on.
    unsafe { options.map(file) }
}

/// Takes the exclusive, advisory lock of `file` without waiting (`File::try_lock`, which
/// is `flock(LOCK_EX | LOCK_NB)` on Unix). The lock belongs to the open file and ends
/// at [`unlock`], when the last copy of the open file is closed, or when the process
/// dies. `Ok(false)` when another open file holds
/// it. Not on Windows: there `File::try_lock` is `LockFileEx`, a mandatory lock under
/// which other processes cannot even read the file, so Windows locks through the share
/// mode instead ([`lock_options`]).
pub(crate) fn try_lock(file: &File) -> io::Result<bool> {
    #[cfg(unix)]
    {
        match file.try_lock() {
            Ok(()) => Ok(true),
            Err(std::fs::TryLockError::WouldBlock) => Ok(false),
            // A Unix that std has no lock for (Solaris, Haiku): none of the release's
            // platforms (D14). Only the in-process guard then keeps writers apart.
            Err(std::fs::TryLockError::Error(e)) if e.kind() == io::ErrorKind::Unsupported => {
                Ok(true)
            }
            Err(std::fs::TryLockError::Error(e)) => Err(e),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        Ok(true)
    }
}

/// Releases the lock that [`try_lock`] took. On an error the lock ends when the last
/// copy of the open file is closed.
pub(crate) fn unlock(file: &File) {
    #[cfg(unix)]
    {
        let _ = file.unlock();
    }
    #[cfg(not(unix))]
    {
        let _ = file;
    }
}

/// On Windows, opens for writing so that no other handle may write the file while this
/// one is open: the share mode leaves out `FILE_SHARE_WRITE`. A second writer's open
/// then fails with a sharing violation ([`is_sharing_violation`]).
pub(crate) fn lock_options(options: &mut OpenOptions) {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_DELETE (winnt.h).
        options.share_mode(0x1 | 0x4);
    }
    #[cfg(not(windows))]
    {
        let _ = options;
    }
}

/// Whether `error` is Windows' `ERROR_SHARING_VIOLATION` (32), what an open refused by
/// [`lock_options`] returns.
pub(crate) fn is_sharing_violation(error: &io::Error) -> bool {
    cfg!(windows) && error.raw_os_error() == Some(32)
}

/// Whether `file` is still the file at `path`, by device and inode; always true where
/// there is no inode (Windows).
pub(crate) fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let (held, named) = (file.metadata()?, std::fs::metadata(path)?);
        Ok((held.dev(), held.ino()) == (named.dev(), named.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = (file, path);
        Ok(true)
    }
}

/// Whether `error` is Windows' `ERROR_USER_MAPPED_FILE` (1224): a file that a process
/// maps cannot be shortened.
pub(crate) fn is_user_mapped(error: &io::Error) -> bool {
    cfg!(windows) && error.raw_os_error() == Some(1224)
}

/// The process that holds the `flock` of `file`, where the system tells: Linux lists
/// every lock in `/proc/locks` with its process and its device and inode. `None`
/// elsewhere, or when it is not found: `/proc/locks` writes the device of the file
/// system's superblock, which on btrfs and overlayfs is not the file's `st_dev`.
pub(crate) fn lock_holder(file: &File) -> Option<u32> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata().ok()?;
        // `/proc/locks` writes the device as major:minor in hexadecimal, then the inode.
        let id = format!(
            "{:02x}:{:02x}:{}",
            libc::major(meta.dev()),
            libc::minor(meta.dev()),
            meta.ino()
        );
        let locks = std::fs::read_to_string("/proc/locks").ok()?;
        locks.lines().find_map(|line| {
            // `N: FLOCK ADVISORY WRITE PID DEVICE:INODE START END`; a waiter has `->`
            // after `N:`.
            let fields: Vec<&str> = line.split_whitespace().collect();
            match fields[..] {
                [_, "FLOCK", _, _, pid, at, ..] if at == id => pid.parse().ok(),
                _ => None,
            }
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = file;
        None
    }
}

/// Creates a new, empty file in `dir`, open for reading and writing, that the operating
/// system deletes when it is closed: unlinked at once on Unix, `FILE_FLAG_DELETE_ON_CLOSE`
/// on Windows. Nothing is left behind, even if the process is killed.
pub(crate) fn create_temp(dir: &Path) -> io::Result<File> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_DELETE_ON_CLOSE | FILE_ATTRIBUTE_TEMPORARY (winbase.h, winnt.h).
        options.custom_flags(0x0400_0000).attributes(0x100);
    }
    loop {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path: PathBuf = dir.join(format!(".everygraph-spill-{}-{n}", std::process::id()));
        match options.open(&path) {
            Ok(file) => {
                #[cfg(not(windows))]
                std::fs::remove_file(&path)?;
                return Ok(file);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

/// The processor time the calling thread has used, user and system, in nanoseconds;
/// `None` where the platform does not say. Windows counts it in ticks of the scheduler
/// (about 15.6 ms), so a thread that ran less than a tick may read 0.
pub(crate) fn thread_cpu_ns() -> Option<u64> {
    #[cfg(unix)]
    {
        let mut t = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: a clock id and a live `timespec` to write.
        if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &raw mut t) } != 0 {
            return None;
        }
        let secs = u64::try_from(t.tv_sec).ok()?;
        let nanos = u64::try_from(t.tv_nsec).ok()?;
        secs.checked_mul(1_000_000_000)?.checked_add(nanos)
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};

        let mut times = [FILETIME::default(); 4];
        let [created, exited, kernel, user] = &mut times;
        // SAFETY: no argument; the pseudo handle of the calling thread needs no closing.
        let thread = unsafe { GetCurrentThread() };
        // SAFETY: a live thread handle, and four live FILETIMEs to write.
        let got = unsafe { GetThreadTimes(thread, created, exited, kernel, user) };
        if got == 0 {
            return None;
        }
        // In units of 100 ns.
        let ticks = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        (ticks(kernel) + ticks(user)).checked_mul(100)
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// What Windows states: the physical memory in all and available, the commit charge
/// the system has left, and the memory limits of the innermost job object the process
/// runs in, with what they leave ([`job_limit`]). Windows commits memory when it is
/// allocated, so an allocation beyond the commit charge or a job's limit fails at once:
/// the budget must stay below both. No public call reads the job that holds the
/// innermost one, so a limit set only on an outer job is not seen.
#[cfg(windows)]
pub(crate) fn windows_memory() -> io::Result<everygraph_core::SystemMemory> {
    use windows_sys::Win32::System::JobObjects::{
        IsProcessInJob, JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        QueryInformationJobObject,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    fn size<T>() -> u32 {
        u32::try_from(size_of::<T>()).expect("a small structure")
    }
    let mut status = MEMORYSTATUSEX {
        dwLength: size::<MEMORYSTATUSEX>(),
        ..MEMORYSTATUSEX::default()
    };
    // SAFETY: `status` is a live MEMORYSTATUSEX whose `dwLength` is its size.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: no argument; the pseudo handle of the calling process needs no closing.
    let process = unsafe { GetCurrentProcess() };
    let mut in_job = 0;
    // SAFETY: a live process handle, a null job (any job), and a live `BOOL` to write.
    if unsafe { IsProcessInJob(process, std::ptr::null_mut(), &mut in_job) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut job = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    if in_job != 0 {
        // SAFETY: a null job handle asks for the job of the calling process; `job` is a
        // live structure of the size passed, and no return length is asked for.
        let read = unsafe {
            QueryInformationJobObject(
                std::ptr::null_mut(),
                JobObjectExtendedLimitInformation,
                (&raw mut job).cast(),
                size::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
                std::ptr::null_mut(),
            )
        };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    let flags = job.BasicLimitInformation.LimitFlags;
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size::<PROCESS_MEMORY_COUNTERS>(),
        ..PROCESS_MEMORY_COUNTERS::default()
    };
    // SAFETY: `counters` is a live structure whose `cb` is its size, as passed.
    if unsafe { K32GetProcessMemoryInfo(process, &mut counters, counters.cb) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let (limit, limit_available) = job_limit(
        (flags & JOB_OBJECT_LIMIT_PROCESS_MEMORY != 0).then_some(job.ProcessMemoryLimit as u64),
        (flags & JOB_OBJECT_LIMIT_JOB_MEMORY != 0).then_some(job.JobMemoryLimit as u64),
        counters.PagefileUsage as u64,
        job.PeakJobMemoryUsed as u64,
    );
    Ok(everygraph_core::SystemMemory::new(
        status.ullTotalPhys,
        status.ullAvailPhys,
        limit,
        limit_available,
    )
    .with_commit(status.ullAvailPageFile))
}

/// The tightest memory limit of a Windows job object and the least it leaves, from the
/// limit on each process of the job, the limit on the whole job, what this process has
/// committed and the most the job's processes have committed at once. A limit on each
/// process leaves that limit less this process's commit. A limit on the whole job leaves
/// it less the job's peak commit (`PeakJobMemoryUsed`): the job's current commit is not
/// in the documented API, and its peak is never below it. So what is left is never read
/// high, but a peak of a process that has ended lowers it until the job ends.
#[cfg(any(windows, test))]
fn job_limit(
    process: Option<u64>,
    job: Option<u64>,
    committed: u64,
    job_peak: u64,
) -> (Option<u64>, Option<u64>) {
    let limit = [process, job].into_iter().flatten().min();
    let left = [
        process.map(|l| l.saturating_sub(committed)),
        job.map(|l| l.saturating_sub(job_peak)),
    ]
    .into_iter()
    .flatten()
    .min();
    (limit, left)
}

/// The most commit charge this process has held (`PeakPagefileUsage` of
/// `GetProcessMemoryInfo`): the private memory Windows promised it, which a job's limit
/// on each process bounds.
#[cfg(windows)]
pub(crate) fn windows_peak_commit() -> io::Result<u64> {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS>()).expect("a small structure"),
        ..PROCESS_MEMORY_COUNTERS::default()
    };
    // SAFETY: no argument; the pseudo handle of the calling process needs no closing.
    let process = unsafe { GetCurrentProcess() };
    // SAFETY: a live process handle; `counters` is a live structure whose `cb` is its
    // size, as passed.
    if unsafe { K32GetProcessMemoryInfo(process, &mut counters, counters.cb) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(counters.PeakPagefileUsage as u64)
}

/// The virtual-memory counts of a Mach host, in pages (`vm_statistics64` of
/// `mach/vm_statistics.h`, through its first revision: every macOS since 10.9 fills it,
/// and a later system fills no more than the count it is given).
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Default)]
struct VmStatistics64 {
    free_count: u32,
    active_count: u32,
    inactive_count: u32,
    wire_count: u32,
    zero_fill_count: u64,
    reactivations: u64,
    pageins: u64,
    pageouts: u64,
    faults: u64,
    cow_faults: u64,
    lookups: u64,
    hits: u64,
    purges: u64,
    purgeable_count: u32,
    speculative_count: u32,
    decompressions: u64,
    compressions: u64,
    swapins: u64,
    swapouts: u64,
    compressor_page_count: u32,
    throttled_count: u32,
    external_page_count: u32,
    internal_page_count: u32,
    total_uncompressed_pages_in_compressor: u64,
}

// `HOST_VM_INFO64_REV1_COUNT`: 38 integers of 4 bytes.
#[cfg(target_os = "macos")]
const _: () = assert!(size_of::<VmStatistics64>() == 38 * 4);

// The Mach calls of `mach_memory`, declared here: the `libc` crate marks its own
// declarations of them as deprecated.
#[cfg(target_os = "macos")]
unsafe extern "C" {
    static mach_task_self_: u32;
    fn mach_host_self() -> u32;
    fn mach_port_deallocate(task: u32, name: u32) -> i32;
    fn host_page_size(host: u32, size: *mut usize) -> i32;
    fn host_statistics64(host: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
}

/// What macOS states: the physical memory (`sysctl hw.memsize`) and what is available
/// now, from the counts of `host_statistics64`: the free pages, and the pages the
/// system can drop at once, those of files (`external_page_count`, the page cache) and
/// the purgeable ones. That is the physical memory less what Activity Monitor shows as
/// used (application memory, wired and compressed), and it counts the page cache the
/// system can reclaim once, as Linux's `MemAvailable` does. The speculative pages are
/// file pages that `free_count` holds too, so they come off. macOS has no memory limit
/// of a process to read.
#[cfg(target_os = "macos")]
pub(crate) fn mach_memory() -> io::Result<everygraph_core::SystemMemory> {
    /// `HOST_VM_INFO64` of `mach/host_info.h`.
    const HOST_VM_INFO64: i32 = 4;
    let failed = |call: &str, code: i32| io::Error::other(format!("{call}: Mach error {code}"));

    let mut total: u64 = 0;
    let mut len = size_of::<u64>();
    // SAFETY: the name is a C string; `total` is live and `len` is its size in bytes;
    // no new value is set.
    let read = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut total).cast(),
            &raw mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 {
        return Err(io::Error::last_os_error());
    }
    if len != size_of::<u64>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("hw.memsize: {len} bytes, not 8"),
        ));
    }

    let mut stats = VmStatistics64::default();
    let mut count =
        u32::try_from(size_of::<VmStatistics64>() / size_of::<i32>()).expect("a small structure");
    let asked = count;
    let mut page: usize = 0;
    // SAFETY: no argument; the port it returns is given back below.
    let host = unsafe { mach_host_self() };
    // SAFETY: `host` is the live host port; `stats` is a live structure of `count`
    // integers, which the call fills at most.
    let read = unsafe {
        host_statistics64(
            host,
            HOST_VM_INFO64,
            (&raw mut stats).cast(),
            &raw mut count,
        )
    };
    // SAFETY: `host` is the live host port and `page` a live integer to write.
    let sized = unsafe { host_page_size(host, &raw mut page) };
    // SAFETY: the task port of this process is a static of the C library, set before
    // `main`; `host` is the port taken above, given back once.
    unsafe { mach_port_deallocate(mach_task_self_, host) };
    if read != 0 {
        return Err(failed("host_statistics64", read));
    }
    if sized != 0 {
        return Err(failed("host_page_size", sized));
    }
    if count < asked {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("host_statistics64: {count} of {asked} counts"),
        ));
    }
    let pages = u64::from(stats.free_count.saturating_sub(stats.speculative_count))
        + u64::from(stats.external_page_count)
        + u64::from(stats.purgeable_count);
    let available = pages.saturating_mul(page as u64).min(total);
    Ok(everygraph_core::SystemMemory::new(
        total, available, None, None,
    ))
}

/// The first revision of a task's virtual-memory counts (`task_vm_info` of
/// `mach/task_info.h`, up to `phys_footprint`: `TASK_VM_INFO_REV0_COUNT`), in bytes.
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Default)]
struct TaskVmInfo {
    virtual_size: u64,
    region_count: i32,
    page_size: i32,
    resident_size: u64,
    resident_size_peak: u64,
    device: u64,
    device_peak: u64,
    internal: u64,
    internal_peak: u64,
    external: u64,
    external_peak: u64,
    reusable: u64,
    reusable_peak: u64,
    purgeable_volatile_pmap: u64,
    purgeable_volatile_resident: u64,
    purgeable_volatile_virtual: u64,
    compressed: u64,
    compressed_peak: u64,
    compressed_lifetime: u64,
}

// `TASK_VM_INFO_REV0_COUNT`: 36 integers of 4 bytes.
#[cfg(target_os = "macos")]
const _: () = assert!(size_of::<TaskVmInfo>() == 36 * 4);

/// The most resident memory this process has held (`resident_size_peak` of
/// `task_info(TASK_VM_INFO)`), pages of mapped files included.
#[cfg(target_os = "macos")]
pub(crate) fn mach_peak_resident() -> io::Result<u64> {
    /// `TASK_VM_INFO` of `mach/task_info.h`.
    const TASK_VM_INFO: u32 = 22;
    unsafe extern "C" {
        fn task_info(task: u32, flavor: u32, info: *mut i32, count: *mut u32) -> i32;
    }
    let mut info = TaskVmInfo::default();
    let asked =
        u32::try_from(size_of::<TaskVmInfo>() / size_of::<i32>()).expect("a small structure");
    let mut count = asked;
    // SAFETY: the task port of this process is a static of the C library, set before
    // `main`; `info` is a live structure of `count` integers, which the call fills at
    // most.
    let read = unsafe {
        task_info(
            mach_task_self_,
            TASK_VM_INFO,
            (&raw mut info).cast(),
            &raw mut count,
        )
    };
    if read != 0 {
        return Err(io::Error::other(format!("task_info: Mach error {read}")));
    }
    if count < asked {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("task_info: {count} of {asked} counts"),
        ));
    }
    Ok(info.resident_size_peak)
}

/// Has glibc give back to the system the free memory of its heaps (`malloc_trim(0)`);
/// elsewhere, and under Miri, nothing.
pub(crate) fn trim_heap() {
    #[cfg(all(target_os = "linux", target_env = "gnu", not(miri)))]
    // SAFETY: no pointer; glibc's own locks guard its arenas.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// After a buffered read of a file, both queries count all of it, and fewer bytes
    /// after `POSIX_FADV_DONTNEED`. The file is beside the test binary, on a disk: a
    /// file system held in memory keeps every page. `cachestat` is checked where the
    /// kernel has it (Linux 6.5).
    #[cfg(target_os = "linux")]
    #[test]
    fn cached_bytes_follow_the_page_cache() {
        use std::io::{Read, Write};
        let exe = std::env::current_exe().unwrap();
        let path = exe.with_file_name(format!("cached-bytes-{}", std::process::id()));
        let len: u64 = (3 << 20) + 4095;
        let bytes: Vec<u8> = (0..len).map(|i| (i % 251).to_le_bytes()[0]).collect();
        File::create(&path).unwrap().write_all(&bytes).unwrap();
        let file = File::open(&path).unwrap();
        file.sync_all().unwrap();
        let in_memory = crate::memory_probe::memory_backed_file(&file);
        let have_cachestat = cachestat(&file, 0..1).is_ok();
        let ranges = [0..len, 4096..len, 100..(2 << 20) + 7, 9..9];
        for range in ranges.clone() {
            let mut whole = Vec::new();
            File::open(&path).unwrap().read_to_end(&mut whole).unwrap();
            let all = range.end - range.start;
            assert_eq!(
                mincore(&file, range.clone()).unwrap(),
                all,
                "mincore {range:?}"
            );
            if have_cachestat {
                assert_eq!(
                    cachestat(&file, range.clone()).unwrap(),
                    all,
                    "cachestat {range:?}"
                );
            }
            assert_eq!(cached_bytes(&file, range.clone()), Some(all));
        }
        if !in_memory {
            fadvise_dontneed(&file);
            for range in ranges.into_iter().filter(|r| !r.is_empty()) {
                let all = range.end - range.start;
                assert!(
                    mincore(&file, range.clone()).unwrap() < all,
                    "mincore {range:?}"
                );
                if have_cachestat {
                    assert!(
                        cachestat(&file, range.clone()).unwrap() < all,
                        "cachestat {range:?}"
                    );
                }
            }
        }
        // Before Linux 6.5 only mincore is checked.
        drop(file);
        std::fs::remove_file(path).unwrap();
    }

    /// Linux keeps the page cache of a file this process neither owns nor may write to
    /// itself: the query says it does not know, never that every page is cached.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_cache_of_a_file_of_another_user_is_unknown() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let file = File::open("/bin/sh").unwrap();
        let len = file.metadata().unwrap().len();
        assert!(!may_see_cache(&file));
        assert_eq!(cached_bytes(&file, 0..len), None);
    }

    #[cfg(target_os = "linux")]
    fn fadvise_dontneed(file: &File) {
        use std::os::fd::AsRawFd;
        // SAFETY: `posix_fadvise` takes the descriptor of `file`, open for the whole
        // call, and integers.
        let status =
            unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
        assert_eq!(status, 0);
    }

    /// A Windows job's limits leave the limit on each process less this process's commit,
    /// and the limit on the whole job less what all its processes committed at most: here
    /// another process of the job holds 2 GiB.
    #[test]
    fn a_job_wide_limit_leaves_what_the_whole_job_has_not_committed() {
        const GIB: u64 = 1 << 30;
        let own = GIB / 4;
        let job_peak = own + 2 * GIB;
        assert_eq!(job_limit(None, None, own, job_peak), (None, None));
        assert_eq!(
            job_limit(Some(4 * GIB), None, own, job_peak),
            (Some(4 * GIB), Some(4 * GIB - own))
        );
        assert_eq!(
            job_limit(None, Some(4 * GIB), own, job_peak),
            (Some(4 * GIB), Some(4 * GIB - job_peak))
        );
        // Both set: the tighter limit, and the least either leaves.
        assert_eq!(
            job_limit(Some(3 * GIB), Some(4 * GIB), own, job_peak),
            (Some(3 * GIB), Some(4 * GIB - job_peak))
        );
        assert_eq!(
            job_limit(Some(GIB), Some(4 * GIB), own, job_peak),
            (Some(GIB), Some(GIB - own))
        );
        // A peak above the limit leaves nothing, never an overflow.
        assert_eq!(
            job_limit(None, Some(GIB), own, job_peak),
            (Some(GIB), Some(0))
        );
    }

    /// A direct-I/O file the way Windows serves one: a read at an unaligned offset is an
    /// error (os error 87 there), and a read reaching the end comes back short.
    fn windows_like(len: u64) -> impl FnMut(&mut [u8], u64) -> io::Result<usize> {
        move |piece, at| {
            if at % everygraph_core::SEGMENT_ALIGN as u64 != 0 {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let n = usize::try_from(len.saturating_sub(at))
                .unwrap()
                .min(piece.len());
            piece[..n].fill(1);
            Ok(n)
        }
    }

    /// Pins the Windows fix on every platform: after a short read at the end of the
    /// file, no further (unaligned) read is issued.
    #[test]
    fn a_short_read_at_the_end_ends_the_loop() {
        let mut buf = vec![0_u8; 3 * 4096];
        for (len, expected) in [(1, 1), (4095, 4095), (4096 + 10, 4096 + 10), (8192, 8192)] {
            let got = read_up_to_with(&mut buf, 0, windows_like(len)).unwrap();
            assert_eq!(got, expected, "file of {len} bytes");
        }
        // Whole blocks keep going, from aligned offsets, until the buffer is full.
        let mut calls = Vec::new();
        let mut inner = windows_like(1 << 20);
        let got = read_up_to_with(&mut buf, 4096, |piece, at| {
            calls.push(at);
            let n = piece.len().min(4096);
            inner(&mut piece[..n], at)
        })
        .unwrap();
        assert_eq!(got, buf.len());
        assert_eq!(calls, [4096, 8192, 12288]);
    }
}
