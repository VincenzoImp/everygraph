// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a file range offers the engine's streams: direct reads on Linux, except on a
//! file system held in memory, which it reads buffered and says why; and the bytes the
//! page cache holds. The streams' bytes are checked in `tests/conformance.rs`.

#![forbid(unsafe_code)]

#[path = "support/scratch.rs"]
mod scratch_dir;

use std::fs::{self, File};
use std::path::Path;

use everygraph_core::{NoDirect, ReadMode, ReadModes};
use everygraph_io::FileRange;
use scratch_dir::scratch;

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
    } else {
        assert_eq!(got, (Err(NoDirect::Platform), ReadMode::Buffered));
    }
    fs::remove_dir_all(dir).unwrap();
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
    let path = shm.join(format!("everygraph-file-range-{}", std::process::id()));
    let got = direct_at(&path);
    fs::remove_file(&path).unwrap();
    assert_eq!(got, (Err(NoDirect::MemoryBacked), ReadMode::Buffered));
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
    fs::remove_dir_all(dir).unwrap();
}
