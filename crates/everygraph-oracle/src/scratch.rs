// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Dir`], a directory of a test's own, empty when made and removed when dropped.

use std::path::{Path, PathBuf};

/// A directory of a test's own (module documentation).
#[derive(Debug)]
pub struct Dir(PathBuf);

impl Dir {
    /// `root/name-<process id>`, made empty. A test passes its crate's
    /// `env!("CARGO_TARGET_TMPDIR")` as `root`: the build directory's disk, where the
    /// system's temporary directory may be held in memory.
    ///
    /// # Panics
    ///
    /// If the directory cannot be made.
    #[must_use]
    pub fn new(root: impl AsRef<Path>, name: &str) -> Self {
        let path = root.as_ref().join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a scratch directory");
        Self(path)
    }

    /// Where it is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Dir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
