// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The read time of a stream: the wall time during which a read is under way.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use everygraph_core::{AccessHint, ByteSource, Clock, ReadError};

/// A stream's data part whose reads `clock` times: the wall time during which at least
/// one read is under way, so that readers that wait together count once.
///
/// No lock: `state` holds the reads under way (the top [`READS`] bits) and a time in
/// nanoseconds (the rest): the start of the busy interval while reads are under way,
/// else the end of the last one. A read costs two clock readings, two loads and two
/// compare-and-swaps when no other read races it, and one more atomic add when it ends
/// an interval.
pub(super) struct Timed<'a> {
    data: &'a (dyn ByteSource + Sync),
    clock: &'a dyn Clock,
    state: AtomicU64,
    /// The wall time so far with a read under way, in closed intervals.
    ns: AtomicU64,
    /// Set when a reading did not fit [`TIME`]: the read time is then not known.
    lost: AtomicBool,
}

/// Bits of [`Timed::state`] that count reads under way: one per thread at most.
const READS: u32 = 16;
/// The time bits of [`Timed::state`]: 2^48 ns, about 78 hours.
const TIME: u64 = (1 << (64 - READS)) - 1;
/// One read under way in [`Timed::state`].
const ONE: u64 = 1 << (64 - READS);

impl<'a> Timed<'a> {
    pub(super) fn new(data: &'a (dyn ByteSource + Sync), clock: &'a dyn Clock) -> Self {
        Self {
            data,
            clock,
            state: AtomicU64::new(0),
            ns: AtomicU64::new(0),
            lost: AtomicBool::new(false),
        }
    }

    /// The wall time so far with a read under way; `None` if a reading passed [`TIME`].
    pub(super) fn ns(&self) -> Option<u64> {
        (!self.lost.load(Ordering::Relaxed)).then(|| self.ns.load(Ordering::Relaxed))
    }

    /// The time now, as [`Timed::state`] holds it.
    fn now(&self) -> u64 {
        let now = self.clock.now_ns();
        if now > TIME {
            self.lost.store(true, Ordering::Relaxed);
        }
        now & TIME
    }

    /// Starts a read: the interval starts with it when no read is under way, and not
    /// before the end of the last one, whose clock reading may be later than this one.
    fn begin(&self) -> Reading<'_, 'a> {
        let now = self.now();
        self.state.update(Ordering::AcqRel, Ordering::Acquire, |s| {
            if s < ONE {
                ONE | now.max(s)
            } else {
                debug_assert!(s < !TIME, "more reads under way than threads");
                s + ONE
            }
        });
        Reading(self)
    }

    /// Ends a read: the last one under way closes the interval.
    fn end(&self) {
        let now = self.now();
        let close = |s: u64| (s >> (64 - READS) == 1).then(|| now.max(s & TIME));
        let s = self.state.update(Ordering::AcqRel, Ordering::Acquire, |s| {
            close(s).unwrap_or(s - ONE)
        });
        if let Some(end) = close(s) {
            self.ns.fetch_add(end - (s & TIME), Ordering::Relaxed);
        }
    }
}

/// A read of a [`Timed`] under way, ended when dropped, so that a read that fails or
/// panics still closes its interval.
struct Reading<'t, 'a>(&'t Timed<'a>);

impl Drop for Reading<'_, '_> {
    fn drop(&mut self) {
        self.0.end();
    }
}

