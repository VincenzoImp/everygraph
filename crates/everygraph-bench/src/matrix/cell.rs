// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One cell of the matrix: an operation on a graph file at one budget, planned by
//! `everygraph_engine::planner::plan`, admitted by `Plan::admit` into the ledger of a
//! process of that budget, and carried out by `run::execute`, as the Python package runs
//! it (`crates/everygraph-py/src/kernels.rs`). A choice can be forced, so
//! that the chosen plan can be timed against the others in the same run (its regret).
//!
//! The cell never serves or keeps a stored result: every repetition computes.
//!
//! [`sweep`] plans the operation at budgets 1% apart from the smallest that fits to
//! twice the in-memory need, runs nothing, and checks that the estimates are monotone in
//! the budget.

use std::fs::File;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use everygraph_core::{
    Budget, ByteSource, Memory, MemoryAccountant, MemoryKind, MemoryProbe, NodeArray, ReadMode,
};
use everygraph_engine::planner::{self, Force, Machine, Origin, Regime, Request};
use everygraph_engine::run::{self, Call, Column, Lists, Session, Table};
use everygraph_format::container::Container;
use everygraph_ingest::graph::{Graph, Stats};
use everygraph_io::{FileRange, FileSource, MmapSource, SystemMemoryProbe};
use everygraph_kernels::operation::Value as Arg;
use everygraph_kernels::result::regime_name;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::throttle::{Throttled, Traffic};

/// The operations of the matrix, each with fixed work: `PageRank` runs 20 iterations
/// whatever its change, as the runner probe ran it, so that every cell does the same work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Op {
    /// `PageRank`, f64, damping 0.85, 20 iterations, every pair counts 1.
    Pagerank,
    /// The same with f32 state, as the read-mode A/B of r1 P1 ran it.
    Pagerank32,
    /// Weak components.
    Wcc,
    /// Core numbers.
    Kcore,
    /// Degrees.
    Degrees,
}

impl Op {
    fn operation(self) -> Call {
        let (name, given) = match self {
            Self::Pagerank => (
                "pagerank",
                vec![("tol", Arg::Real(0.0)), ("max_iter", Arg::Count(20))],
            ),
            Self::Pagerank32 => (
                "pagerank",
                vec![
                    ("tol", Arg::Real(0.0)),
                    ("max_iter", Arg::Count(20)),
                    ("precision", Arg::Choice("low")),
                ],
            ),
            Self::Wcc => ("components", Vec::new()),
            Self::Kcore => ("kcore", Vec::new()),
            Self::Degrees => ("degrees", Vec::new()),
        };
        everygraph_engine::call(name, given).expect("an operation of the registry")
    }
}

/// A regime to force, as the plan document names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum Forced {
    /// [`Regime::InMemory`].
    InMemory,
    /// [`Regime::Mapped`].
    Mapped,
    /// [`Regime::Streamed`].
    Streamed,
}

impl Forced {
    fn regime(self) -> Regime {
        match self {
            Self::InMemory => Regime::InMemory,
            Self::Mapped => Regime::Mapped,
            Self::Streamed => Regime::Streamed,
        }
    }
}

/// A read mode to force on a streamed plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Read {
    /// Positional reads through the page cache.
    Buffered,
    /// Positional reads that bypass the page cache, where the platform can.
    Direct,
    /// Reads from the memory map.
    Map,
}

impl Read {
    fn mode(self) -> ReadMode {
        match self {
            Self::Buffered => ReadMode::Buffered,
            Self::Direct => ReadMode::Direct,
            Self::Map => ReadMode::Mapped,
        }
    }
}

/// One cell.
#[derive(Clone, Debug)]
pub struct Cell {
    /// The `.eg` file.
    pub graph: PathBuf,
    /// The operation.
    pub op: Op,
    /// The budget; `None`: the planner's default.
    pub memory: Option<u64>,
    /// The most threads; `None`: the planner's choice.
    pub threads: Option<NonZeroUsize>,
    /// A regime forced instead of the planner's choice.
    pub regime: Option<Forced>,
    /// A read mode forced on a streamed plan instead of the planner's choice.
    pub read: Option<Read>,
    /// The slow drive: bytes per second for a streamed plan's reads.
    pub read_rate: Option<u64>,
    /// Runs in the process, each timed and hashed.
    pub repetitions: u32,
}

/// The graph file, opened under the budget as the Python package opens it, with its
/// data part as a file range for the streams.
struct Opened {
    file: Graph<MmapSource>,
    /// The statistics of its adjacencies, which the planner reads, held in the budget.
    _stats: (Stats, Option<Stats>),
    part: FileRange,
    facts: planner::Graph,
    machine: Machine,
}

fn fail(what: &str, path: &Path) -> impl Fn(&dyn std::fmt::Display) -> String {
    let at = format!("{what} {}", path.display());
    move |e| format!("{at}: {e}")
}

