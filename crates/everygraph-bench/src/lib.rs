// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The library half of `everygraph-bench`: the dataset registry and fetcher
//! ([`datasets`], issue #5), the benchmark harness ([`harness`], issue #4) and the
//! validation matrix ([`matrix`], issue #426), and the raw CSR inputs of the reference
//! tools ([`export`]). Other
//! tools (the correctness oracle of issue #6) find datasets by name through
//! [`datasets`].

#![forbid(unsafe_code)]

pub mod datasets;
pub mod export;
pub mod harness;
pub mod matrix;
