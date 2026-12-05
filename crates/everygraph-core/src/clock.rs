// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Clock`]: the time of a call, which the layers that cannot read a clock (this crate,
//! the kernels, the engine: they build for wasm32) are given by their caller.
//! `everygraph_io::CallClock` is the native implementation.

/// The clock of one call: the wall time since the call began, and the processor time of
/// the thread that reads it. A run measures its rates with it (`docs/ux-contract.md`
/// P-20); without one it measures none.
pub trait Clock: Sync {
    /// Nanoseconds since the call began; never less than an earlier reading on any
    /// thread.
    fn now_ns(&self) -> u64;

    /// Nanoseconds of processor time, user and system, the calling thread has used,
    /// counted from any fixed point; `None` where the platform does not say. A run sums
    /// it over the threads of its own pool ([`crate::par::sum_over_threads`]), so that
    /// other work in the process is not counted.
    fn thread_cpu_ns(&self) -> Option<u64>;
}

impl<C: Clock + ?Sized> Clock for &C {
    fn now_ns(&self) -> u64 {
        (**self).now_ns()
    }

    fn thread_cpu_ns(&self) -> Option<u64> {
        (**self).thread_cpu_ns()
    }
}
