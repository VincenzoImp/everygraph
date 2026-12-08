// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-io`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").
#![allow(
    clippy::disallowed_methods,
    reason = "test code sizes its buffers directly"
)]

#[path = "../support/bytes.rs"]
mod bytes;
#[path = "../support/scratch.rs"]
mod scratch;

mod conformance;
mod container;
mod enospc;
mod faults;
mod file_range;
mod give_back;
mod machine;
mod memory_query;
mod mmap_read_ahead;
mod table;
