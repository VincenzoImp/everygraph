// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A slow drive in the read path (REPORT § 8.3): a [`ByteSource`] that counts the bytes
//! read through it and, with a rate, lets them through no faster than that rate, all
//! threads together, as one drive's bandwidth is shared. The io controller of cgroups
//! would do this in the kernel, but systemd does not delegate it to user scopes on the
//! lab machine (`bench/README.md`, "Every repetition").
//!
//! A read of `n` bytes is due when the bytes granted before it, plus `n`, have taken
//! their time at the rate since the first read began; it waits until then. So no span
//! of reads that starts with the first one moves more than `rate × elapsed` bytes, and
//! the reads span at least `bytes / rate`. Time is a [`Clock`]: the machine's, or in a
//! test one that moves only when a read waits.

use std::ops::Range;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use everygraph_core::{AccessHint, ByteSource, NoDirect, ReadError, ReadMode, ReadModes};

/// What the reads through a [`Throttle`] came to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traffic {
    /// Bytes read.
    pub bytes: u64,
    /// Reads.
    pub reads: u64,
    /// Seconds from the start of the first read to the end of the last.
    pub seconds: f64,
}

impl Traffic {
    /// Bytes per second over the span of the reads; `None` before any read.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "a rate: 2^53 bytes is far beyond any read"
    )]
    pub fn rate(&self) -> Option<f64> {
        (self.seconds > 0.0).then(|| self.bytes as f64 / self.seconds)
    }
}

#[derive(Debug, Default)]
struct State {
    first: Option<Instant>,
    last: Option<Instant>,
    granted: u64,
    reads: u64,
}

/// The time a [`Throttle`] keeps.
pub trait Clock: Sync {
    /// Now.
    fn now(&self) -> Instant;

    /// Returns at `due` or later.
    fn wait_until(&self, due: Instant);
}

/// The machine's clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wall;

impl Clock for Wall {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn wait_until(&self, due: Instant) {
        let wait = due.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
    }
}

impl<C: Clock> Clock for &C {
    fn now(&self) -> Instant {
        (*self).now()
    }

    fn wait_until(&self, due: Instant) {
        (*self).wait_until(due);
    }
}

/// `inner`, counted, and limited to `rate` bytes per second when one is given.
#[derive(Debug)]
pub struct Throttle<S, C = Wall> {
    inner: S,
    rate: Option<f64>,
    clock: C,
    state: Mutex<State>,
}

impl<S> Throttle<S> {
    /// Counts the reads of `inner`, and with `rate` (bytes per second) holds them to it.
    #[must_use]
    pub fn new(inner: S, rate: Option<u64>) -> Self {
        Self::with_clock(inner, rate, Wall)
    }
}

impl<S, C: Clock> Throttle<S, C> {
    /// [`Throttle::new`] on `clock`.
    #[must_use]
    pub fn with_clock(inner: S, rate: Option<u64>, clock: C) -> Self {
        #[allow(clippy::cast_precision_loss, reason = "a rate in bytes per second")]
        let rate = rate.map(|r| r as f64);
        Self {
            inner,
            rate,
            clock,
            state: Mutex::new(State::default()),
        }
    }

    /// The reads so far.
    #[must_use]
    pub fn traffic(&self) -> Traffic {
        let s = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Traffic {
            bytes: s.granted,
            reads: s.reads,
            seconds: match (s.first, s.last) {
                (Some(a), Some(b)) => b.duration_since(a).as_secs_f64(),
                _ => 0.0,
            },
        }
    }

    /// Books `n` bytes; returns when the read is due.
    fn book(&self, n: u64) -> Instant {
        let mut s = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = self.clock.now();
        let first = *s.first.get_or_insert(now);
        s.granted += n;
        s.reads += 1;
        #[allow(clippy::cast_precision_loss, reason = "bytes over a rate")]
        let due = self.rate.map_or(now, |r| {
            first + Duration::from_secs_f64(s.granted as f64 / r)
        });
        due.max(now)
    }

    fn done(&self) {
        let mut s = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = self.clock.now();
        s.last = Some(s.last.map_or(now, |l| l.max(now)));
    }
}

impl<S: ByteSource, C: Clock> ByteSource for Throttle<S, C> {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        let due = self.book(buf.len() as u64);
        self.clock.wait_until(due);
        let read = self.inner.read_at(offset, buf);
        self.done();
        read
    }

    // `as_slice` and `slice` keep their defaults (`None`): a reader that could take the
    // bytes as a slice would bypass the drive.

    fn advise(&self, range: Range<u64>, hint: AccessHint) {
        self.inner.advise(range, hint);
    }
}

/// The streams of a file range, each through its own [`Throttle`]: the engine opens the
/// one its plan's read mode gives.
#[expect(
    missing_debug_implementations,
    reason = "two borrowed byte sources, no `Debug`"
)]
pub struct Throttled<'a> {
    part: &'a (dyn ReadModes + 'a),
    buffered: Throttle<&'a (dyn ByteSource + Sync)>,
    direct: Throttle<&'a (dyn ByteSource + Sync)>,
}

impl<'a> Throttled<'a> {
    /// The streams of `part`, at most `rate` bytes per second when one is given.
    #[must_use]
    pub fn new(part: &'a (dyn ReadModes + 'a), rate: Option<u64>) -> Self {
        Self {
            part,
            buffered: Throttle::new(part.stream(ReadMode::Buffered).0, rate),
            direct: Throttle::new(part.stream(ReadMode::Direct).0, rate),
        }
    }

    /// The reads so far, of the stream that was read.
    #[must_use]
    pub fn traffic(&self) -> Traffic {
        let direct = self.direct.traffic();
        if direct.reads > 0 {
            direct
        } else {
            self.buffered.traffic()
        }
    }
}

impl ReadModes for Throttled<'_> {
    fn cached_bytes(&self) -> Option<u64> {
        self.part.cached_bytes()
    }

    fn direct(&self) -> Result<(), NoDirect> {
        self.part.direct()
    }

    fn stream(&self, mode: ReadMode) -> (&(dyn ByteSource + Sync), ReadMode) {
        match self.part.stream(mode).1 {
            ReadMode::Direct => (&self.direct, ReadMode::Direct),
            got => (&self.buffered, got),
        }
    }
}
