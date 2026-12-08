// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The memory budget of a process, a command or a build where the user gave none
//! (`docs/ux-contract.md` P-11): the default from the machine's figures, and what stands
//! in for it where the system reports none. A call that the engine plans with no budget
//! asked takes the planner's own default (`planner::plan`, `planner::build`).

use everygraph_core::SystemMemory;

/// The limit of a ledger that has none: the process's, where the system reports no
/// memory figure and the user gave no budget. No sum of budgets can then be checked
/// against the machine, so each call takes the smallest budget that fits its plan
/// (P-11).
pub const NO_LIMIT: u64 = u64::MAX;

/// The budget where the system reports no memory figure, for the commands that do not
/// plan through the engine yet, `info`, `export` and `verify`, and for `ingest`, whose
/// least before its cut is not a budget it is known to work in (`f1-08-cli-planner`).
/// `run` plans, and its default is then the smallest budget that fits.
pub const UNKNOWN_FREE_BUDGET: u64 = 8_000_000_000;

/// The budget `given`, else the default on `threads` threads of a machine whose memory
/// is `memory` (`SystemMemory::default_budget`); `None` where neither is known.
#[must_use]
pub fn given_or_default(
    given: Option<u64>,
    memory: Option<&SystemMemory>,
    threads: usize,
) -> Option<u64> {
    given.or_else(|| memory.map(|m| m.default_budget(threads)))
}
