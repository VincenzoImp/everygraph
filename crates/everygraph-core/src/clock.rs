// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Clock`]: the time of a call, which the layers that cannot read a clock (this crate,
//! the kernels, the engine: they build for wasm32) are given by their caller.
//! `everygraph_io::ProcessClock` is the native implementation.

/// The clock of one call: the wall time since the call began, and the processor time of
/// the process. A run measures its rates with it (`docs/ux-contract.md` P-20); without
/// one it measures none.
pub trait Clock: Sync {
    /// Nanoseconds since the call began; never less than an earlier reading.
    fn now_ns(&self) -> u64;

    /// Nanoseconds of processor time the process has used on all its threads, counted
    /// from any fixed point; `None` where the platform does not say.
    fn cpu_ns(&self) -> Option<u64>;
}
