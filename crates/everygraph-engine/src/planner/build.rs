// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of a build (ADR 0031, step 1; `docs/ux-contract.md` § 3): a text edge list
//! to a graph, planned through the same stages and holders as every call. The holders are
//! the build's own (`everygraph_ingest::build::needs`), from a sample of the input: their
//! basis is `sampled`. The per-node state and the identifier dictionary have no bound
//! before the input is read, so a build is never [bounded](BuildPlan::bounded): a build
//! whose least does not fit is refused before any work, and an admitted build takes its
//! whole budget, which its elastic holders (the dictionary, the items) use.

use std::num::NonZeroUsize;
use std::sync::Arc;

use everygraph_core::{Budget, PROCESS_RESERVE};
use everygraph_format::adjacency::record_bound;
use everygraph_ingest::build::{self, BuildNeed, BuildOptions, Sample};

use super::document::{budget_way, largest_parts, size, threads as in_threads, too_much, typed};
use super::{Holder, Machine, Origin, Refusal, Request, Shortfall, Stage, Way, When, total};

/// The name of a build: its plan's `operation` and its refusal's `step`.
const INGEST: &str = "ingest";

/// What a build reads, as the planner sees it.
#[derive(Clone, Debug)]
pub struct BuildInput {
    /// The sample of the input.
    pub sample: Sample,
    /// The build's options; the planner chooses their threads.
    pub options: BuildOptions,
    /// How the Python call of the build starts, before the budget's keyword:
    /// `eg.read("edges.csv", `.
    pub python: String,
}

/// The plan of a build ([`build()`]).
#[derive(Clone, Debug)]
pub struct BuildPlan {
    input: BuildInput,
    machine: Machine,
    /// What was asked: admission plans again from it.
    request: Request,
    budget: u64,
    budget_from: Origin,
    threads: NonZeroUsize,
    stages: Vec<Stage>,
    working: u64,
    entries: u64,
    refusal: Option<Refusal>,
}

/// Plans the build of `input` (module documentation) on the threads asked, or the
/// physical cores. A plan whose least does not fit is refused, naming that least and the
/// least on one thread (P-14). It keeps its threads: before its cut the least is not a
/// budget that is known to work, so fewer threads are chosen only once the cut decides
/// the build (`f1-08-cli-planner`); the refusal offers them.
///
/// # Errors
///
/// A usage error (P-16) when the budget asked for is more than the machine's memory in
/// all: it is never lowered.
pub fn build(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
) -> Result<BuildPlan, Box<Refusal>> {
    let first = request
        .force
        .threads
        .unwrap_or_else(|| request.threads.map_or(machine.cores, |(cap, _)| cap));
    let budget = match (request.memory, machine.memory) {
        (Some((bytes, _)), Some(m)) if bytes > m.total() => {
            let prefix = &input.python;
            return Err(Box::new(too_much(INGEST, prefix, bytes, &m, first.get())));
        }
        (Some((bytes, _)), _) => bytes,
        (None, Some(m)) => m.default_budget(first.get()),
        // Where the system reports no memory figure, the default is the least the build
        // needs on its threads. The command line asks for its own default there until
        // the cut decides the build (`f1-08-cli-planner`).
        (None, None) => least(input, machine, request, first).peak_bytes(),
    };
    let budget = request.room.map_or(budget, |room| budget.min(room));
    let mut plan = choose(input, machine, request, budget, first);
    if plan.peak_bytes() > budget {
        let all = least(input, machine, request, first);
        let one = least(input, machine, request, NonZeroUsize::MIN);
        plan.refusal = Some(refusal(&plan, &all, &one));
    }
    Ok(plan)
}

/// The plan of `input` on `threads` threads at the least it needs: its holders at the
/// least budget, at which those that the build takes from what the budget leaves (the
/// mapped rows) are held only if that budget leaves room for them.
fn least(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    threads: NonZeroUsize,
) -> BuildPlan {
    let mut plan = choose(input, machine, request, 0, threads);
    // A holder taken at one budget is taken at every larger one: two rounds settle.
    for _ in 0..2 {
        let again = choose(input, machine, request, plan.peak_bytes(), threads);
        if again.peak_bytes() == plan.peak_bytes() {
            break;
        }
        plan = again;
    }
    let budget = plan.peak_bytes();
    BuildPlan { budget, ..plan }
}

