// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Sinks: where graphs and spill files are written.
//!
//! Three shapes, one per way the lab wrote files, and one for formats updated in place:
//!
//! - [`AppendSink`]: one writer, front to back, through a large buffer.
//! - [`BlockWriter`]: a file of known length filled in place by many threads, in aligned
//!   blocks, after preallocating it. In the lab, 32 threads `pwrite`-ing into one output
//!   file did not scale (FINDINGS § B1); this writer is the proposed fix and has not
//!   been measured yet.
//! - [`SpillLogs`]: sharded temporary logs for an out-of-core build, read back as
//!   [`FileSource`]s. Through the page cache, never direct: for small appending temp
//!   writes `O_DIRECT` cost 74.6–81.4 s against 33.2–45.3 s (Friendster, 8 GB budget;
//!   FINDINGS § B1).
//! - [`FileSink`]: a file read and written at any offset, with durable syncs: the
//!   [`ByteSink`] of the `.eg` container's update protocol
//!   (`docs/spec/eg-container.md` § 8).

use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::Mutex;

use everygraph_core::{AlignedBuf, ByteSink, ByteSource, ReadError, SEGMENT_ALIGN, WriteError};

use crate::claim::{Claim, Use};
use crate::written::{WRITE_PIECE, Written};
use crate::{FileSource, backend_error, check_bounds, sys};

/// The two header blocks of a container (`docs/spec/eg-container.md` § 2).
const HEADER_BLOCKS: u64 = 8192;

/// Buffer of an [`AppendSink`]: 1 MiB.
const APPEND_BUFFER: usize = 1 << 20;

/// Bounce buffer of a direct [`BlockWriter`] for blocks that are not aligned in memory.
const BOUNCE: usize = 1 << 20;

/// A file written front to back through a 1 MiB buffer. It counts what was written, so
/// that a format writer can record offsets as it goes.
///
/// It refuses a file that a live [`MmapSource`](crate::MmapSource) of this process maps
/// (see there), and the file cannot be mapped until the sink is finished or dropped.
#[derive(Debug)]
pub struct AppendSink {
    // Declared before the claim: the file is flushed and closed first.
    out: BufWriter<ScratchFile>,
    position: u64,
    claim: Claim,
}

/// A file written front to back by one writer, through the caller's buffer: a spill
/// file. Its bytes not yet on the drive count as memory the process holds, and are
/// written back when the room beside the ledger asks for it (the module `written` of
/// this crate). Every sink of this crate counts its file the same way.
#[derive(Debug)]
pub struct ScratchFile {
    // Declared before the file: its count is settled while the file is open.
    written: Written,
    file: File,
}

impl ScratchFile {
    /// Writes through `file`.
    ///
    /// # Errors
    ///
    /// The handle cannot be copied for the count.
    pub fn new(file: File) -> io::Result<Self> {
        Ok(Self {
            written: Written::of(&file)?,
            file,
        })
    }

    /// The file, once what was written is on the drive when a memory limit needs it:
    /// to read back or map. A spill file without a name that is dropped instead takes
    /// its pages with it.
    ///
    /// # Errors
    ///
    /// The writeback failed.
    pub fn into_file(self) -> io::Result<File> {
        self.written.settle()?;
        Ok(self.file)
    }
}

