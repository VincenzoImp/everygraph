// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the machine has (`docs/ux-contract.md` P-2), the memory budget an operation
//! gets from it (P-11, P-16), and the accountant that holds the operation to it.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;

use everygraph_core::{Budget, Memory, MemoryProbe, SystemMemory};
use everygraph_host::budget;
use everygraph_host::message::{self, Reserve, default_zero};
use everygraph_io::SystemMemoryProbe;

use crate::args::{Common, Given};
use crate::failure::{self, Failure};

/// The budget when the system reports no memory figure, for the commands that do not plan
/// through the engine yet, `info`, `export` and `verify`, and for `ingest`, whose least
/// before its cut is not a budget it is known to work in (`f1-08-cli-planner`).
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
    /// `threads`, the threads the command runs on (P-11,
    /// `SystemMemory::default_budget`).
    ///
    /// # Errors
    ///
    /// A budget above the machine's memory in all is a usage error (P-16).
    pub(crate) fn budget(&self, common: &Common, threads: NonZeroUsize) -> Result<u64, Failure> {
        let threads = threads.get();
        within(common.memory.as_ref(), self.memory.as_ref(), threads)?;
        let given = common.memory.as_ref().map(|g| g.bytes);
        Ok(
            budget::given_or_default(given, self.memory.as_ref(), threads)
                .unwrap_or(UNKNOWN_FREE_BUDGET),
        )
    }

    /// The budget of `common` and the accountant of a command under it on `threads`
    /// threads, with the file at `path` mapped ([`memory`]).
    ///
    /// # Errors
    ///
    /// As [`Machine::budget`]. A budget below the reserve of the command leaves its
    /// ledger nothing: it is refused first with that reserve, a lower bound, as `run`
    /// refuses a budget below the process's part (`message::below_reserve`; E11 of
    /// `design/preview/explain.md`).
    pub(crate) fn accountant(
        &self,
        common: &Common,
        threads: NonZeroUsize,
        path: &Path,
    ) -> Result<(u64, Memory), Failure> {
        let budget = self.budget(common, threads)?;
        let mapped = file_bytes(path);
        let reserve = |threads| everygraph_core::reserve(threads, mapped, 0);
        let needs = reserve(threads.get());
        if budget < needs {
            let default = (common.memory.is_none())
                .then_some(self.memory)
                .flatten()
                .and_then(|m| default_zero(&m, threads.get()));
            let refused = message::below_reserve(&Reserve {
                needs,
                on_one: reserve(1),
                threads: threads.get(),
                budget,
                machine: self.total(),
                default: default.as_deref(),
            });
            return Err(Failure::of(refused, failure::NO_MEMORY).on_existing_file());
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
        let (four, one) = (NonZeroUsize::new(4).unwrap(), NonZeroUsize::MIN);
        let default = machine.budget(&Common::default(), four).unwrap();
        assert_eq!(default, memory.default_budget(4));
        assert_eq!(default, (20 << 30) - everygraph_core::reserve(4, 0, 0));
        let on_one = machine.budget(&Common::default(), one).unwrap();
        assert_eq!(on_one, memory.default_budget(1));
        let given = |bytes: u64| Common {
            memory: Some(crate::args::Given {
                bytes,
                text: "x".to_owned(),
                origin: everygraph_engine::planner::Origin::Argument,
            }),
            ..Common::default()
        };
        assert_eq!(machine.budget(&given(30 << 30), four).unwrap(), 30 << 30);
        let refused = machine.budget(&given(65 << 30), four).unwrap_err();
        let text = format!("{refused:?}");
        let now = crate::render::size(default);
        assert!(text.contains(&format!("the default: {now} now")), "{text}");
    }

    /// A machine of 16 cores, in a control group of `limit` bytes with all of it free.
    fn container(limit: u64) -> Machine {
        Machine {
            cores: 16,
            memory: Some(SystemMemory::new(
                64 << 30,
                60 << 30,
                Some(limit),
                Some(limit),
            )),
        }
    }

    /// The budget of a command at its default (ok), or the error document.
    fn at_default(machine: &Machine, threads: usize) -> Result<u64, serde_json::Value> {
        let threads = NonZeroUsize::new(threads).unwrap();
        let file = std::path::Path::new("no such file");
        let budgeted = machine.accountant(&Common::default(), threads, file);
        budgeted.map(|(budget, _)| budget).map_err(|f| f.document())
    }

    /// A command on one thread (`info`, `verify`, an `ingest` that is up to date) takes
    /// its default on one thread, not on the machine's cores: in a container of 45 MiB
    /// it has 28 MB, where the default on 16 threads is 0. Where less is free than the
    /// reserve of one thread, the refusal says why the default is 0 (E11), and names no
    /// smallest budget: the command does not plan, the reserve is a lower bound.
    #[test]
    fn a_command_on_one_thread_takes_its_default_on_one_thread() {
        let mib = 1_u64 << 20;
        let one = everygraph_core::reserve(1, 0, 0);
        let roomy = container(45 * mib);
        assert_eq!(roomy.memory.unwrap().default_budget(16), 0);
        assert_eq!(at_default(&roomy, 1), Ok(45 * mib - one));
        let tight = container(16 * mib);
        let refused = at_default(&tight, 1).unwrap_err();
        assert_eq!(
            refused["why"],
            "Everygraph needs 18.9 MB for the process's reserve on 1 thread. The default budget \
             is 0 B: the 17 MB free now is less than the process's reserve."
        );
        assert!(refused["smallest_budget_bytes"].is_null(), "{refused}");
        assert_eq!(refused["needs_bytes"], one);
        // A budget that is given, below the reserve: the words of the process's reserve.
        let given = Common {
            memory: Some(crate::args::Given {
                bytes: 17_000_000,
                text: "17MB".to_owned(),
                origin: everygraph_engine::planner::Origin::Environment,
            }),
            ..Common::default()
        };
        let file = std::path::Path::new("no such file");
        let refused = roomy
            .accountant(&given, NonZeroUsize::MIN, file)
            .err()
            .unwrap()
            .document();
        let why = refused["why"].as_str().unwrap();
        assert!(why.starts_with("Everygraph needs 18.9 MB for the process itself.\nIt is"));
        assert!(refused["smallest_budget_bytes"].is_null(), "{refused}");
        let way = &refused["ways_forward"][0];
        assert_eq!(way["command"], "--memory 19MB");
        assert_eq!(way["note"], "at least this; the whole run may need more");
        assert_eq!(way["needs_bytes"], one);
    }

    /// A command on several threads (`export`) whose budget does not hold their reserve
    /// says the reserve with its threads, never as the process's own, and offers one
    /// thread first: with its budget where the budget given is below the reserve of one
    /// thread, alone where it holds it; then the budget for all its threads, where the
    /// machine has it. A machine below the reserve of one thread is told so.
    #[test]
    fn a_command_on_several_threads_says_their_reserve_and_offers_one_thread() {
        let mib = 1_u64 << 20;
        let (one, all) = (
            everygraph_core::reserve(1, 0, 0),
            everygraph_core::reserve(16, 0, 0),
        );
        let ways = |refused: &serde_json::Value| -> Vec<(String, String, u64)> {
            let ways = refused["ways_forward"].as_array().unwrap().iter();
            ways.map(|w| {
                let text = |key: &str| w[key].as_str().unwrap().to_owned();
                (
                    text("command"),
                    text("note"),
                    w["needs_bytes"].as_u64().unwrap_or(0),
                )
            })
            .collect()
        };
        let at_least = "at least this; the whole run may need more".to_owned();
        // 60 MiB: the default is not 0, and holds one thread's reserve only with more.
        let refused = at_default(&container(60 * mib), 16).unwrap_err();
        assert_eq!(
            refused["why"],
            "Everygraph needs 50.3 MB for the process's reserve on 16 threads. The budget is \
             12.6 MB."
        );
        assert!(
            !refused.to_string().contains("the process itself.\\n"),
            "{refused}"
        );
        assert!(refused["smallest_budget_bytes"].is_null(), "{refused}");
        assert_eq!(
            ways(&refused),
            [
                (
                    "--memory 19MB --threads 1".to_owned(),
                    at_least.clone(),
                    one
                ),
                ("--memory 51MB".to_owned(), at_least.clone(), all)
            ]
        );
        // 30 MiB: the default is 0; the machine has the reserve of one thread only.
        let refused = at_default(&container(30 * mib), 16).unwrap_err();
        assert_eq!(
            refused["why"],
            "Everygraph needs 50.3 MB for the process's reserve on 16 threads. The default \
             budget is 0 B: the 31 MB free now is less than the process's reserve."
        );
        assert_eq!(
            ways(&refused),
            [(
                "--memory 19MB --threads 1".to_owned(),
                at_least.clone(),
                one
            )]
        );
        // A budget given that holds one thread: one thread alone is the way.
        let given = Common {
            memory: Some(crate::args::Given {
                bytes: 30_000_000,
                text: "30MB".to_owned(),
                origin: everygraph_engine::planner::Origin::Argument,
            }),
            ..Common::default()
        };
        let sixteen = NonZeroUsize::new(16).unwrap();
        let file = std::path::Path::new("no such file");
        let refused = container(200 * mib)
            .accountant(&given, sixteen, file)
            .err()
            .unwrap()
            .document();
        let alone = "the least it needs on 1 thread is 18.9 MB".to_owned();
        assert_eq!(
            ways(&refused),
            [
                ("--threads 1".to_owned(), alone, one),
                ("--memory 100MB".to_owned(), at_least, all)
            ]
        );
        // Below the reserve of one thread, the machine it needs.
        let refused = at_default(&container(17 * mib), 16).unwrap_err();
        assert_eq!(
            ways(&refused),
            [(
                "a machine with at least 100 MB of memory".to_owned(),
                String::new(),
                0
            )]
        );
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
