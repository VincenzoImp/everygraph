// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The whole-graph algorithms of `docs/api-sketch.md` § 3.2, each planned by
//! `everygraph_engine::planner::plan` and carried out by `run::execute` on the lists
//! the file holds (`run` says which each reads), in the session of its graph.
//!
//! The streamed regime reads the data part by positional reads of the file; the other
//! regimes read the memory map.
//!
//! A result on the whole graph of a file is looked up in the file before it is computed
//! and kept there after (`docs/api-sketch.md` § 2.8). The lookup reads the file's table
//! of contents again, by positional reads, since a result committed after the graph was
//! opened lies beyond the range it maps.

use std::num::NonZeroUsize;
use std::path::Path;

use arrow_array::ArrayRef;
use arrow_array::types::{Float32Type, Float64Type, Int64Type, UInt32Type, UInt64Type};
use everygraph_core::{Budget, ByteSource, Memory, MemoryAccountant, MemoryProbe, Reservation};
use everygraph_engine::hints::Hints;
use everygraph_engine::planner::{self, Machine, Origin, Request};
use everygraph_engine::run::{self, Call, Column, Lists, RunError, Session, Table};
use everygraph_format::adjacency::AdjacencyEvents;
use everygraph_format::container::{Container, Provenance, Section, Writer};
use everygraph_ingest::build::OUT_DATA;
use everygraph_ingest::graph::OpenError;
use everygraph_kernels::operation::Rep;
use everygraph_kernels::result::{Fact, is_valid};

use crate::error::{self, Failure};
use crate::graph::{self, Shared};
use crate::run::{Event, Events};
use crate::source::Bytes;
use crate::table;

/// A value the result's `meta` gains.
pub(crate) enum Extra {
    Count(u64),
    Real(f64),
    Flag(bool),
}

/// What a call returns: its columns after `node`, the identifier columns after those,
/// and what its `meta` gains.
pub(crate) struct Computed {
    pub(crate) columns: Vec<(&'static str, Vec<ArrayRef>)>,
    pub(crate) ids: Vec<(&'static str, Vec<u32>)>,
    pub(crate) extra: Vec<(&'static str, Extra)>,
}

/// How a call was asked to run (`docs/api-sketch.md` § 2.4): the budget and the most
/// threads, each with where it came from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked {
    pub(crate) memory: Option<(u64, Origin)>,
    pub(crate) threads: Option<(NonZeroUsize, Origin)>,
}

/// Where a setting came from, as the package names it.
pub(crate) fn origin(name: &str) -> Origin {
    match name {
        "argument" => Origin::Argument,
        "graph" => Origin::Graph,
        "environment" => Origin::Environment,
        _ => Origin::Default,
    }
}

/// What the machine has (P-2): the cores and the memory this process may use, and the
/// storage of `dir`.
fn machine(dir: Option<&Path>) -> Machine {
    Machine {
        cores: everygraph_io::physical_cores(),
        hardware_threads: std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN),
        memory: everygraph_io::ProcMemoryProbe::new().probe().ok(),
        storage: dir.and_then(everygraph_io::storage),
        pages: everygraph_io::PAGES.rounding(),
    }
}

/// The events of an adjacency, opened, with the reservation that holds them.
type Opened<'a> = (AdjacencyEvents<'a>, Reservation);

/// The data parts of a graph's adjacencies, the file's results as they are now, and the
/// events of the entries that an operation counts, opened in the graph's budget.
pub(crate) struct Parts<'a> {
    results: Option<Container<Bytes>>,
    out: Section<'a, Bytes>,
    inn: Option<Section<'a, Bytes>>,
    events: [Option<Opened<'a>>; 2],
}

