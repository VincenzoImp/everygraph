// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The fuzz targets of `everygraph-ingest`'s text and Parquet readers. `fuzz_targets/` holds the
//! libFuzzer binary and `examples/replay.rs` the replay outside libFuzzer
//! (CONTRIBUTING.md, "Fuzzing").

pub mod parquet;
pub mod text;

/// Every target of the package.
pub const TARGETS: [everygraph_fuzz_harness::Target; 2] = [text::TARGET, parquet::TARGET];
