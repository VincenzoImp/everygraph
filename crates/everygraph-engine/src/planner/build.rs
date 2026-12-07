// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of a build (ADR 0031, step 1; `docs/ux-contract.md` § 3): a text edge list
//! to a graph, planned through the same stages and holders as every call. The holders are
//! the build's own (`everygraph_ingest::build::needs`), from a sample of the input: their
//! basis is `sampled`. The per-node state and the identifier dictionary have no bound
//! before the input is read, so a build is never [bounded](BuildPlan::bounded) before
//! it. Their least is that of the sample's distinct identifiers, which are no more than
//! the input's: a build is refused before any work when a stage at its least does not
//! fit, since its cut would refuse it, and an admitted build takes its whole budget,
//! which its elastic holders (the dictionary, the items) use. Once it has read its input
//! and collected its distinct identifiers, before it builds their dictionary, it is
//! planned again with what the read found ([`BuildPlan::identified`]): it goes on with its
//! claim whole, or it is refused there with a budget that reaches its cut. That plan
//! rests on the identifiers' hashes: their count may be a sketch's likelihood bound, and
//! the dictionary's passes take them where their hashes likely put them. Identifiers
//! chosen against the hash can break it: when the dictionary then fails on its budget,
//! the build is planned again with what holds whatever the identifiers, every one read
//! wherever it falls, and refused with a budget for that. Its cut
//! is its checkpoint (P-22): there it has counted the input's distinct identifiers and
//! the items of each node, and it is planned again with them ([`BuildPlan::counted`]): it
//! goes on, its claim lowered to the plan of what it counted, or it is refused there with
//! the exact smallest budget ([`Checkpoint`]). The transposition that writes the in-adjacency of a
//! directed graph counts its own items once the out-adjacency is written: its cut is a
//! second checkpoint ([`BuildPlan::transposed`]), where the claim is lowered or the build
//! is refused with the exact smallest budget; until then the build keeps its claim, and a
//! refusal at the first cut names the least the out-adjacency needs.
//! Its plan document ([`BuildPlan::to_json`]) is the plan document of every call, with
//! what [`BuildSite`] says of its input, its scratch and its output.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use everygraph_core::{Budget, InsufficientBudget, Memory, PROCESS_RESERVE, Storage};
use everygraph_format::adjacency::record_bound;
use everygraph_ingest::build::{
    self, BuildNeed, BuildNeeds, BuildOptions, Cut, DirectedFrom, Duplicates, Identifiers,
    MappedRows, Phase, Progress, Sample, SelfLoops, Transposition,
};
use everygraph_ingest::text::{Compression, IdType, Layout};
use serde_json::{Value, json};

use super::document::{
    budget_way, estimate, holders_json, largest_parts, machine_json, origin, size,
    threads as in_threads, to_f64, too_much, typed,
};
use super::{
    Estimate, Holder, Machine, Origin, Refusal, Request, Shortfall, Stage, Way, When, total,
};

/// The name of a build: its plan's `operation` and its refusal's `step`.
const INGEST: &str = "ingest";

/// The phases of a build, in order (`docs/ux-contract.md` § 4.1).
const PHASES: [Phase; 4] = [
    Phase::Reading,
    Phase::Identifiers,
    Phase::Building,
    Phase::Checking,
];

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

/// What the plan document of a build says beyond its plan (`docs/ux-contract.md` § 3.6):
/// what was asked, what the first lines of the input say, and where the build puts its
/// scratch and its graph.
#[derive(Clone, Copy, Debug)]
pub struct BuildSite<'a> {
    /// The Python call that makes the same job: `eg.read("edges.csv", …)`.
    pub python: &'a str,
    /// The command that makes the same job: `everygraph ingest edges.csv …`.
    pub command: &'a str,
    /// The input, as it was named.
    pub input: &'a Path,
    /// Bytes of the input, as it is stored.
    pub input_bytes: u64,
    /// What the first lines of the input say.
    pub layout: &'a Layout,
    /// The phases the job kept from a stopped run, which this run does not do again
    /// (P-12).
    pub kept: &'a [Phase],
    /// Where the direction of the graph came from.
    pub directed_from: DirectedFrom,
    /// The scratch root.
    pub scratch: &'a Path,
    /// Where the choice of the scratch root came from.
    pub scratch_from: Origin,
    /// The storage of the scratch root, if it could be read.
    pub scratch_storage: Option<Storage>,
    /// The graph file the build writes; `None` for a graph kept in memory.
    pub output: Option<&'a Path>,
    /// The storage of the graph file's directory, if it could be read.
    pub output_storage: Option<Storage>,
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
    /// What the build does at its cut with the rows it kept mapped.
    rows: MappedRows,
    /// What its read found, once it has read its input.
    read: Option<Identifiers>,
    refusal: Option<Refusal>,
}

