// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of a build (ADR 0031, step 1; `docs/ux-contract.md` § 3): a text edge list
//! to a graph, planned through the same stages and holders as every call. The holders are
//! the build's own (`everygraph_ingest::build::needs`), from a sample of the input: their
//! basis is `sampled`. The per-node state and the identifier dictionary have no bound
//! before the input is read, so a build is never [bounded](BuildPlan::bounded) before
//! it: it is refused before any work when what it holds until its cut does not fit, and
//! an admitted build takes its whole budget, which its elastic holders (the dictionary,
//! the items) use. Its cut is its checkpoint (P-22): there it has counted the input's
//! distinct identifiers and the items of each node, and it is planned again with them
//! ([`BuildPlan::counted`]): it goes on, its claim lowered to the plan of what it
//! counted, or it is refused there with the exact smallest budget ([`Checkpoint`]).

use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use everygraph_core::{Budget, InsufficientBudget, Memory, PROCESS_RESERVE};
use everygraph_format::adjacency::record_bound;
use everygraph_ingest::build::{
    self, BuildNeed, BuildNeeds, BuildOptions, Cut, MappedRows, Phase, Progress, Sample,
};

use super::document::{
    budget_way, largest_parts, size, threads as in_threads, to_f64, too_much, typed,
};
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
    /// The most of the stages the build holds until its cut.
    to_cut: u64,
    working: u64,
    entries: u64,
    /// What the build does at its cut with the rows it kept mapped.
    rows: MappedRows,
    refusal: Option<Refusal>,
}

