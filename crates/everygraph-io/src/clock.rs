// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`ProcessClock`]: the native [`Clock`] of a call.

use std::time::Instant;

use everygraph_core::Clock;

/// The clock of a call, started when it is made: the wall time since then by
/// [`Instant`], and the process's processor time (`CLOCK_PROCESS_CPUTIME_ID` on Unix,
/// `GetProcessTimes` on Windows).
#[derive(Clone, Copy, Debug)]
pub struct ProcessClock {
    start: Instant,
}

impl ProcessClock {
    /// A clock whose time starts now.
    #[must_use]
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for ProcessClock {
    fn now_ns(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    fn cpu_ns(&self) -> Option<u64> {
        crate::sys::process_cpu_ns()
    }
}