/// Plans the build of `input` (module documentation) on the threads asked, or the
/// physical cores. A plan whose stages do not fit at their least is refused, naming the
/// least of the whole build and its least on one thread (P-14). It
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
    if plan.peak_bytes() > budget {
        let all = least(input, machine, request, first);
        let one = least(input, machine, request, NonZeroUsize::MIN);
        plan.refusal = Some(refusal(&plan, &all, &one));
    }
    Ok(plan)
}

/// The plan of `input` on `threads` threads at the least it needs, the smallest budget
/// it is admitted in: its holders with no mapped rows, which no budget below it keeps.
fn least(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    threads: NonZeroUsize,
) -> BuildPlan {
    let peak = choose(input, machine, request, 0, threads).peak_bytes();
    choose(input, machine, request, peak, threads)
}

/// The plan of `input` on `threads` threads within `budget`, before the refusal. The
/// rows the counting pass maps are kept past the cut only where the plan fits with them
/// ([`MappedRows`]); else the plan gives them back, and in a ledger of 0 the build keeps
/// none.
fn choose(
    input: &BuildInput,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
) -> BuildPlan {
    let needs = |options: &BuildOptions, ledger| build::needs(&input.sample, options, ledger);
    let kept = planned(input, machine, request, budget, threads, &needs);
    if kept.peak_bytes() <= budget {
        return kept;
    }
    let given_back = |options: &BuildOptions, _| build::needs(&input.sample, options, 0);
    planned(input, machine, request, budget, threads, &given_back)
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
        rows: MappedRows::Keep,
        read: None,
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

/// What the budgets a refusal at a checkpoint names are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Named {
    /// The exact smallest that works: every stage of the build is counted.
    Exact,
    /// The least the out-adjacency needs, at the first cut of a build whose
    /// transposition makes a cut of its own once the out-adjacency is written.
    OutAdjacency,
    /// A budget that reaches the cut, once the input's identifiers are collected: the
    /// items of each node are counted there. It rests on bounds of the identifiers'
    /// count and lengths, so it is not a least.
    Identifiers,
}

