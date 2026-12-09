// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a file range offers the engine's streams: direct reads on Linux, except on a
//! file system held in memory, which it reads buffered and says why; and the bytes the
//! page cache holds. The streams' bytes are checked in `tests/all/conformance.rs`.

#![forbid(unsafe_code)]

use std::fs::{self, File};
use std::path::Path;

use crate::scratch::scratch;
use everygraph_core::{NoDirect, ReadMode, ReadModes};
use everygraph_io::FileRange;

/// The direct read mode a file at `path` gets, and the mode a stream asked for it
/// reads in.
fn direct_at(path: &Path) -> (Result<(), NoDirect>, ReadMode) {
    fs::write(path, vec![7_u8; 3 * 4096 + 5]).unwrap();
    let part = FileRange::new(&File::open(path).unwrap(), 4096..3 * 4096 + 5).unwrap();
    let (stream, mode) = part.stream(ReadMode::Direct);
    let mut buf = [0_u8; 9];
    stream.read_at(4096 - 4, &mut buf).unwrap();
    assert_eq!(buf, [7; 9]);
    assert_eq!(part.stream(ReadMode::Buffered).1, ReadMode::Buffered);
    (part.direct(), mode)
}

#[test]
fn direct_reads_are_used_on_linux_disks_only() {
    let dir = scratch("direct");
    let got = direct_at(&dir.join("on-disk"));
    if cfg!(target_os = "linux") {
        assert_eq!(got, (Ok(()), ReadMode::Direct));
        // procfs refuses `O_DIRECT` (`EINVAL`), and holds no file in memory.
        let proc = FileRange::new(&File::open("/proc/self/stat").unwrap(), 0..0).unwrap();
        assert_eq!(proc.direct(), Err(NoDirect::Refused));
    } else {
        assert_eq!(got, (Err(NoDirect::Platform), ReadMode::Buffered));
    }
}

/// tmpfs takes `O_DIRECT` since Linux 6.6, but every byte there is in memory: the range
/// is read buffered, and says why.
#[cfg(target_os = "linux")]
#[test]
fn a_file_held_in_memory_is_read_buffered() {
    let shm = Path::new("/dev/shm");
    assert!(
        everygraph_io::memory_backed(shm),
        "/dev/shm is not tmpfs here"
    );
    // procfs keeps no file in memory to read.
    assert!(!everygraph_io::memory_backed(Path::new("/proc")));
    let path = shm.join(format!("everygraph-file-range-{}", std::process::id()));
    let got = direct_at(&path);
    fs::remove_file(&path).unwrap();
    assert_eq!(got, (Err(NoDirect::MemoryBacked), ReadMode::Buffered));
}

/// Set in the child, to a directory on `ramfs`.
#[cfg(target_os = "linux")]
const RAMFS: &str = "EVERYGRAPH_TEST_RAMFS";

/// A file system that refuses `O_DIRECT` (ramfs here; also ZFS before 2.3 and some FUSE
/// file systems): a source opened for direct reads reads through the page cache instead,
/// says so, and reads the file's bytes. ramfs is mounted inside an unprivileged user and
/// mount namespace (`unshare`); where such namespaces are not allowed, the test says so
/// and passes.
#[cfg(target_os = "linux")]
#[test]
fn a_file_system_that_refuses_direct_reads_is_read_through_the_cache() {
    use everygraph_core::ByteSource as _;
    use everygraph_io::FileSource;
    if let Some(dir) = std::env::var_os(RAMFS) {
        let path = Path::new(&dir).join("file");
        fs::write(&path, vec![7_u8; 3 * 4096 + 5]).unwrap();
        let source = FileSource::open_direct(&path).unwrap();
        assert!(!source.is_direct());
        let mut buf = [0_u8; 9];
        source.read_at(4096 - 4, &mut buf).unwrap();
        assert_eq!(buf, [7; 9]);
        return;
    }
    let dir = scratch("ramfs");
    let status = std::process::Command::new("unshare")
        .args(["--user", "--map-root-user", "--mount", "sh", "-c"])
        .arg(r#"mount -t ramfs none "$1" || exit 77; shift; exec "$@""#)
        .arg("sh")
        .arg(&*dir)
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "file_range::a_file_system_that_refuses_direct_reads_is_read_through_the_cache",
            "--nocapture",
        ])
        .env(RAMFS, &*dir)
        .status();
    match status {
        Ok(s) if s.success() => {}
        // No `unshare` here, or it refused (1) or the mount did (77).
        Err(_) => skip(status),
        Ok(s) if matches!(s.code(), Some(1 | 77)) => skip(status),
        Ok(s) => panic!("the test failed on ramfs: {s}"),
    }
}

#[cfg(target_os = "linux")]
#[expect(clippy::print_stderr, reason = "a skipped test says why")]
fn skip(why: std::io::Result<std::process::ExitStatus>) {
    eprintln!("skipped: no user namespace with a ramfs here ({why:?})");
}

#[test]
fn the_cached_bytes_are_known_on_linux_only() {
    let dir = scratch("cached");
    let path = dir.join("file");
    fs::write(&path, vec![1_u8; 10_000]).unwrap();
    let part = FileRange::new(&File::open(&path).unwrap(), 100..9_000).unwrap();
    let cached = part.cached_bytes();
    if cfg!(target_os = "linux") {
        // Just written, so in the page cache.
        assert_eq!(cached, Some(8_900));
    } else {
        assert_eq!(cached, None);
    }
}