/// The plan of `input` on `threads` threads within `budget`, before the refusal.
fn choose(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
) -> BuildPlan {
    let mut options = input.options;
    options.threads = threads;
    let ledger = everygraph_core::ledger_within(budget, threads.get(), 0);
    let needs = build::needs(&input.sample, &options, ledger);
    let stages = needs
        .stages
        .iter()
        .map(|s| {
            let mut holders: Vec<Holder> = s.needs.iter().map(holder).collect();
            let rounding = machine.pages.most(s.arrays);
            holders.push(Holder::exact("page rounding", rounding));
            // A build maps no graph file.
            Stage::new(s.name, holders, threads.get(), 0)
        })
        .collect();
    BuildPlan {
        input: BuildInput {
            options,
            ..input.clone()
        },
        machine: *machine,
        request: request.clone(),
        budget,
        budget_from: request.memory.map_or(Origin::Default, |(_, from)| from),
        threads,
        stages,
        working: needs.working_bytes,
        entries: needs.entries,
        refusal: None,
    }
}

/// The planner's holder of what the build declares. A holder of no bound that is not
/// elastic grows with the nodes alone.
fn holder(n: &BuildNeed) -> Holder {
    Holder {
        name: n.name,
        least: n.least,
        most: n.most,
        elastic: n.elastic,
        reclaimable: n.elastic,
        counted: false,
        each: None,
        per_node: n.most.is_none() && !n.elastic,
    }
}

/// P-13: `plan` does not fit its budget; `full` and `one` are the same build at its least
/// on its threads and on one thread. A build has no bound before its input is read: the
/// ways forward are the least it needs on one thread, with `--threads 1`, and on all its
/// threads when the two round apart (P-14).
fn refusal(plan: &BuildPlan, full: &BuildPlan, one: &BuildPlan) -> Refusal {
    let machine = plan.machine.memory.map(|m| m.total());
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    let (all, least) = (full.peak_bytes(), one.peak_bytes());
    let prefix = &plan.input.python;
    let note = "the per-node state needs more, by the input";
    let mut ways = Vec::new();
    if !fits_machine(least) {
        let at_least = format!("a machine with at least {} of memory", typed(least));
        ways.push(Way {
            command: at_least.clone(),
            python: at_least,
            note: String::new(),
            needs_bytes: Some(least),
        });
    } else if one.threads == plan.threads || (least > plan.budget && typed(least) == typed(all)) {
        let threads = in_threads(plan.threads.get());
        ways.push(budget_way(
            prefix,
            all,
            &format!("the least it needs ({threads}); {note}"),
        ));
    } else {
        // The build keeps the threads asked: one thread is a way of its own.
        ways.push(if least <= plan.budget {
            Way {
                command: "--threads 1".to_owned(),
                python: format!("{prefix}threads=1)"),
                note: format!("the least it needs on 1 thread is {}; {note}", size(least)),
                needs_bytes: Some(least),
            }
        } else {
            let typed = typed(least);
            Way {
                command: format!("--memory {typed} --threads 1"),
                python: format!("{prefix}memory=\"{typed}\", threads=1)"),
                note: format!("the least it needs (1 thread); {note}"),
                needs_bytes: Some(least),
            }
        });
        if fits_machine(all) {
            let threads = in_threads(plan.threads.get());
            ways.push(budget_way(
                prefix,
                all,
                &format!("the least for all {threads}"),
            ));
        }
    }
    let parts = full
        .stages
        .iter()
        .find(|s| s.bytes == all)
        .map_or_else(String::new, |s| largest_parts(s, all, true));
    let words = format!(
        "needs {} on {}: {parts}",
        size(all),
        in_threads(plan.threads.get())
    );
    let mut why = format!("{INGEST} {words}.");
    let beyond_machine = !fits_machine(least);
    match machine {
        Some(m) if beyond_machine => why.push_str(&format!(
            " The budget is {}, and this machine has {} of memory in all, so no budget \
             on it is enough.",
            size(plan.budget),
            size(m)
        )),
        _ => why.push_str(&format!(" The budget is {}.", size(plan.budget))),
    }
    Refusal {
        error: "InsufficientBudget",
        operation: INGEST,
        message: "Not enough memory for this step.".to_owned(),
        why,
        shortfall: Some(Shortfall {
            needs_bytes: all,
            needs: words,
            on_disk: false,
            budget_bytes: plan.budget,
            smallest_budget_bytes: None,
            beyond_machine,
            nodes: 0,
            bytes_each: 0,
        }),
        machine_memory_bytes: machine,
        ways_forward: ways,
        when: When::Before,
    }
}

impl BuildPlan {
    /// Whether it is admitted.
    #[must_use]
    pub fn fits(&self) -> bool {
        self.refusal.is_none()
    }

    /// Why not, when it does not fit.
    #[must_use]
    pub fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// The memory budget in bytes.
    #[must_use]
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// Where the budget came from.
    #[must_use]
    pub fn budget_from(&self) -> Origin {
        self.budget_from
    }

