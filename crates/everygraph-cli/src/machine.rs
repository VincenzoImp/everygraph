// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the machine has (`docs/ux-contract.md` P-2), the memory budget an operation
//! gets from it (P-11, P-16), and the accountant that holds the operation to it.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryProbe, PROCESS_ITSELF, SystemMemory,
};
use everygraph_host::message::default_zero;
use everygraph_io::SystemMemoryProbe;

use crate::args::{Common, Given};
use crate::failure::{self, Failure};

/// The budget when the system reports no memory figure, for the commands that do not
/// plan through the engine yet, `info`, `export` and `verify`, and for `ingest`, whose
/// least before its cut is not a budget it is known to work in (`f1-08-cli-planner`).
/// `run` plans, and its default is then the smallest budget that fits.
pub(crate) const UNKNOWN_FREE_BUDGET: u64 = 8_000_000_000;

/// The accountant of an operation under a budget of `bytes` on `threads` threads, with
/// files of `mapped` bytes mapped: the budget less the reserve (`docs/ux-contract.md`
/// P-21), so that the process stays within the budget, not only the ledger.
fn memory(bytes: u64, threads: NonZeroUsize, mapped: u64) -> Memory {
    let ledger = everygraph_core::ledger_within(bytes, threads.get(), mapped);
    Memory::from(Arc::new(
        Budget::new(ledger).with_pages(everygraph_io::PAGES),
    ))
}

/// What a step of a command may not pass: its budget, and the machine's memory in all,
/// if known. A refusal names the first, and offers no budget above the second (P-16).
pub(crate) type Limits = (u64, Option<u64>);

/// Bytes of the file at `path`, as a map of it would hold; 0 when it cannot be read.
pub(crate) fn file_bytes(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

/// What the machine has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Machine {
    pub(crate) cores: usize,
    pub(crate) memory: Option<SystemMemory>,
}

impl From<&everygraph_engine::planner::Machine> for Machine {
    fn from(m: &everygraph_engine::planner::Machine) -> Self {
        Self {
            cores: m.cores.get(),
            memory: m.memory,
        }
    }
}

impl Machine {
    pub(crate) fn probe() -> Self {
        Self {
            cores: everygraph_io::physical_cores().get(),
            memory: SystemMemoryProbe::new().probe().ok(),
        }
    }

    /// The memory in all, if known.
    pub(crate) fn total(&self) -> Option<u64> {
        self.memory.map(|m| m.total())
    }

    /// The budget of `common`: `--memory` or `EVERYGRAPH_MEMORY`, else the default on
    /// the command's threads (P-11, `SystemMemory::default_budget`).
    ///
    /// # Errors
    ///
    /// A budget above the machine's memory in all is a usage error (P-16).
    pub(crate) fn budget(&self, common: &Common) -> Result<u64, Failure> {
        let threads = self.threads(common).get();
        within(common.memory.as_ref(), self.memory.as_ref(), threads)?;
        Ok(match (&common.memory, self.memory) {
            (Some(given), _) => given.bytes,
            (None, memory) => memory.map_or(UNKNOWN_FREE_BUDGET, |m| m.default_budget(threads)),
        })
    }

    /// The budget of `common` and the accountant of a command under it on `threads`
    /// threads, with the file at `path` mapped ([`memory`]).
    ///
    /// # Errors
    ///
    /// As [`Machine::budget`]. A budget below the reserve of the command leaves its
    /// ledger nothing: it is refused first with that reserve, the exact figure, as `run`
    /// refuses a budget below the process's part (E11 of `design/preview/explain.md`).
    pub(crate) fn accountant(
        &self,
        common: &Common,
        threads: NonZeroUsize,
        path: &Path,
    ) -> Result<(u64, Memory), Failure> {
        let budget = self.budget(common)?;
        let mapped = file_bytes(path);
        let reserve = everygraph_core::reserve(threads.get(), mapped, 0);
        if budget < reserve {
            let refused = InsufficientBudget::new(PROCESS_ITSELF, reserve, budget);
            let default = (common.memory.is_none())
                .then_some(self.memory)
                .flatten()
                .and_then(|m| default_zero(&m, threads.get()));
            let failure = failure::process(budget, self.total(), &refused, default.as_deref());
            return Err(failure.on_existing_file());
        }
        Ok((budget, memory(budget, threads, mapped)))
    }

    /// The threads of `common`: `--threads`, or one per physical core (A5 of
    /// `design/preview/choices.md`).
    pub(crate) fn threads(&self, common: &Common) -> NonZeroUsize {
        common
            .threads
            .unwrap_or(NonZeroUsize::new(self.cores).unwrap_or(NonZeroUsize::MIN))
    }
}

/// A budget `given` larger than the machine, which states `memory`, is a usage error
/// before any plan (P-16), with the default on `threads` threads among its ways.
///
/// # Errors
///
/// That usage error.
pub(crate) fn within(
    given: Option<&Given>,
    memory: Option<&SystemMemory>,
    threads: usize,
) -> Result<(), Failure> {
    match (given, memory) {
        (Some(given), Some(memory)) if given.bytes > memory.total() => {
            let message = everygraph_host::message::budget_above_machine(
                &given.typed(),
                given.bytes,
                memory.total(),
                memory.available(),
                memory.default_budget(threads),
            );
            Err(Failure::of(message, failure::USAGE))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use everygraph_core::SystemMemory;

    use super::Machine;
    use crate::args::Common;

    #[test]
    fn the_default_threads_are_the_physical_cores() {
        let machine = Machine {
            cores: 4,
            memory: None,
        };
        assert_eq!(machine.threads(&Common::default()).get(), 4);
        let given = Common {
            threads: NonZeroUsize::new(3),
            ..Common::default()
        };
        assert_eq!(machine.threads(&given).get(), 3);
    }

    /// P-11 and P-16 on stubbed figures: the default follows them on the command's
    /// threads, `--memory` is taken as given, and one above the machine is refused with
    /// the default among the ways forward.
    #[test]
    fn the_default_budget_follows_the_figures_of_the_system() {
        let memory = SystemMemory::new(64 << 30, 20 << 30, None, None);
        let machine = Machine {
            cores: 4,
            memory: Some(memory),
        };
        let default = machine.budget(&Common::default()).unwrap();
        assert_eq!(default, memory.default_budget(4));
        assert_eq!(default, (20 << 30) - everygraph_core::reserve(4, 0, 0));
        let one = Common {
            threads: NonZeroUsize::new(1),
            ..Common::default()
        };
        assert_eq!(machine.budget(&one).unwrap(), memory.default_budget(1));
        let given = |bytes: u64| Common {
            memory: Some(crate::args::Given {
                bytes,
                text: "x".to_owned(),
                origin: everygraph_engine::planner::Origin::Argument,
            }),
            ..Common::default()
        };
        assert_eq!(machine.budget(&given(30 << 30)).unwrap(), 30 << 30);
        let refused = machine.budget(&given(65 << 30)).unwrap_err();
        let text = format!("{refused:?}");
        let now = crate::render::size(default);
        assert!(text.contains(&format!("the default: {now} now")), "{text}");
    }

    #[test]
    fn the_accountant_of_the_command_allocates_from_its_own_pages() {
        let pages = super::memory(1 << 30, NonZeroUsize::MIN, 0).pages();
        assert_eq!(pages.name(), everygraph_io::PAGES.name());
        assert!(std::ptr::addr_eq(
            pages.allocator(),
            everygraph_io::PAGES.allocator()
        ));
    }
}
