// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The fuzz targets of `everygraph-format` and the readers that build on it. Each module
//! is one target; `fuzz_targets/` holds the libFuzzer binaries and `examples/replay.rs`
//! the replay outside libFuzzer (CONTRIBUTING.md, "Fuzzing").

pub mod adjacency;
pub mod columns;
pub mod container;
pub mod egmap;
pub mod hierarchy;

/// Every target of the package.
pub const TARGETS: [everygraph_fuzz_harness::Target; 5] = [
    adjacency::TARGET,
    container::TARGET,
    columns::TARGET,
    hierarchy::TARGET,
    egmap::TARGET,
];
