// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Counted`], a byte source that counts the bytes read from it.

use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use everygraph_core::{AccessHint, ByteSource, ReadError};

/// `inner`, read through [`ByteSource::read_at`] only (it lends no slice), with a count of
/// the bytes read. Advice passes through.
#[derive(Debug)]
pub struct Counted<S> {
    inner: S,
    read: AtomicU64,
}

impl<S> Counted<S> {
    /// `inner`, nothing read yet.
    pub const fn new(inner: S) -> Self {
        Self {
            inner,
            read: AtomicU64::new(0),
        }
    }

    /// The bytes read so far.
    pub fn read(&self) -> u64 {
        self.read.load(Relaxed)
    }

    /// The bytes read since the last call, or since it was made.
    pub fn take(&self) -> u64 {
        self.read.swap(0, Relaxed)
    }

    /// The source it reads.
    pub const fn inner(&self) -> &S {
        &self.inner
    }
}

impl<S: ByteSource> ByteSource for Counted<S> {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        self.read.fetch_add(buf.len() as u64, Relaxed);
        self.inner.read_at(offset, buf)
    }

    fn advise(&self, range: Range<u64>, hint: AccessHint) {
        self.inner.advise(range, hint);
    }
}
