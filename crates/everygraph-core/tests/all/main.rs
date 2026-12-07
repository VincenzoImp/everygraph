// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-core`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").

#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

mod budget;
mod byte_source;
mod exact_sum;
mod numerics_golden;
mod seg_vec;
#[path = "../support/mod.rs"]
mod support;
mod system_memory;
mod values;
