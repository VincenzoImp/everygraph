// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The integration tests of `everygraph-engine`, one module a file, in one binary
//! (CONTRIBUTING.md, "Tests").

mod hints;
mod run;
#[path = "../schema/mod.rs"]
#[allow(clippy::disallowed_methods, reason = "test code reads the schemas")]
mod schema;
