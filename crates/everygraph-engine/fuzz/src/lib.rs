// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The fuzz target of `everygraph-engine`'s planner on statistics that lie.
//! `fuzz_targets/` holds the libFuzzer binary and `examples/replay.rs` the replay outside
//! libFuzzer (CONTRIBUTING.md, "Fuzzing").

#![allow(
    clippy::disallowed_methods,
    reason = "the engine's allocation list is for the product: a target builds the small graph of its input on the heap"
)]

pub mod stats;

/// Every target of the package.
pub const TARGETS: [everygraph_fuzz_harness::Target; 1] = [stats::TARGET];