/// The graph file at `path`, its committed part memory-mapped, opened under `memory`.
pub(crate) fn open_graph(path: &Path, memory: &Memory) -> Result<Graph<MmapSource>, String> {
    let os = |e: std::io::Error| fail("cannot open", path)(&e);
    let file = File::open(path).map_err(os)?;
    let source = FileSource::from_file(file.try_clone().map_err(os)?).map_err(os)?;
    let range = Container::open(source)
        .map_err(|e| fail("cannot read", path)(&e))?
        .stable_range();
    let map = MmapSource::from_file_range(&file, range).map_err(os)?;
    Graph::open(map, memory).map_err(|e| fail("cannot open", path)(&e))
}

fn open(path: &Path, memory: &Memory) -> Result<Opened, String> {
    let file = open_graph(path, memory)?;
    let shown = Some(path.display().to_string());
    let bytes = file.container().source().len();
    let stats = file
        .stats(memory)
        .map_err(|e| fail("cannot read", path)(&e))?;
    let in_stats = file
        .in_stats(memory)
        .map_err(|e| fail("cannot read", path)(&e))?;
    let mut facts = planner::Graph {
        directed: file.directed(),
        in_size: stats.in_lists,
        ..planner::Graph::of(file.index(), &stats.profile, shown, bytes, file.edges())
    };
    if let (Some(inn), Some(in_stats)) = (file.in_index(), &in_stats) {
        facts = facts.with_in(inn, &in_stats.profile);
    }
    let data = file.data().map_err(|e| fail("cannot read", path)(&e))?;
    let start = data.offset();
    let os = |e: std::io::Error| fail("cannot open", path)(&e);
    let part =
        FileRange::new(&File::open(path).map_err(os)?, start..start + data.len()).map_err(os)?;
    facts.stored = Some(planner::Stored::of(&part));
    let machine = Machine {
        cores: everygraph_io::physical_cores(),
        hardware_threads: std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN),
        memory: SystemMemoryProbe::new().probe().ok(),
        storage: path.parent().and_then(everygraph_io::storage),
        pages: everygraph_io::PAGES.rounding(),
    };
    Ok(Opened {
        file,
        _stats: (stats, in_stats),
        part,
        facts,
        machine,
    })
}

fn request(
    memory: Option<u64>,
    threads: Option<NonZeroUsize>,
    regime: Option<Forced>,
    read: Option<Read>,
) -> Request {
    Request {
        memory: memory.map(|m| (m, Origin::Argument)),
        threads: threads.map(|t| (t, Origin::Argument)),
        force: Force {
            regime: regime.map(Forced::regime),
            read_mode: read.map(Read::mode),
            ..Force::default()
        },
        ..Request::default()
    }
}

fn refusal_json(r: &planner::Refusal) -> Value {
    json!({
        "error": r.error,
        "message": r.message,
        "smallest_budget_bytes": r.shortfall.and_then(|s| s.smallest_budget_bytes),
    })
}

