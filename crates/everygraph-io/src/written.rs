// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Bytes written and not yet on the drive. They are held in memory, in the page cache.
//! On Linux that memory is charged to the process's control group, and the kernel
//! cannot drop a page while it is dirty or being written back. When the drive takes the
//! bytes more slowly than the process writes them, these pages fill the room that a
//! hard limit (`MemoryMax`) leaves beside the ledger, and the kernel kills the process.
//! In the nightly no-OOM runs on the GitHub runners, builds at a budget of 191 MB were
//! killed with 18 MB dirty and 43 MB under writeback beside 194 MB of anonymous memory,
//! and no other page to reclaim (exploratory, PR of `f2-33-written-pages-bounded`).
//!
//! So every file that the sinks of this crate and [`ScratchFile`] write counts its bytes
//! not yet written back, in one count for the process. [`PAGES`](crate::PAGES) counts
//! them with its kept blocks (`everygraph_core::Kept`), so a root budget holds them
//! within its limit, beside its ledger:
//!
//! - a reservation that would take the ledger and them above the limit has them written
//!   back first;
//! - between reservations, the root tells them the room its limit leaves beside the
//!   ledger. Once a write takes them above half of that room, the writer starts the
//!   writeback of its file; above the room, the writer waits until the files with the
//!   most bytes are written back, down to half of the room.
//!
//! Writeback is `sync_file_range`, as `RocksDB`'s `strict_bytes_per_sync` and
//! `PostgreSQL`'s `backend_flush_after` bound the dirty pages of their writes: data only,
//! so a clean page needs no journal commit. A file written back is not durable; the
//! callers that need that still sync. A write is cut into pieces of at most
//! [`WRITE_PIECE`], so the count passes the room by at most one piece per thread that
//! writes, which the reserve's term for a thread holds (`docs/ux-contract.md` P-21).
//!
//! Without a root of `PAGES`, or with no limit, the room is unbounded and nothing waits.
//! Only Linux charges the page cache to a limit that the process runs under, so
//! elsewhere nothing is counted.

use std::fs::File;
use std::io;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use everygraph_core::widen;

use crate::sys;

/// The most bytes written to a file in one call of a sink of this crate.
pub const WRITE_PIECE: usize = 256 << 10;

/// Bytes written and not yet written back, of all the files: at least the sum of their
/// counts.
static UNSYNCED: AtomicU64 = AtomicU64::new(0);

/// The room that the root's limit leaves beside its ledger and the kept blocks.
static ROOM: AtomicU64 = AtomicU64::new(u64::MAX);

/// The files that count, for the writer that waits for the largest.
static FILES: Mutex<Vec<Weak<Pending>>> = Mutex::new(Vec::new());

/// A handle of a file being written, and its bytes written since its last writeback.
#[derive(Debug)]
struct Pending {
    file: File,
    bytes: AtomicU64,
}

impl Pending {
    /// Writes the file back and waits for it; returns the bytes taken off the count.
    fn write_back(&self) -> io::Result<u64> {
        let bytes = self.bytes.swap(0, AcqRel);
        if bytes == 0 {
            return Ok(0);
        }
        let done = sys::write_back(&self.file, true);
        UNSYNCED.fetch_sub(bytes, AcqRel);
        done.map(|()| bytes)
    }
}

/// The count of one file being written (module documentation). Dropping it waits for
/// what the file still holds, unless the file has no name left (its pages go with it) or
/// the room is unbounded.
#[derive(Debug)]
pub(crate) struct Written(Option<Arc<Pending>>);

impl Written {
    /// The count of the file that `file` is a handle of.
    ///
    /// # Errors
    ///
    /// The handle cannot be copied.
    pub(crate) fn of(file: &File) -> io::Result<Self> {
        if !cfg!(target_os = "linux") {
            return Ok(Self(None));
        }
        let pending = Arc::new(Pending {
            file: file.try_clone()?,
            bytes: AtomicU64::new(0),
        });
        let mut files = lock();
        files.retain(|f| f.strong_count() > 0);
        files.push(Arc::downgrade(&pending));
        Ok(Self(Some(pending)))
    }

    /// Counts `bytes` just written to the file, and writes files back as the room says
    /// (module documentation).
    ///
    /// # Errors
    ///
    /// A writeback failed.
    pub(crate) fn wrote(&self, bytes: usize) -> io::Result<()> {
        let Some(pending) = &self.0 else {
            return Ok(());
        };
        let bytes = widen(bytes);
        // The total first: a writeback takes a file's bytes off it only after they are in
        // it.
        let total = UNSYNCED.fetch_add(bytes, AcqRel) + bytes;
        pending.bytes.fetch_add(bytes, AcqRel);
        let room = ROOM.load(Acquire);
        if total > room / 2 {
            sys::write_back(&pending.file, false)?;
        }
        if total > room {
            give_back(total - room / 2)?;
        }
        Ok(())
    }

    /// Writes the file back and waits for it when the room is bounded; otherwise takes
    /// its bytes off the count. For a file that stays: mapped, or under its name.
    ///
    /// # Errors
    ///
    /// The writeback failed.
    pub(crate) fn settle(&self) -> io::Result<()> {
        match &self.0 {
            Some(_) if ROOM.load(Acquire) == u64::MAX => {
                self.forget();
                Ok(())
            }
            Some(p) => p.write_back().map(drop),
            None => Ok(()),
        }
    }

    /// Takes the file's bytes off the count without a writeback: it was synced, or it was
    /// emptied.
    pub(crate) fn forget(&self) {
        if let Some(p) = &self.0 {
            UNSYNCED.fetch_sub(p.bytes.swap(0, AcqRel), AcqRel);
        }
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        match &self.0 {
            // A file without a name and without a map loses its pages with its last
            // handle.
            Some(p) if unlinked(&p.file) => self.forget(),
            _ => {
                let _ = self.settle();
            }
        }
    }
}

#[cfg(unix)]
fn unlinked(file: &File) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    file.metadata().is_ok_and(|m| m.nlink() == 0)
}

#[cfg(not(unix))]
fn unlinked(_: &File) -> bool {
    false
}

fn lock() -> std::sync::MutexGuard<'static, Vec<Weak<Pending>>> {
    FILES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Bytes that the process holds written and not yet written back (0 off Linux).
#[must_use]
pub fn unsynced() -> u64 {
    UNSYNCED.load(Acquire)
}

/// The room that the root's limit leaves beside the ledger and the kept blocks.
pub(crate) fn set_room(bytes: u64) {
    ROOM.store(bytes, Release);
}

/// Writes back the files with the most bytes first, and waits for them, until `bytes`
/// are off the count or none is left.
///
/// # Errors
///
/// A writeback failed.
pub(crate) fn give_back(bytes: u64) -> io::Result<()> {
    let mut files: Vec<(u64, Arc<Pending>)> = lock()
        .iter()
        .filter_map(Weak::upgrade)
        .map(|f| (f.bytes.load(Acquire), f))
        .filter(|f| f.0 > 0)
        .collect();
    files.sort_unstable_by_key(|f| std::cmp::Reverse(f.0));
    let mut given = 0;
    for (_, file) in files {
        if given >= bytes {
            break;
        }
        given += file.write_back()?;
    }
    Ok(())
}
