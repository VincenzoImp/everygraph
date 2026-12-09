// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`TestDir`]: the directory of a unit test of this crate.

use std::ops::Deref;
use std::path::{Path, PathBuf};

/// An empty directory `<name>-<process>` beside the test binary, on a disk file system;
/// removed when the value is dropped, also when the test fails. Worktrees share the
/// target directory, so the name holds the process.
pub(crate) struct TestDir(PathBuf);

impl TestDir {
    pub(crate) fn new(name: &str) -> Self {
        let dir = std::env::current_exe()
            .unwrap()
            .with_file_name(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Deref for TestDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
