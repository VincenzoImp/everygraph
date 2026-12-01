// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`FileRange`]: a range of a file, streamed in the read mode a plan gives.

use std::fs::File;
use std::io;
use std::ops::Range;

use everygraph_core::{ByteSource, NoDirect, ReadMode, ReadModes};

use crate::{FileSource, sys};

/// A range of a file, held open for the streams of the engine
/// ([`ReadModes`]): positional reads through the page cache, and, where the platform and
/// the file system allow it, direct reads around it. The direct open is made once, when
/// the value is made, so a plan knows whether it can read direct before it runs.
///
/// Direct reads are used on Linux only. The file is opened again for them; on a file
/// system held in memory (tmpfs, ramfs) it is not, since every byte there is cached.
#[derive(Debug)]
pub struct FileRange {
    buffered: FileSource,
    direct: Result<FileSource, NoDirect>,
}

impl FileRange {
    /// Holds `range` of `file`, which must be open for reading.
    ///
    /// # Errors
    ///
    /// The file cannot be held open again or its length read, or `range` is not inside
    /// it ([`io::ErrorKind::InvalidInput`]).
    pub fn new(file: &File, range: Range<u64>) -> io::Result<Self> {
        if range.start > range.end || range.end > file.metadata()?.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the range is not inside the file",
            ));
        }
        let direct = sys::reopen_direct(file).map(|f| FileSource::range(f, range.clone(), true));
        Ok(Self {
            buffered: FileSource::range(file.try_clone()?, range, false),
            direct,
        })
    }
}

impl ReadModes for FileRange {
    fn cached_bytes(&self) -> Option<u64> {
        self.buffered.cached_bytes()
    }

    fn direct(&self) -> Result<(), NoDirect> {
        self.direct.as_ref().map(|_| ()).map_err(|e| *e)
    }

    fn stream(&self, mode: ReadMode) -> (&(dyn ByteSource + Sync), ReadMode) {
        match (&self.direct, mode) {
            (Ok(direct), ReadMode::Direct) => (direct, ReadMode::Direct),
            _ => (&self.buffered, ReadMode::Buffered),
        }
    }
}
