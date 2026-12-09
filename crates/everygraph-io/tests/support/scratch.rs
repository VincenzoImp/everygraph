// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A fresh directory per test, under Cargo's target directory: a disk file system, so
//! that direct I/O is really used on Linux. Shared by the tests of `tests/all/` and
//! `tests/direct_heap.rs` (included with `#[path]`).

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};

/// An empty directory, removed when the value is dropped, also when the test fails.
pub struct Scratch(PathBuf);

/// An empty directory `name` of the calling test binary and process: worktrees share the
/// target directory, and a test may run in two of them at once.
pub fn scratch(name: &str) -> Scratch {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("everygraph-io")
        .join(format!(
            "{}-{name}-{}",
            env!("CARGO_CRATE_NAME"),
            std::process::id()
        ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}

impl Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