impl<'a> Parts<'a> {
    /// The parts of `g` that `op` reads.
    pub(crate) fn of(g: &'a Shared, op: &Call) -> Result<Self, Failure> {
        let file = g.file();
        let counted = op
            .needs(file.directed())
            .is_ok_and(|n| n.reads(Rep::Events));
        let open = |events: Result<Option<Opened<'a>>, OpenError>| {
            events.map_err(|e| match e {
                OpenError::Budget(refused) => error::budget(&refused, g.budget_bytes()),
                other => Failure::new("CorruptFile").text("why", other),
            })
        };
        let corrupt = |name, e: &dyn std::fmt::Display| {
            Failure::new("CorruptFile")
                .text("section", name)
                .text("why", e)
        };
        // A file replaced by another graph keeps no result of this one.
        let results = g
            .path()
            .and_then(|p| everygraph_io::FileSource::open(p).ok())
            .and_then(|s| Container::open(Bytes::Read(s)).ok())
            .filter(|c| {
                matches!(
                    (c.graph_identity(), file.container().graph_identity()),
                    (Ok(a), Ok(b)) if a == b
                )
            });
        Ok(Self {
            results,
            out: file.data().map_err(|e| corrupt("adjacency.out", &e))?,
            inn: match file.in_index() {
                Some(_) => Some(file.in_data().map_err(|e| corrupt("adjacency.in", &e))?),
                None => None,
            },
            events: if counted {
                [
                    open(file.events(g.memory()))?,
                    open(file.in_events(g.memory()))?,
                ]
            } else {
                [None, None]
            },
        })
    }

    /// Bytes the graph's budget holds for the events.
    fn held(&self) -> u64 {
        self.events.iter().flatten().map(|(_, r)| r.bytes()).sum()
    }

    /// The lists of `g` as `run::execute` reads them.
    pub(crate) fn lists(&'a self, g: &'a Shared) -> Lists<'a, Bytes> {
        let file = g.file();
        Lists {
            file: self.results.as_ref().unwrap_or(file.container()),
            index: file.index(),
            data: &self.out,
            inn: file
                .in_index()
                .zip(self.inn.as_ref())
                .map(|(i, d)| (i, d as &(dyn ByteSource + Sync))),
            events: [0, 1].map(|i| self.events[i].as_ref().map(|(e, _)| e)),
            directed: file.directed(),
        }
    }
}

/// The plan of `op` on `g` as `asked`, for `session`, the graph's session.
///
/// # Errors
///
/// A usage error for a budget above the machine (P-16), with the refusal's document;
/// a damaged file.
pub(crate) fn plan(
    g: &Shared,
    op: &Call,
    parts: &Parts<'_>,
    session: &Session,
    asked: Asked,
) -> Result<planner::Plan, Failure> {
    let file = g.file();
    let mut facts = g.facts().clone();
    facts.hints = Hints::of(parts.lists(g).file, file.directed(), file.nodes())
        .map_err(|e| failure(op, RunError::Stored(e), 0))?;
    facts.held += parts.held();
    let results = parts.lists(g).file;
    facts.kept =
        run::kept(results, op, file.directed(), file.nodes()).map_err(|e| failure(op, e, 0))?;
    // A call plans against what the process's ledger has left, beside what this graph
    // and its session hold already, which the plan counts (ADR 0031, "Promise 2").
    // A budget asked for above the process's raises it once the plan fits.
    let root = graph::root();
    let (budget, from) = asked.memory.unwrap_or((root.limit(), Origin::Default));
    // The plan counts the process's part of the reserve, which the root holds already.
    let room = root.limit().max(budget).saturating_sub(root.used())
        + g.held()
        + session.held_bytes()
        + everygraph_core::PROCESS_RESERVE;
    let request = Request {
        memory: Some((budget.min(room), from)),
        threads: asked.threads,
        ..Request::default()
    };
    let request = session.request(&parts.lists(g), request);
    let dir = g.path().and_then(Path::parent);
    planner::plan(op, &facts, &machine(dir), &request)
        .map_err(|r| Failure::new("UsageError").text("document", r.to_json()))
}