/// Plans the build of `input` (module documentation) on the threads asked, or the
/// physical cores. A plan whose stages until the cut do not fit at their least is
/// refused, naming the least of the whole build and its least on one thread (P-14). It
/// keeps its threads: before its cut the least is not a budget that is known to work, so
/// fewer threads are chosen only once the cut decides the build (`f1-08-cli-planner`);
/// the refusal offers them.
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
    if plan.to_cut > budget {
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

/// The smallest budget in which `input` on `threads` threads is admitted before any work:
/// where what it holds until its cut fits.
fn admitted(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    threads: NonZeroUsize,
) -> u64 {
    let fits = |budget| choose(input, machine, request, budget, threads).to_cut <= budget;
    let (mut low, mut high) = (0, least(input, machine, request, threads).budget);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if fits(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}

/// The plan of `input` on `threads` threads within `budget`, before the refusal.
fn choose(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
) -> BuildPlan {
    let needs = |options: &BuildOptions, ledger| build::needs(&input.sample, options, ledger);
    planned(input, machine, request, budget, threads, &needs)
}

/// The plan of `input` on `threads` threads within `budget` with the holders `needs`
/// gives for its options and its ledger.
fn planned(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
    needs: &dyn Fn(&BuildOptions, u64) -> BuildNeeds,
) -> BuildPlan {
    let mut options = input.options;
    options.threads = threads;
    let ledger = everygraph_core::ledger_within(budget, threads.get(), 0);
    let needs = needs(&options, ledger);
    let stages: Vec<Stage> = needs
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
    let to_cut = stages
        .iter()
        .zip(&needs.stages)
        .filter(|(_, s)| s.before_cut)
        .map(|(stage, _)| stage.bytes)
        .max()
        .unwrap_or(0);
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
        to_cut,
        working: needs.working_bytes,
        entries: needs.entries,
        rows: MappedRows::Keep,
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

/// The smallest budget, above `refused`, at which `plan_at` gives a plan that fits: its
/// stages at that budget hold no more. About two times log2 of the range cuts. The cut
/// of a larger budget spills fewer rounds, and the rows the counting pass keeps are kept
/// only where they fit, so that once a budget fits every larger one does.
fn smallest(refused: u64, plan_at: &dyn Fn(u64) -> BuildPlan) -> BuildPlan {
    let fits = |plan: &BuildPlan| plan.peak_bytes() <= plan.budget;
    let mut high = plan_at(refused.saturating_add(1));
    while !fits(&high) {
        high = plan_at(high.peak_bytes().max(high.budget.saturating_add(1)));
    }
    let mut low = refused;
    while high.budget - low > 1 {
        let mid = plan_at(low + (high.budget - low) / 2);
        if fits(&mid) {
            high = mid;
        } else {
            low = mid.budget;
        }
    }
    high
}

/// P-22: `plan`, the build with what it counted at its cut on its threads, does not fit
/// its budget. `all` is the smallest budget at which it does, and `one` the same on one
/// thread. The ways forward follow those of a refusal before any work, with the words of
/// a checkpoint (P-14). The least on one thread is a budget that works but not the
/// smallest where it rests on the room the dictionary was built in. With an in-adjacency
/// to follow, whose transposition makes a cut of its own once the out-adjacency is
/// written, these are the least the out-adjacency needs: the refusal does not call them
/// exact, and names no smallest budget.
fn refused_at_cut(plan: &BuildPlan, all: &BuildPlan, one: &BuildPlan, exact: bool) -> Refusal {
    let machine = plan.machine.memory.map(|m| m.total());
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    let (smallest, least) = (all.budget, one.budget);
    let prefix = &plan.input.python;
    let works = "the smallest budget that works for this graph";
    let note = "the in-adjacency is counted once the out-adjacency is written";
    let threads = in_threads(plan.threads.get());
    let mut ways = Vec::new();
    if !fits_machine(least) {
        let at_least = format!("a machine with at least {} of memory", typed(least));
        ways.push(Way {
            command: at_least.clone(),
            python: at_least,
            note: String::new(),
            needs_bytes: Some(least),
        });
    } else if one.threads == plan.threads || typed(least) == typed(smallest) {
        let words = if exact {
            works.to_owned()
        } else {
            format!("the least it needs ({threads}); {note}")
        };
        ways.push(budget_way(prefix, smallest, &words));
    } else {
        // The dictionary's working set is known only in the room it was built in: where
        // the least on one thread rests on it, that least is a budget that works, not
        // the smallest.
        let first = one.stages.first().map_or(0, |s| s.bytes);
        let room = first == least && one.stages.iter().skip(1).all(|s| s.bytes < least);
        ways.push(if least <= plan.budget {
            let words = match (exact, room) {
                (false, _) => format!("the least it needs on 1 thread is {}; {note}", size(least)),
                (true, false) => format!("{works} on 1 thread is {}", size(least)),
                (true, true) => format!("on 1 thread it works in {}", size(least)),
            };
            Way {
                command: "--threads 1".to_owned(),
                python: format!("{prefix}threads=1)"),
                note: words,
                needs_bytes: Some(least),
            }
        } else {
            let typed = typed(least);
            let words = match (exact, room) {
                (false, _) => format!("the least it needs (1 thread); {note}"),
                (true, false) => format!("{works} (1 thread)"),
                (true, true) => "a budget that works for this graph (1 thread)".to_owned(),
            };
            Way {
                command: format!("--memory {typed} --threads 1"),
                python: format!("{prefix}memory=\"{typed}\", threads=1)"),
                note: words,
                needs_bytes: Some(least),
            }
        });
        if fits_machine(smallest) {
            let words = if exact {
                format!("the budget for all {threads}")
            } else {
                format!("the least for all {threads}")
            };
            ways.push(budget_way(prefix, smallest, &words));
        }
    }
    let (needs, budget) = apart(smallest, plan.budget);
    let words = if exact {
        format!("needs {needs}, now counted exactly")
    } else {
        format!("needs at least {needs} for its out-adjacency, now counted exactly")
    };
    let mut why = format!("{INGEST} {words}.");
    if !exact {
        why.push_str(" The in-adjacency is counted once that is written.");
    }
    let beyond_machine = !fits_machine(least);
    match machine {
        Some(m) if beyond_machine => why.push_str(&format!(
            " The budget is {budget}, and this machine has {} of memory in all, so no \
             budget on it is enough.",
            size(m)
        )),
        _ => why.push_str(&format!(" The budget is {budget}.")),
    }
    Refusal {
        error: "InsufficientBudget",
        operation: INGEST,
        message: "Not enough memory to go on.".to_owned(),
        why,
        shortfall: Some(Shortfall {
            needs_bytes: smallest,
            needs: words,
            on_disk: false,
            budget_bytes: plan.budget,
            smallest_budget_bytes: exact.then_some(smallest),
            beyond_machine,
            nodes: 0,
            bytes_each: 0,
        }),
        machine_memory_bytes: machine,
        ways_forward: ways,
        when: When::Checkpoint,
    }
}

/// `a` and `b` as sizes (§ 2.6), with as many more decimals as they need to read apart.
fn apart(a: u64, b: u64) -> (String, String) {
    let (mut x, mut y) = (size(a), size(b));
    let unit = [
        (1_000_000_000_000, "TB"),
        (1_000_000_000, "GB"),
        (1_000_000, "MB"),
        (1000, "kB"),
    ]
    .into_iter()
    .find(|&(scale, _)| a.max(b) >= scale);
    if let Some((scale, unit)) = unit {
        for decimals in 1..=scale.ilog10() {
            if x != y {
                break;
            }
            let decimals = usize::try_from(decimals).unwrap_or(0);
            let at = |n: u64| format!("{:.decimals$} {unit}", to_f64(n) / to_f64(scale));
            (x, y) = (at(a), at(b));
        }
    }
    (x, y)
}

/// A build's progress through its checkpoint (P-22): the events of the caller's
/// progress, and at the cut the plan of the build with what it counted
/// ([`BuildPlan::counted`]). When that plan fits, the build's claim on the process's
/// ledger is lowered to it; when it does not, the build ends there, and
/// [`refusal`](Self::refusal) says why.
pub struct Checkpoint<'a> {
    plan: &'a BuildPlan,
    memory: &'a Memory,
    progress: &'a dyn Progress,
    counted: OnceLock<BuildPlan>,
}

impl<'a> Checkpoint<'a> {
    /// The checkpoint of the build `plan`, admitted into `memory`, whose events go to
    /// `progress`.
    #[must_use]
    pub fn new(plan: &'a BuildPlan, memory: &'a Memory, progress: &'a dyn Progress) -> Self {
        Self {
            plan,
            memory,
            progress,
            counted: OnceLock::new(),
        }
    }

    /// The refusal at the cut, when the build did not fit with what it counted.
    #[must_use]
    pub fn refusal(&self) -> Option<&Refusal> {
        self.counted.get()?.refusal()
    }

    /// The plan of the build with what it counted, once it has reached its cut.
    #[must_use]
    pub fn counted(&self) -> Option<&BuildPlan> {
        self.counted.get()
    }
}

impl std::fmt::Debug for Checkpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkpoint")
            .field("counted", &self.counted.get().map(BuildPlan::peak_bytes))
            .finish_non_exhaustive()
    }
}