/// P-22: `plan`, the build with what it counted at a checkpoint on its threads, does not
/// fit its budget. `all` is the smallest budget at which it does, and `one` the same on
/// one thread, or a budget that works on one thread where `one_smallest` says it is not
/// the smallest. The ways forward follow those of a refusal before any work, with the
/// words of a checkpoint (P-14). Only a [`Named::Exact`] budget is called the smallest,
/// and only that refusal names a smallest budget.
fn refused_at_cut(
    plan: &BuildPlan,
    all: &BuildPlan,
    one: &BuildPlan,
    (named, one_smallest): (Named, bool),
) -> Refusal {
    let machine = plan.machine.memory.map(|m| m.total());
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    let (smallest, least) = (all.budget, one.budget);
    let prefix = &plan.input.python;
    let works = "the smallest budget that works for this graph";
    let exact = named == Named::Exact;
    let noted = |words: String| match named {
        Named::Exact => words,
        Named::OutAdjacency => {
            format!("{words}; the in-adjacency is counted once the out-adjacency is written")
        }
        Named::Identifiers => format!("{words}; the items of each node are counted next"),
    };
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
        let words = match named {
            Named::Exact => works.to_owned(),
            Named::OutAdjacency => noted(format!("the least it needs ({threads})")),
            Named::Identifiers => noted(format!("a budget that works for this graph ({threads})")),
        };
        ways.push(budget_way(prefix, smallest, &words));
    } else {
        let room = !one_smallest;
        ways.push(if least <= plan.budget {
            let words = match named {
                Named::OutAdjacency => {
                    noted(format!("the least it needs on 1 thread is {}", size(least)))
                }
                Named::Exact if !room => format!("{works} on 1 thread is {}", size(least)),
                _ => noted(format!("on 1 thread it works in {}", size(least))),
            };
            Way {
                command: "--threads 1".to_owned(),
                python: format!("{prefix}threads=1)"),
                note: words,
                needs_bytes: Some(least),
            }
        } else {
            let typed = typed(least);
            let words = match named {
                Named::OutAdjacency => noted("the least it needs (1 thread)".to_owned()),
                Named::Exact if !room => format!("{works} (1 thread)"),
                _ => noted("a budget that works for this graph (1 thread)".to_owned()),
            };
            Way {
                command: format!("--memory {typed} --threads 1"),
                python: format!("{prefix}memory=\"{typed}\", threads=1)"),
                note: words,
                needs_bytes: Some(least),
            }
        });
        if fits_machine(smallest) {
            let words = if named == Named::OutAdjacency {
                format!("the least for all {threads}")
            } else {
                format!("the budget for all {threads}")
            };
            ways.push(budget_way(prefix, smallest, &words));
        }
    }
    let (needs, budget) = apart(smallest, plan.budget);
    let words = match named {
        Named::Exact => format!("needs {needs}, now counted exactly"),
        Named::OutAdjacency => {
            format!("needs at least {needs} for its out-adjacency, now counted exactly")
        }
        Named::Identifiers => format!("works in {needs}, now its identifiers are read"),
    };
    let mut why = format!("{INGEST} {words}.");
    match named {
        Named::Exact => {}
        Named::OutAdjacency => why.push_str(" The in-adjacency is counted once that is written."),
        Named::Identifiers => why.push_str(" The items of each node are counted next."),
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

/// Whether `sample` was read from the input. Rows with no identifier were not: they are
/// a model's guess, of a compressed input before its plain copy is written.
fn read(sample: &Sample) -> bool {
    sample.distinct > 0 || sample.rows == 0
}

/// The end of a range that nothing bounds: an estimate's `low` and `high` are numbers
/// (§ 3.6), so a figure of an input that was not read claims no more than 0 and this.
const NO_BOUND: u64 = u64::MAX;

/// The rows of the input (P-7): exact when the sample is the whole input, else the
/// sample's rows in every block; of an input not read, the model's figure with no range.
fn rows(sample: &Sample) -> Value {
    let value = to_f64(sample.rows);
    match (read(sample), sample.blocks <= 1) {
        (true, true) => json!({"value": value, "low": value, "high": value, "basis": "exact"}),
        (true, false) => {
            json!({"value": value, "low": value * 0.7, "high": value * 1.3, "basis": "sampled"})
        }
        (false, _) => json!({"value": value, "low": 0, "high": NO_BOUND, "basis": "model"}),
    }
}

/// The distinct identifiers of the input (P-7): at least those of the sample, at most two
/// a row, and as many in each block as in the sample; of an input not read, one a row of
/// the model's figure, with no range.
fn distinct(sample: &Sample) -> Value {
    if !read(sample) {
        let value = to_f64(sample.rows);
        return json!({"value": value, "low": 0, "high": NO_BOUND, "basis": "model"});
    }
    let low = to_f64(sample.distinct);
    let high = to_f64(sample.rows.saturating_mul(2)).max(low);
    let value = (low * to_f64(sample.blocks)).clamp(low, high);
    json!({"value": value, "low": low, "high": high, "basis": "sampled"})
}

/// A build's progress through its checkpoints (P-22): the events of the caller's
/// progress, and at the cut the plan of the build with what it counted
/// ([`BuildPlan::counted`]), at the transposition's cut the plan of the transposition
/// ([`BuildPlan::transposed`]). When that plan fits, the build's claim on the process's
/// ledger is lowered to it (at the cut only when no transposition follows); when it does
/// not, the build ends there, and [`refusal`](Self::refusal) says why.
pub struct Checkpoint<'a> {
    plan: &'a BuildPlan,
    memory: &'a Memory,
    progress: &'a dyn Progress,
    identified: OnceLock<BuildPlan>,
    /// The plan with figures of the identifiers that hold whatever they are, made when
    /// the build failed on its budget after `identified`, which rests on their hashes.
    replanned: OnceLock<BuildPlan>,
    counted: OnceLock<BuildPlan>,
    transposed: OnceLock<BuildPlan>,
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
            identified: OnceLock::new(),
            replanned: OnceLock::new(),
            counted: OnceLock::new(),
            transposed: OnceLock::new(),
        }
    }

    /// The refusal at a checkpoint, when the build did not fit with what it counted.
    #[must_use]
    pub fn refusal(&self) -> Option<&Refusal> {
        (self.transposed.get().and_then(BuildPlan::refusal))
            .or_else(|| self.counted.get()?.refusal())
            .or_else(|| self.identified()?.refusal())
    }

    /// The plan of the build with what its read found, once it has read its input; when
    /// its dictionary then failed on its budget, with what holds whatever the
    /// identifiers.
    #[must_use]
    pub fn identified(&self) -> Option<&BuildPlan> {
        self.replanned.get().or_else(|| self.identified.get())
    }

    /// Whether the build was planned again with what holds whatever its identifiers,
    /// its dictionary having failed on its budget: identifiers chosen against the hash
    /// bring a build here, and others only where they fall beyond one of the plan's
    /// bounds, each four standard deviations above.
    #[must_use]
    pub fn replanned(&self) -> bool {
        self.replanned.get().is_some()
    }

    /// The plan of the build with what it counted, once it has reached its cut.
    #[must_use]
    pub fn counted(&self) -> Option<&BuildPlan> {
        self.counted.get()
    }

    /// The plan of the transposition with what it counted, once it has reached its cut.
    #[must_use]
    pub fn transposed(&self) -> Option<&BuildPlan> {
        self.transposed.get()
    }
}

