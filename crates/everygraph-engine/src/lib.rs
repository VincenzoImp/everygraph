// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The engine: whole-graph operations by name, and the planner that decides how each
//! runs. It sits above the crates of algorithms (`everygraph-kernels`, and
//! `everygraph-community` when its operations are dispatched here; ADR 0032), and the
//! command line and Python reach every operation through it.
//!
//! What lives here:
//!
//! - [`run`]: the whole-graph operations by name, as the command line and Python ask
//!   for them, and their results kept in the graph file.
//! - [`planner`]: how each of those operations runs within its memory budget (regime,
//!   decode tier, threads, access advice), its estimate, its refusal with the smallest
//!   budget, and the plan documents of `docs/ux-contract.md` § 3 (#45). The cost of each
//!   kernel is read from the kernel's own reservations, which change with it. It reads
//!   no file and starts no thread: the caller probes the machine
//!   (`everygraph_io::physical_cores`, `storage`, `ProcMemoryProbe`).
//!
//! The crate builds for wasm32, under the portability lists of the core and the
//! allocation rule (`clippy.toml`), as the kernels do.

// `forbid`: the portability and allocation lists in `clippy.toml` cannot be allowed
// away.
#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

pub mod planner;
pub mod run;