impl Write for ScratchFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.file.write(&buf[..buf.len().min(WRITE_PIECE)])?;
        self.written.wrote(n)?;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl AppendSink {
    /// Creates `path`, or truncates it.
    ///
    /// # Errors
    ///
    /// The file cannot be created, or a live `MmapSource` of this process maps it
    /// ([`io::ErrorKind::ResourceBusy`]; nothing is truncated then).
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        let (file, claim) =
            open_claimed(OpenOptions::new().write(true), path.as_ref(), Use::Write)?;
        file.set_len(0)?;
        Self::with_claim(file, claim)
    }

    /// Appends to `file` from its current position; [`position`](Self::position) counts
    /// from 0 regardless.
    ///
    /// # Errors
    ///
    /// The file's identity cannot be read, or a live `MmapSource` of this process maps
    /// it ([`io::ErrorKind::ResourceBusy`]).
    pub fn from_file(file: File) -> io::Result<Self> {
        let claim = Claim::take(&file, Use::Write)?;
        Self::with_claim(file, claim)
    }

    fn with_claim(file: File, claim: Claim) -> io::Result<Self> {
        Ok(Self {
            out: BufWriter::with_capacity(APPEND_BUFFER, ScratchFile::new(file)?),
            position: 0,
            claim,
        })
    }

    /// Bytes written so far.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.position
    }

    /// Flushes the buffer and returns the file, for the caller to `sync_all` if the
    /// output must be durable. From here on the file may be mapped; the caller must not
    /// write through the returned handle while it is.
    ///
    /// # Errors
    ///
    /// The final write failed.
    pub fn finish(self) -> io::Result<File> {
        let Self { out, claim, .. } = self;
        let file = out
            .into_inner()
            .map_err(io::IntoInnerError::into_error)
            .and_then(ScratchFile::into_file);
        drop(claim);
        file
    }
}

impl Write for AppendSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.out.write(buf)?;
        self.position += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

/// A file of a length known in advance, written in place by any number of threads at
/// once, in blocks of [`SEGMENT_ALIGN`] bytes.
///
/// The file is preallocated when it is created (`fallocate` on Linux; elsewhere it is
/// extended to its length). Every write starts at a multiple of the block size and
/// covers whole blocks, except the write that ends the file. In direct mode
/// ([`create`](Self::create) with `direct`) blocks bypass the page cache; a block
/// whose bytes are aligned in memory ([`AlignedBuf`]) goes to the device without a copy.
/// The rules are the same in both modes, so a caller can switch between them freely.
///
/// Like [`AppendSink`], it refuses a file that a live [`MmapSource`](crate::MmapSource)
/// of this process maps, and holds the file against mapping until it is finished.
#[derive(Debug)]
pub struct BlockWriter {
    // Declared before the file: its count is settled while the file is open.
    written: Written,
    // Declared before the claim: the file is closed first.
    file: File,
    len: u64,
    direct: bool,
    claim: Claim,
}