impl Progress for Checkpoint<'_> {
    fn begin(&self, phase: Phase, total: Option<u64>) {
        self.progress.begin(phase, total);
    }

    fn advance(&self, phase: Phase, done: u64) {
        self.progress.advance(phase, done);
    }

    fn end(&self, phase: Phase, made: u64) {
        self.progress.end(phase, made);
    }

    fn stopped(&self) -> bool {
        self.progress.stopped()
    }

    fn settle(&self) {
        self.progress.settle();
    }

    fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
        let counted = self.counted.get_or_init(|| self.plan.counted(cut));
        debug_assert_eq!(
            everygraph_core::ledger_within(self.plan.budget, self.plan.threads.get(), 0)
                .checked_sub(cut.available()),
            counted.stages.get(1).map(|s| total(
                s.holders
                    .split_last()
                    .map_or(&[][..], |(_, ledger)| ledger)
                    .iter()
                    .filter(|h| h.name != "page rounding")
                    .map(|h| h.least)
            )),
            "the counting stage is what the ledger held at the cut"
        );
        if counted.fits() {
            // The transposition that writes an in-adjacency cuts its items in what the
            // budget leaves: its claim stays whole.
            if !cut.in_adjacency() {
                let claim = counted.ahead_bytes().saturating_sub(PROCESS_RESERVE);
                self.memory.accountant().trim_claim(claim);
            }
            return Ok(counted.rows);
        }
        let available = self.memory.available();
        let short = counted.peak_bytes().saturating_sub(counted.budget);
        Err(InsufficientBudget::new(
            INGEST,
            available.saturating_add(short),
            available,
        ))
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

    /// The most of the stages from the counting pass on: what the build holds from its
    /// cut.
    #[must_use]
    pub fn ahead_bytes(&self) -> u64 {
        self.stages
            .iter()
            .skip(1)
            .map(|s| s.bytes)
            .max()
            .unwrap_or(0)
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

    /// The same build at its cut, where it has counted what `cut` gives: planned again on
    /// its threads within its budget, with every holder exact and the cut of the items
    /// the build makes there. The rows its counting pass kept mapped are kept only when
    /// the plan fits with them, else given back. It fits, or it is
    /// the refusal at the checkpoint, with the smallest budget on its threads and on one
    /// thread.
    #[must_use]
    pub fn counted(&self, cut: &Cut<'_>) -> Self {
        let (input, machine, request) = (&self.input, &self.machine, &self.request);
        let plan_at = |threads: NonZeroUsize, budget| {
            let with = |rows| {
                let needs =
                    |options: &BuildOptions, ledger| cut.needs(options.threads.get(), ledger, rows);
                let mut plan = planned(input, machine, request, budget, threads, &needs);
                plan.to_cut = plan.peak_bytes();
                plan.rows = rows;
                plan
            };
            let kept = with(MappedRows::Keep);
            if kept.peak_bytes() <= budget {
                kept
            } else {
                with(MappedRows::GiveBack)
            }
        };
        let mut plan = plan_at(self.threads, self.budget);
        if plan.peak_bytes() > self.budget {
            let all = smallest(self.budget, &|b| plan_at(self.threads, b));
            // A way forward is admitted before any work too.
            let one = match self.threads {
                NonZeroUsize::MIN => all.clone(),
                _ => {
                    let first = admitted(input, machine, request, NonZeroUsize::MIN);
                    smallest(first.saturating_sub(1), &|b| plan_at(NonZeroUsize::MIN, b))
                }
            };
            plan.refusal = Some(refused_at_cut(&plan, &all, &one, !cut.in_adjacency()));
        }
        plan
    }

    /// Admits the build into `root`, the process's ledger, which already holds the
    /// process's part of the reserve: reserves at once the whole budget less that part,
    /// which the build's elastic holders use until its cut, where its [`Checkpoint`]
    /// lowers the claim to the plan of what it counted. A budget the caller asked for above the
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