/// The budget of the run of `plan` and its claim on the process's ledger: what the
/// plan's ledger and its peak leave beside what the graph holds in its own budget and
/// what `session` keeps beside the run. The limit leaves out the reserve, which no
/// ledger counts. The claim keeps the call's part of it, its threads and page tables,
/// so that the process's ledger holds it for the call; the process's own part is held
/// once by the root ([`graph::root`]).
pub(crate) fn budget_of(
    g: &Shared,
    plan: &planner::Plan,
    parts: &Parts<'_>,
    session: &Session,
) -> (u64, u64) {
    let beside = g.facts().held + parts.held() + session.held_beside(plan);
    let limit = plan.ledger().saturating_sub(beside);
    let claim = plan
        .peak_bytes()
        .saturating_sub(beside + everygraph_core::PROCESS_RESERVE);
    (limit, claim)
}

/// Bytes the process's ledger holds for other graphs and other calls than `g` and its
/// session, beside the process's own part of the reserve.
pub(crate) fn held_elsewhere(g: &Shared, session: &Session) -> u64 {
    let own = g.held() + session.held_bytes() + everygraph_core::PROCESS_RESERVE;
    graph::root().used().saturating_sub(own)
}

/// Runs `plan` on `g` within `memory`, the accountant of `budget`, in `session`, sending
/// a phase event to `events` as each phase begins; keeps a result computed on the whole
/// graph of a file in it, with its time and its budget's peak among the facts of its run.
/// Returns the result and, when it could not be kept, why.
pub(crate) fn execute(
    g: &Shared,
    plan: &planner::Plan,
    parts: &Parts<'_>,
    session: &mut Session,
    (budget, memory): (&Budget, &Memory),
    events: &Events,
) -> Result<(Computed, Option<String>), Failure> {
    let started = now();
    let ran = std::time::Instant::now();
    let op = plan.call();
    let begin = |p: &planner::Phase| events.send(Event::Begin(p.name, None));
    let fail = |e| failure(op, e, plan.budget());
    // A stream reads the data part by positional reads of the file, not through the map.
    let streamed = match &parts.results {
        Some(file) if plan.regime() == planner::Regime::Streamed => {
            Some(file.section(OUT_DATA).map_err(|e| {
                Failure::new("CorruptFile")
                    .text("section", OUT_DATA)
                    .text("why", e)
            })?)
        }
        _ => None,
    };
    let lists = parts.lists(g);
    let lists = match &streamed {
        Some(data) => Lists { data, ..lists },
        None => lists,
    };
    let mut output = run::execute(plan, &lists, memory, session, &begin).map_err(fail)?;
    if !plan.kept() {
        output.run.wall_ns = u64::try_from(ran.elapsed().as_nanos()).ok();
        output.run.measured(&budget.report());
    }
    let unkept = match g.path() {
        Some(path) if plan.stored() && !plan.kept() => {
            keep(g, path, op, &output, started, memory).err()
        }
        _ => None,
    };
    let computed = computed(output, memory).map_err(fail)?;
    Ok((computed, unkept))
}

/// Nanoseconds since 1970-01-01 UTC, for provenance.
fn now() -> Option<i64> {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    i64::try_from(since.as_nanos()).ok()
}

/// Commits `output`, the result of `op` on the graph of `g`, to its file at `path`,
/// unless another process writes it or it holds another graph now; the reason it could
/// not.
fn keep(
    g: &Shared,
    path: &Path,
    op: &Call,
    output: &Table,
    started: Option<i64>,
    memory: &Memory,
) -> Result<(), String> {
    let sink = everygraph_io::FileSink::open(path).map_err(|e| e.to_string())?;
    let mut writer = Writer::update(sink).map_err(|e| e.to_string())?;
    let graph = g
        .file()
        .container()
        .graph_identity()
        .map_err(|e| e.to_string())?;
    if writer.graph_identity().ok() != Some(graph) {
        return Err(format!("{} holds another graph now", path.display()));
    }
    let about = Provenance {
        engine: format!("everygraph {}", env!("CARGO_PKG_VERSION")),
        started,
        finished: now(),
        ..Provenance::default()
    };
    let directed = g.file().directed();
    run::store(&mut writer, op, (graph, directed), &about, output, memory)
        .map_err(|e| e.to_string())?;
    writer.commit().map(drop).map_err(|e| e.to_string())
}