impl BlockWriter {
    /// Creates (or truncates) `path` and preallocates `len` bytes. With `direct`, the
    /// writes bypass the page cache where the platform and file system allow it
    /// ([`is_direct`](Self::is_direct)).
    ///
    /// # Errors
    ///
    /// The file cannot be created or preallocated (for example, the disk is full), or a
    /// live `MmapSource` of this process maps it ([`io::ErrorKind::ResourceBusy`];
    /// nothing is truncated then).
    pub fn create(path: impl AsRef<Path>, len: u64, direct: bool) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.read(true).write(true);
        let (file, claim, direct) = if direct {
            options.create(true).truncate(false);
            let (file, direct) = sys::open_uncached(&options, path.as_ref())?;
            let claim = Claim::take(&file, Use::Write)?;
            (file, claim, direct)
        } else {
            let (file, claim) = open_claimed(&mut options, path.as_ref(), Use::Write)?;
            (file, claim, false)
        };
        // Truncate only once the claim is held: no map can exist from here on.
        file.set_len(0)?;
        sys::preallocate(&file, len)?;
        Ok(Self {
            written: Written::of(&file)?,
            file,
            len,
            direct,
            claim,
        })
    }

    /// Length of the file being written.
    #[must_use]
    pub const fn len(&self) -> u64 {
        self.len
    }

    /// Whether the file has length 0.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether writes bypass the page cache.
    #[must_use]
    pub const fn is_direct(&self) -> bool {
        self.direct
    }

    /// Writes `data` at `offset`. Several threads may write disjoint ranges at once.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::InvalidInput`] if `offset` is not a multiple of
    /// [`SEGMENT_ALIGN`], if `data` is not a whole number of blocks and does not end the
    /// file, or if it would end past the file's length; otherwise the write failed.
    pub fn write_at(&self, offset: u64, data: &[u8]) -> io::Result<()> {
        let align = SEGMENT_ALIGN as u64;
        let end = offset.checked_add(data.len() as u64);
        let ends_file = end == Some(self.len);
        if !offset.is_multiple_of(align)
            || end.is_none_or(|end| end > self.len)
            || (!data.len().is_multiple_of(SEGMENT_ALIGN) && !ends_file)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "block write of {} bytes at offset {offset} into a file of {} bytes is not \
                     aligned to {SEGMENT_ALIGN}-byte blocks or does not fit",
                    data.len(),
                    self.len
                ),
            ));
        }
        let aligned_in_memory = data.as_ptr().align_offset(SEGMENT_ALIGN) == 0;
        if !self.direct {
            // Pieces of whole blocks: `WRITE_PIECE` is a multiple of the block size.
            let mut at = offset;
            for piece in data.chunks(WRITE_PIECE) {
                sys::write_all_at(&self.file, piece, at)?;
                self.written.wrote(piece.len())?;
                at += piece.len() as u64;
            }
            return Ok(());
        }
        if aligned_in_memory && data.len().is_multiple_of(SEGMENT_ALIGN) {
            return sys::write_all_at(&self.file, data, offset);
        }
        // TODO(#416): up to 1 MiB allocated per call, outside the memory
        // accountant.
        // Direct and not aligned in memory, or the last partial block: copy into an
        // aligned buffer, padding the last block with zeros (`finish` cuts it off).
        let mut bounce =
            AlignedBuf::try_zeroed(BOUNCE.min(data.len().next_multiple_of(SEGMENT_ALIGN)))
                .map_err(io::Error::other)?;
        let bounce = bounce.as_mut_slice();
        let mut at = offset;
        for piece in data.chunks(bounce.len()) {
            let padded = piece.len().next_multiple_of(SEGMENT_ALIGN);
            bounce[..piece.len()].copy_from_slice(piece);
            bounce[piece.len()..padded].fill(0);
            sys::write_all_at(&self.file, &bounce[..padded], at)?;
            at += piece.len() as u64;
        }
        Ok(())
    }

    /// Sets the file to its exact length (a padded last block is cut off) and returns
    /// it, for the caller to `sync_all` if the output must be durable.
    ///
    /// # Errors
    ///
    /// The length cannot be set, or the writeback failed.
    pub fn finish(self) -> io::Result<File> {
        let Self {
            written,
            file,
            len,
            claim,
            ..
        } = self;
        file.set_len(len)?;
        written.settle()?;
        drop(claim);
        Ok(file)
    }
}

/// A file read and written in place, at any offset, by one writer: the
/// [`ByteSink`] that `everygraph_format::container::Writer` commits through.
///
/// [`sync`](ByteSink::sync) is `fsync` (`File::sync_all`: data and length). Writes go
/// straight to the file (`pwrite`), unbuffered: the container writes sections in
/// pieces the caller chose, and a commit in a few large writes.
///
/// **One writer at a time, across processes** (`design/DECISIONS.md`, "A second writer
/// on a graph file is refused"). The sink holds an exclusive lock on its file for as
/// long as it lives, and a second `FileSink` on the file, in this process or another,
/// is refused at once with [`io::ErrorKind::ResourceBusy`]; nothing waits. The sink
/// releases the lock when it is dropped, and the operating system when the process
/// dies, so a crash never leaves a stale lock. On Unix it is `File::try_lock` (`flock`), which
/// is **advisory**: a program that does not take it (an editor, `cp`, `dd`) is not
/// stopped; where the platform has no such lock (`File::try_lock` is `Unsupported`), only
/// the guard within the process remains. On Windows it is the share mode of the open
/// (not `File::try_lock`, whose mandatory lock would stop readers too): no other handle
/// may open the file for writing while the sink is open, whichever program asks.
/// Within the process no other sink of this crate may open the file either.
///
/// **Replacing the file.** The lock is on the open file, not on its name. A sink that
/// finds the file at its path replaced while it opens opens it again; one that is open
/// when the file is replaced by a rename writes to the old file, and its commits are
/// lost. So an in-place compaction holds a `FileSink` on the original until [`persist`]
/// has returned.
///
/// **Memory maps.** The sink may be open on a file that a live
/// [`MmapSource`](crate::MmapSource) of this process maps, and the file may be mapped
/// while it is: each write or length change that would reach a mapped range is refused
/// ([`io::ErrorKind::ResourceBusy`]). A container's commit touches only its header
/// blocks and the bytes from the committed end on, so it goes through beside a map of
/// `8192 … committed end`, and on Unix fails beside a whole-file map (on Windows there
/// is no guard). Other processes are not guarded (see `MmapSource`).
///
/// **Windows and maps of other processes.** Windows refuses to shorten a file that
/// another process maps. The sink then takes a [`set_len`](ByteSink::set_len) to 8192
/// bytes or more for a container's cut of its uncommitted tail, and leaves the bytes
/// past the new length in place (the container allows them, spec § 7). Any user of a
/// `FileSink` that shortens a file to 8192 bytes or more gets that behaviour too; a
/// shorter length, and [`create`](Self::create), fail with the system's error.
#[derive(Debug)]
pub struct FileSink {
    // Declared before the file: its count is settled while the file is open.
    written: Written,
    // Declared before the claim: the lock is released, and the file closed, first.
    file: Locked,
    len: u64,
    claim: Claim,
}