    /// The threads to build on.
    #[must_use]
    pub fn threads(&self) -> NonZeroUsize {
        self.threads
    }

    /// The build's options, on the plan's threads.
    #[must_use]
    pub fn options(&self) -> &BuildOptions {
        &self.input.options
    }

    /// The stages of the build in order, each with its holders.
    #[must_use]
    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }

    /// The least the build needs: its largest stage as the plan counts it, each elastic
    /// holder and each holder of no bound at its least.
    #[must_use]
    pub fn peak_bytes(&self) -> u64 {
        self.stages.iter().map(|s| s.bytes).max().unwrap_or(0)
    }

    /// Whether the build has a bound before its input is read: never, since its
    /// per-node state and its dictionary have none.
    #[must_use]
    pub fn bounded(&self) -> bool {
        self.stages.iter().all(|s| s.most().is_some())
    }

    /// The bytes the build sorts: the most of its items.
    #[must_use]
    pub fn working_bytes(&self) -> u64 {
        self.working
    }

    /// The items it holds in memory: what the budget leaves beside the other holders of
    /// the stage that sorts them, by the build's rule
    /// ([`everygraph_ingest::build::resident_bytes`]).
    fn resident(&self) -> u64 {
        let ledger = everygraph_core::ledger_within(self.budget, self.threads.get(), 0);
        let others = self
            .stages
            .iter()
            .filter(|s| s.holders.iter().any(|h| h.name == build::ITEMS))
            .map(|s| {
                // The memory outside the ledger is the last holder.
                s.holders.split_last().map_or(0, |(_, ledger)| {
                    total(
                        ledger
                            .iter()
                            .filter(|h| h.name != build::ITEMS)
                            .map(Holder::planned),
                    )
                })
            })
            .max()
            .unwrap_or(0);
        build::resident_bytes(ledger.saturating_sub(others))
    }

    /// Whether every item is held in memory: nothing is written but the output.
    #[must_use]
    pub fn in_memory(&self) -> bool {
        self.working <= self.resident()
    }

    /// The most the build reaches: its least, with the items it holds in memory, and at
    /// most the budget.
    #[must_use]
    pub fn reach_bytes(&self) -> u64 {
        let held = self.working.min(self.resident());
        self.peak_bytes().saturating_add(held).min(self.budget)
    }

    /// The items it spills to scratch files.
    #[must_use]
    pub fn scratch_bytes(&self) -> u64 {
        self.working.saturating_sub(self.resident())
    }

    /// The adjacency entries the build writes, as the sample gives them.
    #[must_use]
    pub fn entries(&self) -> u64 {
        self.entries
    }

    /// The most the lists' records of the graph take (`record_bound`): a bound of the
    /// output from the entries the sample gives.
    #[must_use]
    pub fn output_bytes(&self) -> u64 {
        record_bound(self.entries)
    }

    /// Admits the build into `root`, the process's ledger, which already holds the
    /// process's part of the reserve: reserves at once the whole budget less that part,
    /// which the build's elastic holders use. A budget the caller asked for above the
    /// ledger's limit raises the limit first (P-17). When the ledger does not have the
    /// claim, another graph or call took it since the plan was made: the build is planned
    /// again in what the ledger had left, and that plan is admitted, or is refused.
    ///
    /// # Errors
    ///
    /// The plan that is refused, before any work: this plan, or the plan of the same
    /// build in what the ledger has left.
    ///
    /// # Panics
    ///
    /// Never: a budget above the machine was refused when this plan was made, and the
    /// plan made again asks for no more.
    pub fn admit(&self, root: &Arc<Budget>) -> Result<(Self, Arc<Budget>), Box<Self>> {
        let mut plan = self.clone();
        // Each round plans in strictly less than the round before.
        loop {
            if plan.refusal.is_some() {
                return Err(Box::new(plan));
            }
            if let Some((asked, _)) = plan.request.memory {
                root.raise_to(asked);
            }
            let limit = everygraph_core::ledger_within(plan.budget, plan.threads.get(), 0);
            let claim = plan.budget.saturating_sub(PROCESS_RESERVE);
            match Budget::within(root, limit, claim) {
                Ok(budget) => return Ok((plan, Arc::new(budget))),
                Err(refused) => {
                    let room = refused.available.saturating_add(PROCESS_RESERVE);
                    let was = plan.request.room.unwrap_or(plan.budget);
                    let request = Request {
                        elsewhere: plan
                            .request
                            .elsewhere
                            .saturating_add(was.saturating_sub(room)),
                        room: Some(room.min(plan.budget.saturating_sub(1))),
                        ..plan.request.clone()
                    };
                    plan = build(&plan.input, &plan.machine, &request)
                        .expect("a budget this plan already had");
                }
            }
        }
    }
}