impl std::fmt::Debug for Checkpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkpoint")
            .field(
                "identified",
                &self.identified.get().map(BuildPlan::peak_bytes),
            )
            .field(
                "replanned",
                &self.replanned.get().map(BuildPlan::peak_bytes),
            )
            .field("counted", &self.counted.get().map(BuildPlan::peak_bytes))
            .field(
                "transposed",
                &self.transposed.get().map(BuildPlan::peak_bytes),
            )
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

    fn identifiers(&self, read: &Identifiers) -> Result<(), InsufficientBudget> {
        let mut first = false;
        let mut identified = self.identified.get_or_init(|| {
            first = true;
            self.plan.identified(read)
        });
        if first {
            debug_assert!(
                everygraph_core::ledger_within(self.plan.budget, self.plan.threads.get(), 0)
                    .saturating_sub(read.available())
                    <= identified.stages.first().map_or(0, Stage::least),
                "what the ledger holds once the identifiers are collected is in its stage"
            );
        } else {
            identified = self.replanned.get_or_init(|| self.plan.identified(read));
        }
        if identified.fits() {
            return Ok(());
        }
        Err(self.short(identified))
    }

    fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
        let counted = self.counted.get_or_init(|| self.read().counted(cut));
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
            // The transposition that writes an in-adjacency is decided at its own cut:
            // until then the claim stays whole.
            if !cut.in_adjacency() {
                let claim = counted.ahead_bytes().saturating_sub(PROCESS_RESERVE);
                self.memory.accountant().trim_claim(claim);
            }
            return Ok(counted.rows);
        }
        Err(self.short(counted))
    }

    fn transposition(&self, cut: &Transposition<'_>) -> Result<(), InsufficientBudget> {
        let transposed = self.transposed.get_or_init(|| self.read().transposed(cut));
        debug_assert_eq!(
            everygraph_core::ledger_within(self.plan.budget, self.plan.threads.get(), 0)
                .checked_sub(cut.available()),
            transposed.stages.get(1).map(|s| total(
                s.holders
                    .split_last()
                    .map_or(&[][..], |(_, ledger)| ledger)
                    .iter()
                    .filter(|h| h.name != "page rounding")
                    .map(|h| h.least)
            )),
            "the transposition's counting stage is what the ledger held at its cut"
        );
        if transposed.fits() {
            let claim = transposed.ahead_bytes().saturating_sub(PROCESS_RESERVE);
            self.memory.accountant().trim_claim(claim);
            return Ok(());
        }
        Err(self.short(transposed))
    }
}