impl FileSink {
    /// Creates `path`, or empties it — at once and without a sync. Never point it at
    /// a live `NAME.eg`: write a new graph or a compacted copy to a temporary name and
    /// [`persist`] it over the old one.
    ///
    /// # Errors
    ///
    /// The file cannot be created; another `FileSink` holds it, in this process or
    /// another, or another sink of this process writes it, or a live `MmapSource` of
    /// this process maps any of it ([`io::ErrorKind::ResourceBusy`]; nothing is
    /// truncated then).
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        let (file, claim) = open_alone(
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false),
            path.as_ref(),
        )?;
        let len = file.0.metadata()?.len();
        let mut sink = Self {
            written: Written::of(&file.0)?,
            file,
            len,
            claim,
        };
        sink.resize(0, false)?;
        Ok(sink)
    }

    /// Opens the existing file `path` for reading and writing; nothing is changed.
    ///
    /// # Errors
    ///
    /// The file cannot be opened; another `FileSink` holds it, in this process or
    /// another, or another sink of this process writes it
    /// ([`io::ErrorKind::ResourceBusy`]).
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let (file, claim) = open_alone(OpenOptions::new().read(true).write(true), path.as_ref())?;
        let len = file.0.metadata()?.len();
        Ok(Self {
            written: Written::of(&file.0)?,
            file,
            len,
            claim,
        })
    }

    /// Sets the length, unless that would cut off or extend into a mapped range.
    ///
    /// With `tail_cut`, the container's cut of what lies past its new committed end
    /// (`docs/spec/eg-container.md` § 8, step 1): Windows refuses to shorten a file that
    /// another process maps, and the bytes past `len` then stay in the file, never read
    /// through the sink, until a later cut succeeds. A container allows a file longer
    /// than its committed end (§ 7). Any other refused shortening is an error.
    fn resize(&mut self, len: u64, tail_cut: bool) -> io::Result<()> {
        let file = &self.file.0;
        match self
            .claim
            .guard(self.len.min(len)..u64::MAX, || file.set_len(len))
        {
            Err(e) if tail_cut && sys::is_user_mapped(&e) && file.metadata()?.len() > len => {}
            result => result?,
        }
        self.len = len;
        Ok(())
    }
}