impl ByteSource for Timed<'_> {
    fn len(&self) -> u64 {
        self.data.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        let _reading = self.begin();
        self.data.read_at(offset, buf)
    }

    fn as_slice(&self) -> Option<&[u8]> {
        self.data.as_slice()
    }

    fn slice(&self, range: std::ops::Range<u64>) -> Option<&[u8]> {
        self.data.slice(range)
    }

    fn advise(&self, range: std::ops::Range<u64>, hint: AccessHint) {
        self.data.advise(range, hint);
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

    use everygraph_core::{ByteSource, Clock, ReadError, par};

    use super::Timed;

    /// A clock that shows the time the test sets.
    #[derive(Default)]
    struct Manual(AtomicU64);

    impl Clock for Manual {
        fn now_ns(&self) -> u64 {
            self.0.load(SeqCst)
        }

        fn thread_cpu_ns(&self) -> Option<u64> {
            None
        }
    }

    /// A data part whose reads run `F` and read nothing.
    struct Hook<F>(F);

    impl<F: Fn() + Sync> ByteSource for Hook<F> {
        fn len(&self) -> u64 {
            1 << 20
        }

        fn read_at(&self, _: u64, _: &mut [u8]) -> Result<(), ReadError> {
            (self.0)();
            Ok(())
        }
    }

    /// Two reads under way together count once: the read time is the union of their
    /// intervals, not their sum. A read that panics still ends its interval.
    #[test]
    fn reads_under_way_together_count_once() {
        let clock = Manual::default();
        // Two reads on two threads both begin at 0 and meet; one sets the clock to 10,
        // and both end then. The core's dev-dependency has threads.
        let (met, set) = (Barrier::new(2), Barrier::new(2));
        let both = Hook(|| {
            if met.wait().is_leader() {
                clock.0.store(10, SeqCst);
            }
            set.wait();
        });
        let timed = Timed::new(&both, &clock);
        let two = NonZeroUsize::new(2).unwrap();
        par::with_threads(two, || {
            par::for_each_range(2, NonZeroUsize::MIN, |_| timed.read_at(0, &mut []).unwrap());
        })
        .unwrap();
        assert_eq!(timed.ns(), Some(10), "the union, not the sum (20)");

        // Each read moves the clock on by 5; the first panics.
        let step = Hook(|| {
            if clock.0.fetch_add(5, SeqCst) == 10 {
                panic!("a read that panics");
            }
        });
        let timed = Timed::new(&step, &clock);
        let panicked = catch_unwind(AssertUnwindSafe(|| timed.read_at(0, &mut [])));
        assert!(panicked.is_err());
        timed.read_at(0, &mut []).unwrap();
        assert_eq!(timed.ns(), Some(10), "each read's interval closed");
    }

    /// A reading of the clock that fits the 48 time bits keeps the read time; one past
    /// them loses it.
    #[test]
    fn a_clock_past_the_time_bits_loses_the_read_time() {
        let none = Hook(|| ());
        for (now, kept) in [(super::TIME, true), (super::TIME + 1, false)] {
            let clock = Manual(AtomicU64::new(now));
            let timed = Timed::new(&none, &clock);
            timed.read_at(0, &mut []).unwrap();
            assert_eq!(timed.ns().is_some(), kept, "{now}");
        }
    }

    /// Timing a data part changes nothing of it: its bytes in memory, its slices and the
    /// advice it is given are its own.
    #[test]
    fn a_timed_data_part_is_the_data_part() {
        use everygraph_core::{AccessHint, MemorySource};
        use std::sync::Mutex;

        /// Bytes in memory that keep the advice they are given.
        struct Advised(
            MemorySource<Vec<u8>>,
            Mutex<Vec<(std::ops::Range<u64>, AccessHint)>>,
        );
        impl ByteSource for Advised {
            fn len(&self) -> u64 {
                self.0.len()
            }
            fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
                self.0.read_at(offset, buf)
            }
            fn as_slice(&self) -> Option<&[u8]> {
                self.0.as_slice()
            }
            fn slice(&self, range: std::ops::Range<u64>) -> Option<&[u8]> {
                self.0.slice(range)
            }
            fn advise(&self, range: std::ops::Range<u64>, hint: AccessHint) {
                self.1.lock().unwrap().push((range, hint));
            }
        }
        let data = Advised(MemorySource::new(vec![7, 8, 9]), Mutex::default());
        let clock = Manual::default();
        let timed = Timed::new(&data, &clock);
        assert_eq!(timed.as_slice(), Some(&[7_u8, 8, 9][..]));
        assert_eq!(timed.slice(1..3), Some(&[8_u8, 9][..]));
        assert_eq!(timed.slice(0..0), Some(&[][..]));
        timed.advise(1..2, AccessHint::Sequential);
        assert_eq!(*data.1.lock().unwrap(), [(1..2, AccessHint::Sequential)]);
    }
}
