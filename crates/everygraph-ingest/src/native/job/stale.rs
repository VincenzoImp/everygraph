// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Scratch directories that no run will find again (R-10).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::{Call, Disk, LOCK, MANIFEST, Manifest, Store as _};

/// Scratch that no run will find again, or not soon (R-10): a `.everygraph-*`
/// directory of `root` other than `ours`, with no live owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaleScratch {
    /// The directory.
    pub dir: PathBuf,
    /// The bytes of its files.
    pub bytes: u64,
    /// When its run stopped, in nanoseconds since 1970-01-01 UTC, if known.
    pub stopped: Option<i64>,
    /// The command that made it, if its manifest says.
    pub call: Option<Call>,
}

/// The other scratch directories of `root` that no live run holds (R-10), by name.
/// None is changed.
#[must_use]
pub fn others(root: &Path, ours: &Path) -> Vec<StaleScratch> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let name = entry.file_name();
        let ours_too = dir == ours || Some(name.as_os_str()) == ours.file_name();
        let scratch = name.to_string_lossy().starts_with(".everygraph-");
        // Another user's directory, or a link, is not opened: what it holds could be a
        // FIFO that blocks an open, or a link to anywhere.
        if ours_too || !scratch || !Disk.owned(&dir) {
            continue;
        }
        let regular =
            |name: &str| std::fs::symlink_metadata(dir.join(name)).is_ok_and(|m| m.is_file());
        let live = regular(LOCK)
            && File::open(dir.join(LOCK)).is_ok_and(|f| match f.try_lock_shared() {
                Ok(()) => false,
                Err(std::fs::TryLockError::WouldBlock) => true,
                Err(std::fs::TryLockError::Error(_)) => false,
            });
        if live {
            continue;
        }
        let manifest = regular(MANIFEST)
            .then(|| std::fs::read(dir.join(MANIFEST)).ok())
            .flatten()
            .and_then(|b| Manifest::parse(&b));
        let bytes = std::fs::read_dir(&dir)
            .map(|d| {
                d.flatten()
                    .filter_map(|e| e.metadata().ok())
                    .map(|m| m.len())
                    .sum()
            })
            .unwrap_or(0);
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_nanos()).ok());
        found.push(StaleScratch {
            dir,
            bytes,
            stopped: manifest.as_ref().map(Manifest::stopped_at).or(modified),
            call: manifest.map(|m| m.call),
        });
    }
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    found
}