/// Opens `path` with `options` for a [`FileSink`]: held alone in this process, and
/// locked against writers in other processes.
///
/// A file replaced by a rename between the open and the lock (an in-place compaction,
/// [`persist`]) is not the file at `path` any more, and a commit to it would be lost: so
/// on Unix the locked file must still be the one at `path`, by device and inode, or it
/// is opened again.
fn open_alone(options: &mut OpenOptions, path: &Path) -> io::Result<(Locked, Claim)> {
    let refused = |who: String| {
        io::Error::new(
            io::ErrorKind::ResourceBusy,
            format!("{}: {who}; run again once it has finished", path.display()),
        )
    };
    sys::lock_options(options);
    for _ in 0..3 {
        let file = options.open(path).map_err(|e| {
            if sys::is_sharing_violation(&e) {
                refused("another program has this file open".to_owned())
            } else {
                e
            }
        })?;
        let claim = Claim::take(&file, Use::WriteAlone)?;
        if !sys::try_lock(&file)? {
            let who = sys::lock_holder(&file).map_or_else(
                || "another process is writing this file".to_owned(),
                |pid| format!("process {pid} is writing this file"),
            );
            return Err(refused(who));
        }
        let file = Locked(file);
        if sys::same_file(&file.0, path)? {
            return Ok((file, claim));
        }
    }
    Err(refused(
        "the file was replaced while it was being opened".to_owned(),
    ))
}

/// A file under the lock of [`sys::try_lock`], which is released when this is dropped.
/// Closing the file is not enough: the lock lasts while any copy of the open file does,
/// and a child process that another thread is starting holds a copy of every open file
/// until its `exec`.
#[derive(Debug)]
struct Locked(File);

impl Drop for Locked {
    fn drop(&mut self) {
        sys::unlock(&self.0);
    }
}

impl ByteSource for FileSink {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        check_bounds(offset, buf.len(), self.len)?;
        sys::read_exact_at(&self.file.0, buf, offset).map_err(backend_error)
    }
}

impl ByteSink for FileSink {
    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), WriteError> {
        let end = offset
            .checked_add(data.len() as u64)
            .ok_or(WriteError::TooLarge { len: u64::MAX })?;
        if data.is_empty() && end > self.len {
            // A write of nothing past the end still extends the sink (the contract).
            return self.resize(end, false).map_err(write_error);
        }
        let (file, written) = (&self.file.0, &self.written);
        self.claim
            .guard(offset..end, || {
                let mut at = offset;
                for piece in data.chunks(WRITE_PIECE) {
                    sys::write_all_at(file, piece, at)?;
                    written.wrote(piece.len())?;
                    at += piece.len() as u64;
                }
                Ok(())
            })
            .map_err(write_error)?;
        self.len = self.len.max(end);
        Ok(())
    }

    fn set_len(&mut self, len: u64) -> Result<(), WriteError> {
        // A container's committed end is past its header blocks (spec § 2, § 8): only a
        // cut at or past them can be its tail cut. `Writer::create` empties the file
        // first, and that must fail if the file is mapped.
        let tail_cut = len >= HEADER_BLOCKS;
        self.resize(len, tail_cut).map_err(write_error)
    }

    fn sync(&mut self) -> Result<(), WriteError> {
        self.file.0.sync_all().map_err(write_error)?;
        self.written.forget();
        Ok(())
    }
}

fn write_error(error: io::Error) -> WriteError {
    WriteError::Backend(Box::new(error))
}

/// Opens `path` with `options`, creating it if needed but not truncating it, and claims
/// it for writing: a file that a live map holds is refused before anything changes.
fn open_claimed(
    options: &mut OpenOptions,
    path: &Path,
    used_for: Use,
) -> io::Result<(File, Claim)> {
    let file = options.create(true).truncate(false).open(path)?;
    let claim = Claim::take(&file, used_for)?;
    Ok((file, claim))
}

