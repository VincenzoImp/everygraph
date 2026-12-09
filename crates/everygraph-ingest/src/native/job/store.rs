// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The file operations of a job's directory ([`Store`]) and those of the disk ([`Disk`]).

use std::fs::File;
use std::io::{self, Write as _};
use std::path::Path;

use everygraph_core::{ByteSink, ByteSource};
use everygraph_io::{FileSink, FileSource, MmapSource};

use crate::native::ReadBack;

/// The file operations of a job's directory: [`Disk`], or in a test a store that fails
/// or that models what a crash keeps.
pub trait Store: Sync {
    /// A file being written.
    type File: ByteSink + Send + Sync;
    /// A file read back.
    type Source: ByteSource + Send + Sync;
    /// What holds a directory for one run.
    type Lock: Send + Sync;

    /// Makes the directory `path`; fails with [`io::ErrorKind::AlreadyExists`] if it is
    /// there.
    ///
    /// # Errors
    ///
    /// The directory cannot be made.
    fn create_dir(&self, path: &Path) -> io::Result<()>;

    /// Whether `path` is a directory of the user running this process, and not a link:
    /// the only kind of directory a job takes over, empties or removes.
    fn owned(&self, path: &Path) -> bool;

    /// Holds the lock file `path`, made if needed, until the lock is dropped, and writes
    /// `mark` in it: `None` when a live process holds it.
    ///
    /// # Errors
    ///
    /// The file cannot be made, locked or written.
    fn lock(&self, path: &Path, mark: &str) -> io::Result<Option<Self::Lock>>;

    /// Makes `path` empty, or a new file.
    ///
    /// # Errors
    ///
    /// The file cannot be made.
    fn create(&self, path: &Path) -> io::Result<Self::File>;

    /// Opens `path` to read it front to back.
    ///
    /// # Errors
    ///
    /// The file cannot be opened.
    fn open(&self, path: &Path) -> io::Result<Self::Source>;

    /// Opens `path` to look its records up in any order: a kept section of the
    /// identifier dictionary.
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open).
    fn open_lookups(&self, path: &Path) -> io::Result<Self::Source> {
        self.open(path)
    }

    /// Renames `from` over `to` and syncs the directory of `to`
    /// ([`everygraph_io::persist`]).
    ///
    /// # Errors
    ///
    /// The rename or the sync failed.
    fn persist(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Removes the file `path`.
    ///
    /// # Errors
    ///
    /// The file cannot be removed.
    fn remove_file(&self, path: &Path) -> io::Result<()>;

    /// Removes the empty directory `path`.
    ///
    /// # Errors
    ///
    /// The directory cannot be removed.
    fn remove_dir(&self, path: &Path) -> io::Result<()>;

    /// The names in the directory `path`.
    ///
    /// # Errors
    ///
    /// The directory cannot be read.
    fn list(&self, path: &Path) -> io::Result<Vec<String>>;
}

/// The file system.
#[derive(Clone, Copy, Debug, Default)]
pub struct Disk;

impl Store for Disk {
    type File = FileSink;
    type Source = ReadBack;
    type Lock = File;

    /// Private to the user on Unix (0700).
    fn create_dir(&self, path: &Path) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            std::fs::DirBuilder::new().mode(0o700).create(path)
        }
        #[cfg(not(unix))]
        {
            std::fs::DirBuilder::new().create(path)
        }
    }

    /// On Unix: a directory, not a link, of this user, that no one else can write. On
    /// Windows the owner is not checked: a directory there is the user's if the user
    /// chose its folder.
    fn owned(&self, path: &Path) -> bool {
        let Ok(meta) = std::fs::symlink_metadata(path) else {
            return false;
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            meta.is_dir()
                && meta.uid() == rustix::process::geteuid().as_raw()
                && meta.mode() & 0o022 == 0
        }
        #[cfg(not(unix))]
        {
            meta.is_dir()
        }
    }

    /// The file locked is the one at `path` once the lock is taken: a run that removed
    /// it (`close`) in between leaves a file no other run will find, so the lock is
    /// taken again on the file now there.
    fn lock(&self, path: &Path, mark: &str) -> io::Result<Option<File>> {
        // A file removed under each try means runs are ending and starting: busy.
        for _ in 0..8 {
            let mut file = File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(path)?;
            match file.try_lock() {
                Ok(()) => {}
                Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
                Err(std::fs::TryLockError::Error(e)) => return Err(e),
            }
            if !still_named(&file, path)? {
                continue;
            }
            file.set_len(0)?;
            file.write_all(mark.as_bytes())?;
            return Ok(Some(file));
        }
        Ok(None)
    }

    fn create(&self, path: &Path) -> io::Result<FileSink> {
        FileSink::create(path)
    }

    fn open(&self, path: &Path) -> io::Result<ReadBack> {
        FileSource::open(path).map(ReadBack::Stream)
    }

    fn open_lookups(&self, path: &Path) -> io::Result<ReadBack> {
        MmapSource::open(path).map(ReadBack::Mapped)
    }

    fn persist(&self, from: &Path, to: &Path) -> io::Result<()> {
        everygraph_io::persist(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir(path)
    }

    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        std::fs::read_dir(path)?
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect()
    }
}

/// Whether the locked `file` is still the file at `path`. On Unix a run's `close`
/// removes the lock file while holding it, so a lock taken on the removed file is
/// worthless; elsewhere a locked file cannot be removed.
fn still_named(file: &File, path: &Path) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let held = file.metadata()?;
        let named = std::fs::symlink_metadata(path).ok();
        Ok(named.is_some_and(|n| (n.dev(), n.ino()) == (held.dev(), held.ino())))
    }
    #[cfg(not(unix))]
    {
        let _ = (file, path);
        Ok(true)
    }
}
