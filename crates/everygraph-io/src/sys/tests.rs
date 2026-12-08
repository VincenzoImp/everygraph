// SPDX-License-Identifier: Apache-2.0 OR MIT

#[cfg(target_os = "linux")]
use std::fs::File;
use std::io;

#[cfg(target_os = "linux")]
use super::cache::{cached_bytes, cachestat, may_see_cache, mincore};
use super::file::read_up_to_with;
use super::process::job_limit;

/// After a buffered read of a file, both queries count all of it, and fewer bytes
/// after `POSIX_FADV_DONTNEED`. The file is beside the test binary, on a disk: a
/// file system held in memory keeps every page. `cachestat` is checked where the
/// kernel has it (Linux 6.5). The file is longer than one 16 MiB piece of `mincore`,
/// and ranges start or end past it. The process owns the file, so it sees its cache, also once
/// the file is read-only.
#[cfg(target_os = "linux")]
#[test]
fn cached_bytes_follow_the_page_cache() {
    use std::io::{Read, Write};
    use std::os::unix::fs::PermissionsExt;
    let exe = std::env::current_exe().unwrap();
    let path = exe.with_file_name(format!("cached-bytes-{}", std::process::id()));
    let len: u64 = (19 << 20) + 4095;
    let bytes: Vec<u8> = (0..len).map(|i| (i % 251).to_le_bytes()[0]).collect();
    File::create(&path).unwrap().write_all(&bytes).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444)).unwrap();
    let file = File::open(&path).unwrap();
    file.sync_all().unwrap();
    assert!(may_see_cache(&file));
    let in_memory = crate::memory_probe::memory_backed_file(&file);
    let have_cachestat = cachestat(&file, 0..1).is_ok();
    let ranges = [
        0..len,
        4096..len,
        100..(2 << 20) + 7,
        9..9,
        (16 << 20) + 5..len,
        4096..(18 << 20) + 3,
    ];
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
    let status = unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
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
/// file, no further (unaligned) read is issued. An interrupted read is issued again; any
/// other error ends the loop.
#[test]
fn the_read_loop_ends_at_a_short_read_or_an_error_and_retries_an_interruption() {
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

    for (error, expected) in [
        (io::ErrorKind::Interrupted, Ok(8192)),
        (io::ErrorKind::InvalidData, Err(io::ErrorKind::InvalidData)),
    ] {
        let mut inner = windows_like(8192);
        let mut first = true;
        let got = read_up_to_with(&mut buf, 0, |piece, at| {
            if std::mem::take(&mut first) {
                return Err(error.into());
            }
            inner(piece, at)
        });
        assert_eq!(got.map_err(|e| e.kind()), expected, "{error}");
    }
}