/// SHA-256 of a result: each column's name, then its values as little-endian words.
fn hash(output: &Table) -> String {
    fn words<T: Copy, const N: usize>(
        h: &mut Sha256,
        values: &NodeArray<T>,
        le: impl Fn(T) -> [u8; N],
    ) {
        for s in values.segments() {
            s.iter().for_each(|&v| h.update(le(v)));
        }
    }
    let mut h = Sha256::new();
    for (spec, column, _) in output.columns() {
        h.update(spec.name.as_bytes());
        h.update([0]);
        match column {
            Column::Node(v) | Column::U32(v) => words(&mut h, v, u32::to_le_bytes),
            Column::U64(v) => words(&mut h, v, u64::to_le_bytes),
            Column::I64(v) => words(&mut h, v, i64::to_le_bytes),
            Column::F64(v) => words(&mut h, v, |x| x.to_bits().to_le_bytes()),
            Column::F32(v) => words(&mut h, v, |x| x.to_bits().to_le_bytes()),
            Column::Bool(v) => words(&mut h, v, |x| [u8::from(x)]),
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The process's peak resident memory and its page tables now, as Linux counts them
/// (`VmHWM`, `VmPTE`); `null` elsewhere, where the caller measures the process.
fn process() -> Value {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kv = crate::harness::procfs::parse_meminfo(&status);
    json!({
        "peak_rss_bytes": kv.get("VmHWM"),
        "page_tables_bytes": kv.get("VmPTE"),
    })
}

/// Runs `cell` and returns its record (`bench/README.md`, "The validation matrix").
///
/// # Errors
///
/// The graph file cannot be opened or read; the threads cannot start; the kernel failed;
/// two repetitions gave different results.
pub fn run(cell: &Cell) -> Result<Value, String> {
    let g = open(
        &cell.graph,
        &Memory::from(Arc::new(budget(cell.memory.unwrap_or(u64::MAX)))),
    )?;
    let op = cell.op.operation();
    let mut record = json!({
        "graph": cell.graph.display().to_string(),
        "op": op.name(),
        "nodes": g.file.nodes(),
        "edges": g.file.edges(),
        "directed": g.file.directed(),
        "asked": {
            "memory_bytes": cell.memory,
            "threads": cell.threads,
            "regime": cell.regime.map(|r| regime_name(r.regime())),
            "read": cell.read.map(|r| format!("{r:?}").to_lowercase()),
            "read_rate": cell.read_rate,
        },
        "machine": {
            "available_bytes": g.machine.memory.map(|m| m.available()),
            "total_bytes": g.machine.memory.map(|m| m.total()),
        },
    });
    let plan = match planner::plan(
        &op,
        &g.facts,
        &g.machine,
        &request(cell.memory, cell.threads, cell.regime, cell.read),
    ) {
        Ok(p) => p,
        Err(r) => {
            record["status"] = json!("usage");
            record["refusal"] = refusal_json(&r);
            return Ok(record);
        }
    };
    record["budget_bytes"] = json!(plan.budget());
    record["regime"] = json!(regime_name(plan.regime()));
    record["threads"] = json!(plan.threads());
    record["estimated_peak_bytes"] = json!(plan.peak_bytes());
    record["bounded"] = json!(plan.bounded());
    if let Some(r) = plan.refusal() {
        record["status"] = json!(if r.error == "Unsupported" {
            "unsupported"
        } else {
            "refused"
        });
        record["refusal"] = refusal_json(r);
        return Ok(record);
    }
    let data = g
        .file
        .data()
        .map_err(|e| fail("cannot read", &cell.graph)(&e))?;
    let throttled = Throttled::new(&g.part, cell.read_rate);
    let inn = match g.file.in_index() {
        Some(_) => Some(
            g.file
                .in_data()
                .map_err(|e| fail("cannot read", &cell.graph)(&e))?,
        ),
        None => None,
    };
    let lists = Lists {
        file: g.file.container(),
        index: g.file.index(),
        data: &data,
        stream: Some(&throttled),
        inn: g
            .file
            .in_index()
            .zip(inn.as_ref())
            .map(|(i, d)| (i, d as &(dyn ByteSource + Sync))),
        events: [None, None],
        directed: g.file.directed(),
    };
    let (mut seconds, mut hashes, mut ledger, mut kept) = (Vec::new(), Vec::new(), 0_u64, 0_u64);
    for _ in 0..cell.repetitions.max(1) {
        // The ledger of a process of the plan's budget, which holds the open graph's
        // indexes as the plan counts them.
        let root = planner::process_ledger(plan.budget(), everygraph_io::PAGES)
            .and_then(|root| {
                root.try_reserve("the open graph", MemoryKind::Anonymous, g.facts.held)?;
                Ok(root)
            })
            .map_err(|e| e.to_string())?;
        let mut session = Session::new();
        let grant = match plan.admit(&root, &mut session) {
            Ok(grant) => grant,
            Err(refused) => {
                record["status"] = json!("refused");
                record["refusal"] = refused.refusal().map_or(Value::Null, refusal_json);
                return Ok(record);
            }
        };
        let started = Instant::now();
        let memory = grant.memory();
        let output = run::execute(grant.plan(), &lists, &memory, &mut session, &|_| {}, None);
        seconds.push(started.elapsed().as_secs_f64());
        let output = match output {
            Ok(o) => o,
            Err(e) => {
                record["status"] = json!("error");
                record["error"] = json!(e.to_string());
                return Ok(record);
            }
        };
        record["read_mode"] = json!(output.run.read_mode.map(ReadMode::name));
        hashes.push(hash(&output));
        ledger = ledger.max(grant.peak());
        // The freed blocks the page backend keeps, inside the root's limit: most at the
        // end of a run, when its buffers are freed.
        kept = kept.max(everygraph_io::PAGES.kept());
    }
    if hashes.windows(2).any(|w| w[0] != w[1]) {
        return Err(format!(
            "the repetitions gave different results: {hashes:?}"
        ));
    }
    let traffic: Traffic = throttled.traffic();
    record["status"] = json!("ok");
    record["hash"] = json!(hashes[0]);
    record["seconds_all"] = json!(seconds);
    record["ledger_peak_bytes"] = json!(ledger);
    record["kept_bytes"] = json!(kept);
    record["read"] = json!({
        "bytes": traffic.bytes,
        "reads": traffic.reads,
        "seconds": traffic.seconds,
        "rate": traffic.rate(),
    });
    record["process"] = process();
    Ok(record)
}

/// The budget of a run: its large buffers on pages of their own, as the Python package
/// gives them (`design/DECISIONS.md`, "Large buffers get pages of their own").
pub(crate) fn budget(limit: u64) -> Budget {
    Budget::new(limit).with_pages(everygraph_io::PAGES)
}

/// What one plan of a sweep says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    budget: u64,
    fits: bool,
    regime: Regime,
    threads: usize,
    peak: u64,
    read: u64,
}

fn point(op: &Call, g: &Opened, budget: u64, threads: Option<NonZeroUsize>) -> Option<Point> {
    let p = planner::plan(
        op,
        &g.facts,
        &g.machine,
        &request(Some(budget), threads, None, None),
    )
    .ok()?;
    let read = p
        .phases()
        .iter()
        .filter_map(|ph| ph.bytes_read.map(|e| e.value))
        .sum();
    Some(Point {
        budget,
        fits: p.fits(),
        regime: p.regime(),
        threads: p.threads().get(),
        peak: p.peak_bytes(),
        read,
    })
}

/// Plans `op` on `graph` at budgets 1% apart, from the smallest that fits to twice the
/// smallest that runs in memory (or the machine's memory, if lower), and checks each
/// step: the smallest budget a refusal names fits, a plan that fits still fits at a
/// larger budget, its peak stays within its budget and the bytes it reads do not grow.
/// Returns the smallest budget, the in-memory need, the switches of regime or thread
/// count, every violation, and as findings the steps where the thread count falls.
///
/// # Errors
///
/// The graph file cannot be opened.
pub fn sweep(graph: &Path, op: Op, threads: Option<NonZeroUsize>) -> Result<Value, String> {
    let g = open(graph, &Memory::from(Arc::new(budget(u64::MAX))))?;
    let op = op.operation();
    let ceiling = g.machine.memory.map_or(u64::MAX, |m| m.total());
    let at = |b: u64| point(&op, &g, b.min(ceiling), threads);
    let mut record = json!({ "graph": graph.display().to_string(), "op": op.name() });
    let first = planner::plan(
        &op,
        &g.facts,
        &g.machine,
        &request(Some(1), threads, None, None),
    )
    .map_err(|r| r.message)?;
    // A smallest budget above this machine's memory names a larger machine (P-15).
    let Some(smallest) = first
        .refusal()
        .and_then(|r| r.shortfall?.smallest_budget_bytes)
        .filter(|&s| s <= ceiling)
    else {
        record["refusal"] = first.refusal().map_or(Value::Null, refusal_json);
        return Ok(record);
    };
    let mut points = Vec::new();
    let mut b = smallest;
    let mut in_memory = None;
    while let Some(p) = at(b) {
        if in_memory.is_none() && p.fits && p.regime == Regime::InMemory {
            in_memory = Some(b);
        }
        points.push(p);
        let end = in_memory.map_or(ceiling, |m| m.saturating_mul(2).min(ceiling));
        if b >= end {
            break;
        }
        b = (b + b.div_ceil(100)).min(end);
    }
    let mut violations = Vec::new();
    if points.first().is_none_or(|p| !p.fits) {
        violations.push(json!({"from": smallest, "to": smallest, "what": "the smallest budget a refusal names does not fit"}));
    }
    let mut switches = Vec::new();
    let mut findings = Vec::new();
    for w in points.windows(2) {
        let (a, z) = (w[0], w[1]);
        let mut bad =
            |what: &str| violations.push(json!({"from": a.budget, "to": z.budget, "what": what}));
        if a.fits && !z.fits {
            bad("a plan that fits is refused at a larger budget");
        }
        if a.fits && z.fits && z.threads < a.threads {
            findings.push(json!({"from": a.budget, "to": z.budget, "what": format!(
                "the thread count falls from {} to {} as the budget grows", a.threads, z.threads)}));
        }
        if a.fits && z.fits && z.read > a.read {
            bad("the bytes read grow with the budget");
        }
        if (a.regime, a.threads, a.fits) != (z.regime, z.threads, z.fits) {
            switches.push(json!({
                "below": a.budget,
                "above": z.budget,
                "from": {"regime": regime_name(a.regime), "threads": a.threads, "fits": a.fits},
                "to": {"regime": regime_name(z.regime), "threads": z.threads, "fits": z.fits},
            }));
        }
    }
    for p in points.iter().filter(|p| p.fits && p.peak > p.budget) {
        violations.push(json!({"from": p.budget, "to": p.budget, "what": "the estimated peak is above the budget"}));
    }
    record["smallest_bytes"] = json!(smallest);
    record["in_memory_bytes"] = json!(in_memory);
    record["machine_bytes"] = json!(g.machine.memory.map(|m| m.total()));
    record["steps"] = json!(points.len());
    record["switches"] = json!(switches);
    record["violations"] = json!(violations);
    record["findings"] = json!(findings);
    Ok(record)
}
