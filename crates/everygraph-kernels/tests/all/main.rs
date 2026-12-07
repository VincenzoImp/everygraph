// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-kernels`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").

mod degrees;
mod hubs;
mod kernels;
mod metamorphic;
mod operation;
mod registry;
mod result;
mod scc;
mod stream;
#[path = "../support/mod.rs"]
mod support;
mod triangles;
