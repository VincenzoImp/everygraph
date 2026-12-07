// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-ingest`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").

mod build;
mod build_columns;
mod corpus;
mod crash;
mod faults;
mod graph;
mod native;
mod parquet;
mod read_back;
mod resume;
mod retention;
#[path = "../support/mod.rs"]
mod support;
mod text;
