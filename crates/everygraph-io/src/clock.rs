// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`CallClock`]: the native [`Clock`] of a call; [`now_ns`]: the wall time a file
//! records.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use everygraph_core::Clock;

/// The clock of a call, started when it is made: the wall time since then by
/// [`Instant`], and the calling thread's processor time (`CLOCK_THREAD_CPUTIME_ID` on
/// Unix, `GetThreadTimes` on Windows; Windows counts it in ticks of about 15.6 ms).
#[derive(Clone, Copy, Debug)]
pub struct CallClock {
    start: Instant,
}

impl CallClock {
    /// A clock whose time starts now.
    #[must_use]
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    /// Runs `f` with its wall time left out of the clock's: the readings after it are
    /// as if `f` had taken no time. For what the caller does on its own behalf, such as
    /// a call of the user's progress function.
    pub fn leave_out<R>(&mut self, f: impl FnOnce() -> R) -> R {
        let before = Instant::now();
        let out = f();
        // `start` is not after `before`, so it stays in the past.
        self.start += before.elapsed();
        out
    }
}

impl Clock for CallClock {
    fn now_ns(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    fn thread_cpu_ns(&self) -> Option<u64> {
        crate::sys::thread_cpu_ns()
    }
}

/// Nanoseconds since 1970-01-01 UTC, as a provenance or a job's manifest records them;
/// `None` before 1970 or after 2262.
#[must_use]
pub fn now_ns() -> Option<i64> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since.as_nanos()).ok()
}