/// Gives the file `partial` the name `destination`, replacing what had that name, and
/// makes the new name durable: the last step of writing a graph (`NAME.eg.partial` →
/// `NAME.eg`, ux-contract C-1) or of a compaction. At every instant `destination` is
/// either the old file or the new one, whole.
///
/// A writer that holds the old file open keeps writing to it after the rename, and its
/// commits are lost. So a compaction in place holds a [`FileSink`] on `destination`
/// (which refuses every other writer) from before it reads the original until this
/// function has returned.
///
/// The caller has made the file's content durable first (a container's commit does).
/// Both paths must be on the same file system. On Unix the rename is `rename(2)` and
/// the directory holding `destination` is then synced, which is what makes the rename
/// itself survive a power cut. On Windows the rename is `MoveFileExW` with
/// `MOVEFILE_REPLACE_EXISTING` (std's `rename`); std offers no write-through flag and
/// no way to sync a directory there, so the rename is durable only once NTFS commits
/// its journal (a power cut just after may leave the old file under the name; never a
/// mixture). `MOVEFILE_WRITE_THROUGH` would not change that: Microsoft documents it as
/// flushing a move done as a copy and a delete, between volumes, and both paths here
/// are on one volume. Calling it would need a foreign function of our own.
///
/// # Errors
///
/// The rename failed (nothing changed), or the directory could not be synced (the
/// rename happened; it may not survive a power cut).
pub fn persist(partial: impl AsRef<Path>, destination: impl AsRef<Path>) -> io::Result<()> {
    let destination = destination.as_ref();
    std::fs::rename(partial.as_ref(), destination)?;
    #[cfg(unix)]
    {
        let dir = match destination.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir,
            _ => Path::new("."),
        };
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// Sharded temporary logs: append-only files that an out-of-core build spills into and
/// reads back.
///
/// Each shard is one temporary file behind its own lock, so workers appending to
/// different shards do not wait for each other; a worker is expected to batch its
/// records and append large pieces, as the lab's ingest did (8 MiB per spill chunk).
/// The files are deleted by the operating system when the last handle to them closes
/// (unlinked at creation on Unix), so nothing is left behind, even after a crash.
#[derive(Debug)]
pub struct SpillLogs {
    shards: Vec<Mutex<AppendSink>>,
}

impl SpillLogs {
    /// Creates `shards` empty logs in `dir`.
    ///
    /// # Errors
    ///
    /// A file cannot be created in `dir`.
    pub fn create(dir: impl AsRef<Path>, shards: usize) -> io::Result<Self> {
        let shards = (0..shards)
            .map(|_| {
                Ok(Mutex::new(AppendSink::from_file(sys::create_temp(
                    dir.as_ref(),
                )?)?))
            })
            .collect::<io::Result<_>>()?;
        Ok(Self { shards })
    }

    /// Number of shards.
    #[must_use]
    pub fn shards(&self) -> usize {
        self.shards.len()
    }

    /// Appends `bytes` to shard `shard`.
    ///
    /// # Errors
    ///
    /// The write failed, or a thread panicked while appending to this shard (its
    /// contents are then unknown).
    ///
    /// # Panics
    ///
    /// If `shard` is not below [`shards`](Self::shards).
    pub fn append(&self, shard: usize, bytes: &[u8]) -> io::Result<()> {
        self.shards[shard]
            .lock()
            .map_err(|_| io::Error::other("a writer panicked while appending to this spill shard"))?
            .write_all(bytes)
    }

    /// Flushes every shard and returns them, in shard order, as sources to read back.
    /// Each file is deleted when its source is dropped.
    ///
    /// # Errors
    ///
    /// A final write failed, or a writer had panicked (see [`append`](Self::append)).
    pub fn finish(self) -> io::Result<Vec<FileSource>> {
        self.shards
            .into_iter()
            .map(|shard| {
                let sink = shard.into_inner().map_err(|_| {
                    io::Error::other("a writer panicked while appending to this spill shard")
                })?;
                FileSource::from_file(sink.finish()?)
            })
            .collect()
    }
}

// Windows children inherit no handle that std opens.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A copy of the open file, the one a child process holds between its `fork` and its
    /// `exec`, does not keep the lock once the sink is dropped.
    #[test]
    fn a_dropped_sink_leaves_no_lock_on_a_copy_of_its_file() {
        let path = std::env::temp_dir().join(format!("everygraph-lock-{}", std::process::id()));
        let sink = FileSink::create(&path).unwrap();
        let copy = sink.file.0.try_clone().unwrap();
        drop(sink);
        FileSink::open(&path).unwrap();
        drop(copy);
        std::fs::remove_file(path).unwrap();
    }
}