impl Checkpoint<'_> {
    /// The plan of the build with what its read found, or before it.
    fn read(&self) -> &BuildPlan {
        self.identified.get().unwrap_or(self.plan)
    }

    /// The refusal of the build's ledger at a checkpoint whose plan, `plan`, does not fit.
    fn short(&self, plan: &BuildPlan) -> InsufficientBudget {
        let available = self.memory.available();
        let short = plan.peak_bytes().saturating_sub(plan.budget);
        InsufficientBudget::new(INGEST, available.saturating_add(short), available)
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
    fn in_memory(&self) -> bool {
        self.working <= self.resident()
    }

    /// The items it spills to scratch files.
    fn scratch_bytes(&self) -> u64 {
        self.working.saturating_sub(self.resident())
    }

    /// The regime, in the words of the `plan` line, with its reason (P-6): `build on
    /// disk — the graph is 4.6× the memory budget`.
    #[must_use]
    pub fn regime_text(&self) -> String {
        let words = if self.in_memory() {
            "build in memory"
        } else {
            "build on disk"
        };
        format!("{words} — {}", self.reason())
    }

    /// Why the regime is what it is, with its arithmetic (P-6).
    fn reason(&self) -> String {
        let ratio = self.ratio();
        if self.in_memory() {
            format!("the graph fits the memory budget ({ratio:.1}×)")
        } else {
            format!("the graph is {ratio:.1}× the memory budget")
        }
    }

    /// The bytes it sorts over the budget (P-6).
    fn ratio(&self) -> f64 {
        to_f64(self.working) / to_f64(self.budget.max(1))
    }

    /// Peak memory, scratch and output, each from the sample, or from a model's guess
    /// where the input was not sampled (P-7, § 3.6). The peak is at least the largest
    /// stage at its least. An admitted build is decided at its cut, as a call admitted to
    /// its checkpoint: until then it holds its budget, which the ledger keeps it within,
    /// so the budget is its value and its high end. A refused plan's value is the least it
    /// needs, its high end that or the budget. The scratch is at most every item; the
    /// output is between the entries' control bytes and a byte each and their records'
    /// bound. Of an input not read, the scratch and the output claim no range.
    #[must_use]
    pub fn estimates(&self) -> [Estimate; 3] {
        let read = read(&self.input.sample);
        let basis = if read { "sampled" } else { "model" };
        let low = self.stages.iter().map(Stage::least).max().unwrap_or(0);
        let (value, high) = if self.fits() {
            (self.budget, self.budget)
        } else {
            (self.peak_bytes(), self.peak_bytes().max(self.budget))
        };
        let peak = Estimate {
            value,
            low,
            high,
            basis,
        };
        let scratch = Estimate {
            value: self.scratch_bytes(),
            low: 0,
            high: if read { self.working } else { NO_BOUND },
            basis,
        };
        let entries = self.entries;
        let bound = record_bound(entries);
        let output = Estimate {
            value: bound,
            low: if read {
                entries.saturating_add(entries.div_ceil(4)).min(bound)
            } else {
                0
            },
            high: if read { bound } else { NO_BOUND },
            basis,
        };
        [peak, scratch, output]
    }

    /// The plan document (`docs/ux-contract.md` § 3.6, `urn:everygraph:schema:plan:1`)
    /// of the build, with what `site` says of it.
    #[must_use]
    pub fn to_json(&self, site: &BuildSite<'_>) -> String {
        let layout = site.layout;
        let graph = &self.input.options.graph;
        let sample = &self.input.sample;
        let regime = if self.in_memory() {
            "in_memory"
        } else {
            "on_disk"
        };
        let parameters: serde_json::Map<String, Value> = build::parameters(graph, layout)
            .into_iter()
            .map(|(key, value)| {
                let value = match value.as_str() {
                    "true" => json!(true),
                    "false" => json!(false),
                    _ => json!(value),
                };
                (key, value)
            })
            .collect();
        let columns: Vec<Value> = [
            ("source", Some(layout.source)),
            ("target", Some(layout.target)),
            ("weight", layout.weight),
            ("time", layout.time),
        ]
        .into_iter()
        .filter_map(|(role, at)| Some(json!({"name": layout.column_name(at?), "role": role})))
        .collect();
        let phases: Vec<Value> = PHASES
            .iter()
            .map(|p| json!({"name": p.name(), "kept": site.kept.contains(p), "regime": regime}))
            .collect();
        let [peak, scratch, output] = self.estimates();
        let memory = self.machine.memory;
        let threads_from = self.request.threads.map_or(Origin::Default, |(_, o)| o);
        let mut scratch_place = json!({
            "path": site.scratch.display().to_string(),
            "from": origin(site.scratch_from),
            "memory_backed": site.scratch_storage.is_some_and(|s| s.memory_backed),
        });
        if let Some(s) = site.scratch_storage {
            scratch_place["free_bytes"] = json!(s.free_bytes);
        }
        let mut output_place = json!({
            "path": site.output.map(|p| p.display().to_string()),
            "kind": "graph",
        });
        if let Some(s) = site.output_storage {
            output_place["free_bytes"] = json!(s.free_bytes);
        }
        json!({
            "schema": 1,
            "operation": INGEST,
            "parameters": parameters,
            "call": {"python": site.python, "command": site.command},
            "input": {
                "path": site.input.display().to_string(),
                "bytes": site.input_bytes,
                "format": "text",
                "compression": match layout.compression {
                    Compression::None => "none",
                    Compression::Gzip => "gzip",
                    Compression::Zstd => "zstd",
                },
                "rows": rows(sample),
            },
            "graph": null,
            "detected": {
                "ids": {
                    "kind": match layout.ids {
                        IdType::String => "text",
                        IdType::Hex => "hex",
                        _ => "integer",
                    },
                    "distinct": distinct(sample),
                },
                "edges": {
                    "directed": graph.directed,
                    "directed_from": match site.directed_from {
                        DirectedFrom::Caller => "caller",
                        DirectedFrom::ColumnNames => "column names",
                        DirectedFrom::Default => "default",
                    },
                    "duplicates": match graph.duplicates {
                        Duplicates::Events => "kept as events",
                        Duplicates::Collapse => "collapsed",
                        Duplicates::Sum => "summed",
                    },
                    "self_loops": match graph.self_loops {
                        SelfLoops::Drop => "dropped",
                        SelfLoops::Keep => "kept",
                    },
                },
                "columns": columns,
            },
            "machine": machine_json(&self.machine),
            "budget": {
                "memory_bytes": self.budget,
                "memory_from": origin(self.budget_from),
                "above_free": memory.is_some_and(|m| self.budget > m.available()),
                "threads": self.threads.get(),
                "threads_from": origin(threads_from),
            },
            "regime": {
                "name": regime,
                "reason": self.reason(),
                "working_bytes": self.working,
                "ratio": self.ratio(),
                // A build writes its graph and reads no graph file.
                "read_mode": null,
                "read_mode_reason": null,
                "resident_share": 0,
            },
            "holders": holders_json(&self.stages),
            "measured": null,
            "phases": phases,
            "estimate": {
                "peak_memory_bytes": estimate(peak),
                "scratch_bytes": estimate(scratch),
                "output_bytes": estimate(output),
            },
            "scratch": scratch_place,
            "output": output_place,
            "fits": self.fits(),
            "refusal": self.refusal.as_ref().map(Refusal::document),
        })
        .to_string()
    }

    /// The same build once it has read its input and collected its distinct identifiers,
    /// found as `read` gives: planned again on its threads within its budget, with the
    /// input's rows and its identifiers bounded, its items still at their least. It fits,
    /// or it is the refusal at the checkpoint, with the least that reaches its cut on its
    /// threads and on one thread, not called the smallest: at the cut the build is
    /// decided with the items of each node.
    #[must_use]
    pub fn identified(&self, read: &Identifiers) -> Self {
        let plan_at = |threads, budget| self.read_at(read, threads, budget);
        let mut plan = plan_at(self.threads, self.budget);
        if plan.peak_bytes() > self.budget {
            let all = smallest(self.budget, &|b| plan_at(self.threads, b));
            let one = match self.threads {
                NonZeroUsize::MIN => all.clone(),
                _ => plan_at(NonZeroUsize::MIN, self.floor_one(read)),
            };
            plan.refusal = Some(refused_at_cut(
                &plan,
                &all,
                &one,
                (Named::Identifiers, true),
            ));
        }
        plan.read = Some(*read);
        plan
    }

    /// The plan of the build with what its read found, `read`, on `threads` threads
    /// within `budget`. The rows the counting pass maps are kept past the cut only where
    /// the plan fits with them.
    fn read_at(&self, read: &Identifiers, threads: NonZeroUsize, budget: u64) -> Self {
        let (input, machine, request) = (&self.input, &self.machine, &self.request);
        let needs = |options: &BuildOptions, ledger| read.needs(&input.sample, options, ledger);
        let kept = planned(input, machine, request, budget, threads, &needs);
        if kept.peak_bytes() <= budget {
            return kept;
        }
        let given_back = |options: &BuildOptions, _| read.needs(&input.sample, options, 0);
        planned(input, machine, request, budget, threads, &given_back)
    }

    /// The smallest budget on one thread at which the build passes its checkpoints up to
    /// its cut: it is admitted before any work, and fits what its read found, `read`.
    /// A way forward on one thread from a later checkpoint is at least this.
    fn floor_one(&self, read: &Identifiers) -> u64 {
        let (input, machine, request) = (&self.input, &self.machine, &self.request);
        let first = least(input, machine, request, NonZeroUsize::MIN).budget;
        let at = |b| self.read_at(read, NonZeroUsize::MIN, b);
        smallest(first.saturating_sub(1), &at).budget
    }

    /// [`floor_one`](Self::floor_one) with what the read found, or before the read.
    fn first_one(&self) -> u64 {
        self.read.as_ref().map_or_else(
            || least(&self.input, &self.machine, &self.request, NonZeroUsize::MIN).budget,
            |read| self.floor_one(read),
        )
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
            // A way forward passes the earlier checkpoints too.
            let one = match self.threads {
                NonZeroUsize::MIN => all.clone(),
                _ => {
                    let first = self.first_one();
                    smallest(first.saturating_sub(1), &|b| plan_at(NonZeroUsize::MIN, b))
                }
            };
            // The dictionary's working set is known only in the room it was built in:
            // where the least on one thread rests on it, that least is a budget that
            // works, not the smallest.
            let first = one.stages.first().map_or(0, |s| s.bytes);
            let room = first == one.budget && one.stages.iter().skip(1).all(|s| s.bytes < first);
            let named = if cut.in_adjacency() {
                Named::OutAdjacency
            } else {
                Named::Exact
            };
            plan.refusal = Some(refused_at_cut(&plan, &all, &one, (named, !room)));
        }
        plan
    }

    /// The same build at the cut of its transposition, its second checkpoint, where it has
    /// read the out-adjacency and counted what `cut` gives: the transposition planned
    /// again on the build's threads within its budget, every holder exact. It fits, or it
    /// is the refusal at the checkpoint, with the exact smallest budget on its threads and
    /// on one thread. The out-adjacency, which fit this budget, fits every larger one, and
    /// on one thread it needs no more than on more: where the transposition fits this
    /// budget on one thread, this budget is the way on one thread, not called the
    /// smallest.
    #[must_use]
    pub fn transposed(&self, cut: &Transposition<'_>) -> Self {
        let (input, machine, request) = (&self.input, &self.machine, &self.request);
        let plan_at = |threads: NonZeroUsize, budget| {
            let needs = |options: &BuildOptions, ledger| cut.needs(options.threads.get(), ledger);
            planned(input, machine, request, budget, threads, &needs)
        };
        let mut plan = plan_at(self.threads, self.budget);
        if plan.peak_bytes() > self.budget {
            let all = smallest(self.budget, &|b| plan_at(self.threads, b));
            let (one, one_smallest) = match self.threads {
                NonZeroUsize::MIN => (all.clone(), true),
                _ => {
                    let first = self.first_one();
                    let alone =
                        smallest(first.saturating_sub(1), &|b| plan_at(NonZeroUsize::MIN, b));
                    if alone.budget > self.budget {
                        (alone, true)
                    } else {
                        (plan_at(NonZeroUsize::MIN, self.budget), false)
                    }
                }
            };
            plan.refusal = Some(refused_at_cut(
                &plan,
                &all,
                &one,
                (Named::Exact, one_smallest),
            ));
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