/// A plan's refusal: its error document, and for a budget the facts the package writes
/// its message from (story 8 of `docs/api-sketch.md`).
pub(crate) fn refused(r: &planner::Refusal, elsewhere: u64) -> Failure {
    let f = Failure::new("Refusal")
        .text("document", r.to_json())
        .count("held_elsewhere_bytes", elsewhere)
        .count("process_budget_bytes", graph::root().limit());
    match &r.shortfall {
        Some(s) => f
            .count("state_bytes", s.state_bytes)
            .text("what", s.what)
            .count("on_disk", u64::from(s.on_disk)),
        None => f,
    }
}

/// The refusal of a call whose plan fitted but whose `claim` the process's ledger no
/// longer has: other calls took it meanwhile, and hold `elsewhere` bytes.
pub(crate) fn claim_refused(plan: &planner::Plan, claim: u64, elsewhere: u64) -> Failure {
    error::budget(
        &everygraph_core::InsufficientBudget::new(
            plan.call().name(),
            claim,
            graph::root().available(),
        ),
        plan.budget(),
    )
    .count("held_elsewhere_bytes", elsewhere)
    .count("process_budget_bytes", graph::root().limit())
}

/// The failure of `op` within a budget of `budget` bytes.
fn failure(op: &Call, e: RunError, budget: u64) -> Failure {
    match e {
        RunError::Kernel(e) => error::kernel(op.name(), e, budget),
        RunError::Unsupported(why) => Failure::new("Unsupported")
            .text("operation", op.name())
            .text("reason", why),
        RunError::Stored(e) => Failure::new("CorruptFile")
            .text("section", "results")
            .text("why", e),
        RunError::Refused(r) => refused(&r, 0),
        RunError::Threads(e) => Failure::new("EverygraphError")
            .text("message", format!("Cannot start the threads: {e}.")),
    }
}

/// The table of `output`, its bitmaps of nulls held under `memory`, and what its `meta`
/// gains: the facts its kernel measured, by their names.
fn computed(output: Table, memory: &Memory) -> Result<Computed, RunError> {
    let mut out = Computed {
        columns: Vec::new(),
        ids: Vec::new(),
        extra: output
            .facts()
            .map(|(f, v)| {
                let value = match v {
                    Fact::Count(c) => Extra::Count(c),
                    Fact::Real(x) => Extra::Real(x),
                    Fact::Bool(b) => Extra::Flag(b),
                };
                (f.name, value)
            })
            .collect(),
    };
    for (spec, column, valid) in output.into_columns() {
        let name = spec.name;
        let valid = valid.as_ref();
        match column {
            // An absent node is NULL in either form.
            Column::Node(values) => {
                let ids = (0..values.len())
                    .map(|v| {
                        if is_valid(valid, v) {
                            values[v]
                        } else {
                            table::NULL
                        }
                    })
                    .collect();
                out.ids.push((name, ids));
            }
            Column::U32(values) => out.columns.push((
                name,
                table::lend_valid::<UInt32Type>(values, valid, memory)?,
            )),
            Column::U64(values) => out.columns.push((
                name,
                table::lend_valid::<UInt64Type>(values, valid, memory)?,
            )),
            Column::I64(values) => out
                .columns
                .push((name, table::lend_valid::<Int64Type>(values, valid, memory)?)),
            Column::F64(values) => out.columns.push((
                name,
                table::lend_valid::<Float64Type>(values, valid, memory)?,
            )),
            Column::F32(values) => out.columns.push((
                name,
                table::lend_valid::<Float32Type>(values, valid, memory)?,
            )),
            Column::Bool(_) => {
                return Err(RunError::Unsupported(
                    "a bool column cannot cross into Python yet",
                ));
            }
        }
    }
    Ok(out)
}
