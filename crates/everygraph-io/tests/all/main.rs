// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-io`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").

#[path = "../support/bytes.rs"]
mod bytes;
#[cfg(windows)]
#[path = "../support/job.rs"]
mod job;
#[path = "../support/scratch.rs"]
mod scratch;

mod commit_limit;
mod conformance;
mod container;
mod enospc;
mod file_range;
mod give_back;
mod job_memory_limit;
mod machine;
mod memory_query;
mod mmap_read_ahead;
mod table;
mod written;
