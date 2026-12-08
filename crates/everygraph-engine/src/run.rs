// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Whole-graph operations by name, through their registry entries (ADR 0032): the key a
//! stored result is found by (`docs/spec/eg-container.md` § 6), and the run of an entry's
//! kernel on the lists of a graph file.
//!
//! [`stored`] finds a result in the graph file before it is computed, and [`store`]
//! keeps one there (`docs/api-sketch.md` § 2.8), when the entry's result says it is kept.
//!
//! The command line and Python run an operation in four calls: [`kept`] says whether
//! the file serves its result, [`crate::planner::plan`] decides how it runs (its
//! `to_json` is the plan document, its `refusal` the error before any work, both as
//! data that `everygraph-host` words), [`planner::Plan::admit`] takes its memory from
//! the process's ledger, and [`execute`] carries the plan out on its threads: it serves
//! the kept result by the same lookup, or builds the representations the plan names
//! (`crate::represent`) and runs the kernel, with a [`Session`] that keeps what was
//! built from one call to the next. A kernel that counts first says what it counted at
//! its checkpoint, where the run is planned again and continues on a claim lowered to
//! that plan, or is refused and gives back what it built (`docs/ux-contract.md` P-22).
//!
//! An undirected graph's out-lists are its lists. A directed graph's kernels read what
//! their entry's needs say (`docs/spec/graph-semantics.md` § 3): the in-lists, the
//! undirected projection merged from both, or the out-lists alone. In-lists that the file
//! does not hold are built from the out-lists when a call needs them.

use std::fmt;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use everygraph_core::par::{self, ThreadsError};
use everygraph_core::{
    AccessHint, ByteSink, ByteSource, Clock, InsufficientBudget, Memory, MemoryError, NodeArray,
    ReadError, ReadMode, ReadModes,
};
use everygraph_format::adjacency::{Adjacency, AdjacencyEvents, AdjacencyIndex};
use everygraph_format::columns::{
    Bits, ColumnReader as Stored, ColumnSpec as StoredSpec, ColumnType as StoredType, Fixed, Values,
};
use everygraph_format::container::{
    Container, ContainerError, FACTS, GraphIdentity, Provenance, ResultColumns, ResultKey, Section,
    Writer,
};
use everygraph_kernels::edge_map::{Compressed, EdgeMap, Error, Raw, Settings};
pub use everygraph_kernels::operation::Unsupported;
pub use everygraph_kernels::operation::{Call, KernelInput};
use everygraph_kernels::operation::{
    Checkpoint, Counted, DETERMINISTIC, KernelSource as Source, Representation, Shape,
};
pub use everygraph_kernels::result::{
    Column, ColumnSpec, Output, RunFacts, Schema, Table, Validity,
};
use everygraph_kernels::result::{Domain, ResultColumnType, regime_name};
use serde_json::{Value, json};

use crate::planner::{self, CannotRun, Request, Supply, Tier};
use crate::represent::{self, Encoded};

/// Why an operation did not run, as data: `everygraph-host` words it.
#[derive(Debug)]
pub enum RunError {
    /// The kernel failed.
    Kernel(Error),
    /// The operation cannot run on this graph; why.
    Unsupported(CannotRun),
    /// A stored result could not be read: the file is damaged.
    Stored(ContainerError),
    /// The plan does not fit its budget, or cannot run: [`execute`] did no work. Or the
    /// run does not fit with what it counted at its checkpoint ([`planner::RefusedAt`]): it
    /// holds nothing more, its session keeps what it kept before the run and nothing the
    /// run built, and the graph file is unchanged.
    Refused(Box<planner::Refusal>),
    /// The threads of the plan could not be started.
    Threads(ThreadsError),
}

/// A plain code and its data, for a log: `everygraph-host` words the error for people.
impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kernel(e) => e.fmt(f),
            Self::Unsupported(c) => write!(f, "Unsupported {}", c.code()),
            Self::Stored(e) => e.fmt(f),
            Self::Refused(r) => write!(f, "{} {}", r.error, r.why),
            Self::Threads(e) => e.fmt(f),
        }
    }
}

impl From<ContainerError> for RunError {
    fn from(e: ContainerError) -> Self {
        Self::Stored(e)
    }
}

impl std::error::Error for RunError {}

impl From<Error> for RunError {
    fn from(e: Error) -> Self {
        Self::Kernel(e)
    }
}

impl From<MemoryError> for RunError {
    fn from(e: MemoryError) -> Self {
        Self::Kernel(Error::Memory(e))
    }
}

/// Why `call` cannot run on a graph that is `directed` or not, whatever the lists it is
/// given, with the way forward its entry declares; `None` if it can.
#[must_use]
pub fn unsupported(call: &Call, directed: bool) -> Option<Unsupported> {
    call.needs(directed).err()
}

/// The key the result of `call` on the graph `graph`, `directed` or not, is kept under:
/// every run is deterministic, and the key describes the columns of the result the file
/// keeps.
///
/// # Errors
///
/// As [`ResultKey::with`], for a parameter the key cannot hold.
pub fn key(call: &Call, graph: GraphIdentity, directed: bool) -> Result<ResultKey, ContainerError> {
    described(call, graph, &kept_schema(call, directed))
}

/// The key of the result of `call` on `graph`, of `schema`.
fn described(
    call: &Call,
    graph: GraphIdentity,
    schema: &Schema,
) -> Result<ResultKey, ContainerError> {
    // The key's own field holds whether the result is deterministic.
    call.parameters()
        .into_iter()
        .filter(|(name, _)| *name != DETERMINISTIC)
        .try_fold(
            ResultKey::new(
                graph,
                call.name(),
                call.entry().version,
                call.deterministic(),
            )?,
            |key, (name, value)| key.with(name, &value),
        )?
        .describe(
            schema.domain,
            schema.columns.iter().map(|c| (c.name, c.role())),
        )
}

/// The result `call` gives on a graph that is `directed` or not, as the file keeps it.
fn kept_schema(call: &Call, directed: bool) -> Schema {
    call.result(Shape {
        directed,
        in_lists: false,
    })
}

/// The adjacency of a graph file, as [`execute`] reads it.
#[expect(
    missing_debug_implementations,
    reason = "a set of borrows; the data parts have no `Debug`"
)]
pub struct FileAdjacency<'a, S: ByteSource> {
    /// The graph file: its identity, and its kept results.
    pub file: &'a Container<S>,
    /// The index of its out-adjacency.
    pub index: &'a AdjacencyIndex,
    /// The data part, held in memory: a memory map or a buffer.
    pub data: &'a (dyn ByteSource + Sync),
    /// The data part in its file, which a streamed plan reads in the plan's read mode
    /// ([`planner::Plan::read_mode`]); `None` for a graph in memory, which a streamed
    /// plan reads from `data`.
    pub stream: Option<&'a dyn ReadModes>,
    /// The index and data part of the in-adjacency of a directed graph, when the file
    /// holds one, held in memory: the streamed regime reads the out-lists only.
    pub inn: Option<(&'a AdjacencyIndex, &'a (dyn ByteSource + Sync))>,
    /// The events of the entries of the out- and of the in-adjacency, when some pair
    /// repeats; `None`: every entry is one edge. A call that reads weights counts them.
    pub events: [Option<&'a AdjacencyEvents<'a>>; 2],
    /// Whether the graph is directed.
    pub directed: bool,
}

/// What a sequence of operations on one graph keeps from one to the next: the
/// representations its plans built (`crate::represent`), each in the budget it was built
/// in. They belong to one graph, by its identity: on another graph they are dropped.
#[derive(Debug, Default)]
pub struct Session {
    graph: Option<GraphIdentity>,
    raw: Option<Raw<'static>>,
    inn: Option<Encoded>,
    projection: Option<Encoded>,
}

impl Session {
    /// A session with nothing run yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `request`, with what the planner must know of this session on the graph of
    /// `lists`: the bytes each representation it keeps holds, of this graph or of
    /// another.
    #[must_use]
    pub fn request<S: ByteSource>(
        &self,
        lists: &FileAdjacency<'_, S>,
        request: Request,
    ) -> Request {
        let same = self.graph.is_some() && self.graph == lists.file.graph_identity().ok();
        let held = self.held().map(|(rep, bytes)| planner::Held {
            rep,
            bytes,
            usable: same,
        });
        Request {
            held: held.collect(),
            ..request
        }
    }

    /// What it keeps, and the bytes of each.
    pub fn held(&self) -> impl Iterator<Item = (Representation, u64)> + '_ {
        let raw = self.raw.as_ref().map(|r| (Representation::Raw, r.held()));
        let inn = self
            .inn
            .as_ref()
            .map(|e| (Representation::InLists, e.held()));
        let projection = self
            .projection
            .as_ref()
            .map(|e| (Representation::Projection, e.held()));
        raw.into_iter().chain(inn).chain(projection)
    }

    /// Bytes it holds in all.
    #[must_use]
    pub fn held_bytes(&self) -> u64 {
        self.held().map(|(_, bytes)| bytes).sum()
    }

    /// The session, emptied when it belongs to another graph than `graph`, or when the
    /// graph has no identity to tell.
    fn on(&mut self, graph: Option<GraphIdentity>) -> &mut Self {
        if graph.is_none() || self.graph != graph {
            *self = Self {
                graph,
                ..Self::default()
            };
        }
        self
    }

    /// Drops what `plan` drops.
    pub(crate) fn drop_for(&mut self, plan: &planner::Plan) {
        if plan.drops(Representation::Raw) {
            self.raw = None;
        }
        if plan.drops(Representation::InLists) {
            self.inn = None;
        }
        if plan.drops(Representation::Projection) {
            self.projection = None;
        }
    }

    /// Drops what it keeps beside the run of `plan`: every representation the run does
    /// not read.
    fn drop_beside(&mut self, plan: &planner::Plan) {
        if !plan.reads_kept(Representation::Raw) {
            self.raw = None;
        }
        if !plan.reads_kept(Representation::InLists) {
            self.inn = None;
        }
        if !plan.reads_kept(Representation::Projection) {
            self.projection = None;
        }
    }

    /// Which representations it keeps: the raw copy, the in-lists, the projection.
    fn keeps(&self) -> [bool; 3] {
        [
            self.raw.is_some(),
            self.inn.is_some(),
            self.projection.is_some(),
        ]
    }

    /// Drops what it did not keep when `kept` was taken ([`Session::keeps`]): what a
    /// run built since.
    fn drop_built(&mut self, [raw, inn, projection]: [bool; 3]) {
        if !raw {
            self.raw = None;
        }
        if !inn {
            self.inn = None;
        }
        if !projection {
            self.projection = None;
        }
    }
}

/// Carries out `plan`, made with [`Session::request`] on `lists`, within `memory`, on
/// `plan.threads()` threads: it serves a kept result through [`stored`], with the facts
/// of the run that made it, or builds the representations the plan names and runs the
/// kernel on the plan's tier with its settings and the advice of each phase, calling
/// `begin` with each phase as it starts. It drops what the session holds first when the
/// plan says so, or when it is of another graph; it keeps what the run builds in
/// `session`. A result it computes carries the facts the plan knows (the regime, the
/// threads, the estimate of what its own budget holds, [`planner::Plan::run_bytes`]), the
/// passes its kernel made and the bytes its stream read;
/// with `clock`, started when the call took its graph's session, also the times of
/// `docs/ux-contract.md` P-20: the fixed cost before the first phase, the wall time, the
/// processor time of the threads of the call's pool from the first phase on, and the
/// time its stream waited for reads. The clock is read on each thread of the pool when
/// the first phase begins and at the end, and twice per read of a stream, never per
/// list. Its budget's peak is the caller's to add.
///
/// A kernel whose entry declares a checkpoint says there what it counted: the run is
/// planned again with it ([`planner::Plan::counted`]). When that plan fits, the run
/// continues with that plan's figure as the estimate, and the claim of `memory` on the
/// process's ledger is lowered to its peak. When it does not, the run is refused there.
///
/// A run that fails, at its checkpoint or at any reservation that is refused, or that
/// panics, leaves no trace: the session drops what the run built, so the ledger holds
/// what it held before the call once the caller drops its grant. A run refused at its
/// checkpoint also drops what the session kept beside it, which the budget its refusal
/// names does not count.
///
/// # Errors
///
/// [`RunError::Refused`] for a plan that does not fit, for a run that does not fit with
/// what it counted at its checkpoint, and for a kept result that the file no longer
/// serves; [`RunError::Threads`]; [`RunError::Kernel`] with
/// [`Error::Invalid`] when a data part is not in memory and the plan does not stream
/// it; the errors of [`run`] and [`stored`].
pub fn execute<S: ByteSource + Sync>(
    plan: &planner::Plan,
    lists: &FileAdjacency<'_, S>,
    memory: &Memory,
    session: &mut Session,
    begin: &(dyn Fn(&planner::Phase) + Sync),
    clock: Option<&dyn Clock>,
) -> Result<Table, RunError> {
    execute_then(plan, lists, memory, session, begin, clock, Ok)
}

/// [`execute`], then `finish` on its table, as one run: `finish` is what the host does
/// with the result before the call returns, within `memory` (the bitmaps of the columns
/// it hands out). When `finish` fails or panics the run has failed, and leaves no trace.
///
/// # Errors
///
/// Those of [`execute`], and the error of `finish`.
pub fn execute_then<S: ByteSource + Sync, T>(
    plan: &planner::Plan,
    lists: &FileAdjacency<'_, S>,
    memory: &Memory,
    session: &mut Session,
    begin: &(dyn Fn(&planner::Phase) + Sync),
    clock: Option<&dyn Clock>,
    finish: impl FnOnce(Table) -> Result<T, RunError>,
) -> Result<T, RunError> {
    let call = plan.call();
    if let Some(refusal) = plan.refusal() {
        return Err(RunError::Refused(Box::new(refusal.clone())));
    }
    let session = session.on(lists.file.graph_identity().ok());
    session.drop_for(plan);
    // A run that fails gives back every reservation it made (P-22): also what it built
    // for the session to keep.
    let mut built = Built {
        kept: session.keeps(),
        session,
        completed: false,
    };
    let gate = Gate {
        plan,
        memory,
        kept: built.session.held_bytes(),
        counted: OnceLock::new(),
    };
    let work = |session: &mut Session| {
        if plan.kept() {
            let nodes = lists.index.nodes();
            return stored(lists.file, call, lists.directed, nodes, memory)?
                .ok_or_else(|| RunError::Refused(Box::new(planner::Refusal::not_kept(call))));
        }
        // The processor time of the call's own pool, so that other work in the process
        // is not counted: `with_threads` makes a pool for the call.
        let read = |c: &dyn Clock| (c.now_ns(), par::sum_over_threads(|| c.thread_cpu_ns()));
        let mut first = None;
        let mut began = |p: &planner::Phase| {
            if first.is_none() {
                first = clock.map(read);
            }
            begin(p);
        };
        // A run that did not fit with what it counted is refused at its checkpoint, and
        // its session drops what it kept beside the run: the budget the refusal names
        // counts none of it.
        let ran = match compute(plan, lists, memory, session, &mut began, clock, &gate) {
            Ok(ran) => ran,
            Err(e) => {
                let Some(refusal) = gate.refusal() else {
                    return Err(e);
                };
                session.drop_beside(plan);
                return Err(RunError::Refused(refusal));
            }
        };
        // The estimate counts what the peak of the run's budget measures (P-9).
        let estimate = gate.counted.get().unwrap_or(plan).run_bytes();
        let shape = Shape {
            directed: lists.directed,
            in_lists: plan.in_lists().is_some(),
        };
        let mut table = Table::new(call.result(shape), ran.output, lists.index.nodes())?;
        let end = clock.map(read);
        let cpu = match (first, end) {
            (Some((_, Some(a))), Some((_, Some(b)))) => Some(b.saturating_sub(a)),
            _ => None,
        };
        table.run = RunFacts {
            regime: Some(plan.regime()),
            read_mode: Some(ran.reads.mode),
            bytes_read: ran.reads.bytes,
            read_ns: ran.reads.ns,
            passes: Some(ran.passes),
            fixed_ns: first.map(|(wall, _)| wall),
            wall_ns: end.map(|(wall, _)| wall),
            cpu_ns: cpu,
            threads: u32::try_from(plan.threads().get()).ok(),
            estimate: Some(estimate),
            ..RunFacts::default()
        };
        Ok(table)
    };
    let table = par::with_threads(plan.threads(), || work(&mut *built.session))
        .map_err(RunError::Threads)??;
    let out = finish(table)?;
    built.completed = true;
    Ok(out)
}

/// What a run builds for its session: dropped again unless the run completed, also
/// when the run unwinds.
struct Built<'a> {
    session: &'a mut Session,
    /// What the session kept when the run began ([`Session::keeps`]).
    kept: [bool; 3],
    completed: bool,
}

impl Drop for Built<'_> {
    fn drop(&mut self) {
        if !self.completed {
            self.session.drop_built(self.kept);
        }
    }
}

/// The checkpoint of the run of `plan` in `memory`, whose session kept `kept` bytes when
/// the run began: the plan of the same run with what its kernel counted, once it has.
#[derive(Debug)]
struct Gate<'a> {
    plan: &'a planner::Plan,
    memory: &'a Memory,
    kept: u64,
    counted: OnceLock<planner::Plan>,
}

impl Gate<'_> {
    /// The refusal at the checkpoint, when the run did not fit with what it counted.
    fn refusal(&self) -> Option<Box<planner::Refusal>> {
        let refusal = self.counted.get()?.refusal()?;
        Some(Box::new(refusal.clone()))
    }
}

impl Checkpoint for Gate<'_> {
    /// When the plan of the run with what it counted fits, lowers the run's claim to
    /// it. When it does not, the error says by how much: the engine reports the plan's
    /// refusal in its place.
    ///
    /// The run is planned beside all that its session keeps: a run under way drops
    /// nothing, and the budget of its own ledger was set when it was admitted. A run
    /// that does not fit there is refused, and its session then drops what it kept
    /// beside the run. So the refusal is that of the run alone, with the exact smallest
    /// budget. Where the run alone fits the budget, only a count above the entry's bound
    /// brought it here (statistics that lie): the refusal is that of the run beside what
    /// was kept, a budget that works, and names no smallest budget.
    fn reached(&self, counted: Counted<'_>) -> Result<(), InsufficientBudget> {
        let mut first = false;
        let exact = self.counted.get_or_init(|| {
            first = true;
            let beside = self.plan.counted(counted);
            if beside.fits() {
                return beside;
            }
            let alone = self.plan.counted_alone(counted);
            if alone.fits() {
                beside.works_not_smallest()
            } else {
                alone
            }
        });
        debug_assert!(
            first || exact.counts() == Some(counted),
            "a run reaches its checkpoint once"
        );
        if exact.fits() {
            if first {
                exact.trim(self.memory, self.kept);
            }
            return Ok(());
        }
        let available = self.memory.available();
        let short = exact.peak_bytes().saturating_sub(exact.budget());
        Err(InsufficientBudget::new(
            exact.call().name(),
            available.saturating_add(short),
            available,
        ))
    }
}

/// How a run read its edges: the read mode its stream got, the bytes it read, and the
/// time it waited for reads by the caller's clock; `None` when it read them in place.
struct Reads {
    mode: ReadMode,
    bytes: Option<u64>,
    ns: Option<u64>,
}

/// In place, through a memory map or from memory.
const IN_PLACE: Reads = Reads {
    mode: ReadMode::Mapped,
    bytes: None,
    ns: None,
};

/// What [`compute`] gives: the kernel's output, how it read its edges, and the passes it
/// made.
struct Ran {
    output: Output,
    reads: Reads,
    passes: u64,
}

/// A stream's data part whose reads `clock` times: the wall time during which at least
/// one read is under way, so that readers that wait together count once.
///
/// No lock: `state` holds the reads under way (the top [`READS`] bits) and a time in
/// nanoseconds (the rest): the start of the busy interval while reads are under way,
/// else the end of the last one. A read costs two clock readings, two loads and two
/// compare-and-swaps when no other read races it, and one more atomic add when it ends
/// an interval.
struct Timed<'a> {
    data: &'a (dyn ByteSource + Sync),
    clock: &'a dyn Clock,
    state: AtomicU64,
    /// The wall time so far with a read under way, in closed intervals.
    ns: AtomicU64,
    /// Set when a reading did not fit [`TIME`]: the read time is then not known.
    lost: AtomicBool,
}

/// Bits of [`Timed::state`] that count reads under way: one per thread at most.
const READS: u32 = 16;
/// The time bits of [`Timed::state`]: 2^48 ns, about 78 hours.
const TIME: u64 = (1 << (64 - READS)) - 1;
/// One read under way in [`Timed::state`].
const ONE: u64 = 1 << (64 - READS);

impl<'a> Timed<'a> {
    fn new(data: &'a (dyn ByteSource + Sync), clock: &'a dyn Clock) -> Self {
        Self {
            data,
            clock,
            state: AtomicU64::new(0),
            ns: AtomicU64::new(0),
            lost: AtomicBool::new(false),
        }
    }

    /// The wall time so far with a read under way; `None` if a reading passed [`TIME`].
    fn ns(&self) -> Option<u64> {
        (!self.lost.load(Ordering::Relaxed)).then(|| self.ns.load(Ordering::Relaxed))
    }

    /// The time now, as [`Timed::state`] holds it.
    fn now(&self) -> u64 {
        let now = self.clock.now_ns();
        if now > TIME {
            self.lost.store(true, Ordering::Relaxed);
        }
        now & TIME
    }

    /// Starts a read: the interval starts with it when no read is under way, and not
    /// before the end of the last one, whose clock reading may be later than this one.
    fn begin(&self) -> Reading<'_, 'a> {
        let now = self.now();
        self.state.update(Ordering::AcqRel, Ordering::Acquire, |s| {
            if s < ONE {
                ONE | now.max(s)
            } else {
                debug_assert!(s < !TIME, "more reads under way than threads");
                s + ONE
            }
        });
        Reading(self)
    }

    /// Ends a read: the last one under way closes the interval.
    fn end(&self) {
        let now = self.now();
        let close = |s: u64| (s >> (64 - READS) == 1).then(|| now.max(s & TIME));
        let s = self.state.update(Ordering::AcqRel, Ordering::Acquire, |s| {
            close(s).unwrap_or(s - ONE)
        });
        if let Some(end) = close(s) {
            self.ns.fetch_add(end - (s & TIME), Ordering::Relaxed);
        }
    }
}

/// A read of a [`Timed`] under way, ended when dropped, so that a read that fails or
/// panics still closes its interval.
struct Reading<'t, 'a>(&'t Timed<'a>);

impl Drop for Reading<'_, '_> {
    fn drop(&mut self) {
        self.0.end();
    }
}

impl ByteSource for Timed<'_> {
    fn len(&self) -> u64 {
        self.data.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        let _reading = self.begin();
        self.data.read_at(offset, buf)
    }

    fn as_slice(&self) -> Option<&[u8]> {
        self.data.as_slice()
    }

    fn slice(&self, range: std::ops::Range<u64>) -> Option<&[u8]> {
        self.data.slice(range)
    }

    fn advise(&self, range: std::ops::Range<u64>, hint: AccessHint) {
        self.data.advise(range, hint);
    }
}

/// Runs `call` on the lists `source` of a graph that is `directed` or not, with
/// `weights` for its out-lists, in the run whose checkpoint is `gate`; also gives the
/// passes it made.
fn single<S: Source>(
    call: &Call,
    source: &S,
    directed: bool,
    weights: Option<&NodeArray<f64>>,
    memory: &Memory,
    settings: Settings,
    gate: &Gate<'_>,
) -> Result<(Output, u64), RunError> {
    EdgeMap::with(source, memory, settings, |p| {
        let lanes = KernelInput::out(&p, directed)
            .with_settings(settings)
            .with_checkpoint(gate)
            .weighted([weights, None]);
        Ok((run(call, &lanes, memory)?, p.scans()))
    })
}

/// Runs the kernel of `plan` on its tier: the raw copy of the out-lists, built first if
/// the plan builds it, or the compressed lists of `lists`, held in memory or streamed in
/// the plan's read mode, with the in-lists and the projection from the file, the
/// session, or built. `begin` is called as each phase starts; a stream's reads are timed
/// by `clock`; the kernel says what it counted to `gate`.
fn compute<S: ByteSource + Sync>(
    plan: &planner::Plan,
    lists: &FileAdjacency<'_, S>,
    memory: &Memory,
    session: &mut Session,
    begin: &mut dyn FnMut(&planner::Phase),
    clock: Option<&dyn Clock>,
    gate: &Gate<'_>,
) -> Result<Ran, RunError> {
    let (call, directed, settings) = (plan.call(), lists.directed, plan.settings());
    let counted = plan.needs().reads(Representation::Events);
    let file_inn = lists.inn.filter(|_| plan.in_lists() == Some(Supply::File));
    let advise = |hint| {
        lists.data.advise(0..lists.data.len(), hint);
        if let Some((_, data)) = file_inn {
            data.advise(0..data.len(), hint);
        }
    };
    let mut phases = plan.phases().iter();
    let mut next = |advice: bool| {
        let phase = phases.next();
        if let Some(p) = phase {
            begin(p);
            if advice {
                advise(p.advice);
            }
        }
        phase
    };
    if plan.tier() == Tier::Raw {
        if session.raw.is_none() || plan.builds_raw() {
            if plan.builds_raw() {
                next(true);
            }
            session.raw = None;
            let built = represent::decode(&adjacency(lists.index, lists.data)?, memory);
            advise(AccessHint::Normal);
            session.raw = Some(built?);
        }
        next(false);
        let source = session.raw.as_ref().ok_or(Error::Invalid("no raw copy"))?;
        let weights = edge_weights(counted, lists.events[0], memory)?;
        let (output, passes) = single(
            call,
            source,
            directed,
            weights.as_ref(),
            memory,
            settings,
            gate,
        )?;
        return Ok(Ran {
            output,
            reads: IN_PLACE,
            passes,
        });
    }
    if plan.regime() == planner::Regime::Streamed {
        // The stream advises its own reads, by phase. Opening it for direct reads opens
        // the file again: part of the fixed cost, before the first phase.
        let (data, mode) = match lists.stream {
            Some(part) if plan.read_mode() != ReadMode::Mapped => part.stream(plan.read_mode()),
            _ => (lists.data, ReadMode::Mapped),
        };
        next(false);
        let timed = clock
            .filter(|_| mode != ReadMode::Mapped)
            .map(|c| Timed::new(data, c));
        let data = timed
            .as_ref()
            .map_or(data, |t| t as &(dyn ByteSource + Sync));
        let source = Compressed::streamed(lists.index, data, plan.window())?;
        let weights = edge_weights(counted, lists.events[0], memory)?;
        let (output, passes) = single(
            call,
            &source,
            directed,
            weights.as_ref(),
            memory,
            settings,
            gate,
        )?;
        let reads = match mode {
            ReadMode::Mapped => IN_PLACE,
            _ => Reads {
                mode,
                bytes: Some(source.bytes_read()),
                ns: timed.as_ref().and_then(Timed::ns),
            },
        };
        return Ok(Ran {
            output,
            reads,
            passes,
        });
    }
    let out_lists = adjacency(lists.index, lists.data)?;
    if plan.in_lists() == Some(Supply::Build) {
        next(true);
        session.inn = None;
        let built = represent::transpose(&out_lists, memory);
        advise(AccessHint::Normal);
        session.inn = Some(built?);
    }
    let in_lists = match (plan.in_lists(), file_inn) {
        (Some(Supply::File), Some((index, data))) => Some(adjacency(index, data)?),
        (Some(Supply::Held | Supply::Build), _) => {
            session.inn.as_ref().map(Encoded::adjacency).transpose()?
        }
        _ => None,
    };
    if let Some(supply) = plan.projection() {
        if supply == Supply::Build {
            next(true);
            session.projection = None;
            let inn = in_lists
                .as_ref()
                .ok_or(Error::Invalid("a projection without in-lists"))?;
            let merged = represent::project(&out_lists, inn, memory);
            advise(AccessHint::Normal);
            session.projection = Some(merged?);
        }
        next(false);
        let projection = session
            .projection
            .as_ref()
            .ok_or(Error::Invalid("no projection"))?;
        let both = Compressed::new(projection.adjacency()?);
        let (output, passes) = single(call, &both, false, None, memory, settings, gate)?;
        return Ok(Ran {
            output,
            reads: IN_PLACE,
            passes,
        });
    }
    let out = Compressed::mapped(lists.index, lists.data)?;
    let (output, passes) = match &in_lists {
        Some(inn) => {
            next(true);
            let weights = [
                edge_weights(counted, lists.events[0], memory)?,
                edge_weights(counted, lists.events[1], memory)?,
            ];
            let back = match file_inn {
                Some((index, data)) => Compressed::mapped(index, data)?,
                None => Compressed::new(*inn),
            };
            let (mut output, passes) =
                EdgeMap::with_pair(&out, &back, memory, settings, |o, i| {
                    let lanes = KernelInput {
                        inn: Some(&i),
                        ..KernelInput::out(&o, directed)
                            .with_settings(settings)
                            .with_checkpoint(gate)
                            .weighted([weights[0].as_ref(), weights[1].as_ref()])
                    };
                    run(call, &lanes, memory).map(|output| (output, o.scans() + i.scans()))
                })??;
            if plan.needs().reads(Representation::Degrees) {
                let degrees = represent::projection_degrees(&out_lists, inn, memory)?;
                output
                    .columns
                    .push((Representation::DEGREE, Column::U32(degrees)));
            }
            (output, passes)
        }
        None => {
            next(true);
            let weights = edge_weights(counted, lists.events[0], memory)?;
            single(
                call,
                &out,
                directed,
                weights.as_ref(),
                memory,
                settings,
                gate,
            )?
        }
    };
    advise(AccessHint::Normal);
    Ok(Ran {
        output,
        reads: IN_PLACE,
        passes,
    })
}

/// The adjacency of `index` over `data`, held in memory.
fn adjacency<'a>(
    index: &'a AdjacencyIndex,
    data: &'a (dyn ByteSource + Sync),
) -> Result<Adjacency<'a>, Error> {
    let bytes = data
        .as_slice()
        .ok_or(Error::Invalid("the data part is not in memory"))?;
    Adjacency::new(index, bytes).map_err(Error::Format)
}

/// The weight of each entry, its number of edges from `events`, when the call `counts`
/// them and some pair repeats: written in parallel, each task decoding its own entries.
fn edge_weights(
    counts: bool,
    events: Option<&AdjacencyEvents<'_>>,
    memory: &Memory,
) -> Result<Option<NodeArray<f64>>, Error> {
    let Some(events) = events.filter(|_| counts) else {
        return Ok(None);
    };
    let entries = usize::try_from(events.entries())
        .map_err(|_| Error::Invalid("more entries than the address space"))?;
    events.check().map_err(Error::Format)?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of events, exact below 2^53"
    )]
    let w = NodeArray::try_from_chunks(memory, "pair weights", entries, |range| {
        events
            .multiplicities_from(range.start as u64)
            .expect("checked above")
            .map(|m| m as f64)
    })?;
    Ok(Some(w))
}

/// Runs `call` on `lanes` within `memory`, through its entry's kernel. On a directed
/// graph, a call that reads the projection gets it from the caller (as [`execute`]
/// merges it), as the lists of an undirected graph; a column of the projection's degrees
/// is the caller's too. A call that reads an edge property gets its values as the
/// lanes' weights.
///
/// # Errors
///
/// [`RunError::Unsupported`] as [`unsupported`] says, or when the lanes lack the in-lists,
/// the projection or the edge property the call needs; the kernel's errors.
pub fn run<S: Source>(
    call: &Call,
    lanes: &KernelInput<'_, '_, '_, S>,
    memory: &Memory,
) -> Result<Output, RunError> {
    let needs = call
        .needs(lanes.directed)
        .map_err(|u| RunError::Unsupported(CannotRun::Declared(u)))?;
    if lanes.directed && needs.requires_in() && lanes.inn.is_none() {
        return Err(RunError::Unsupported(CannotRun::LacksInLists));
    }
    if lanes.directed && needs.reads(Representation::Projection) {
        return Err(RunError::Unsupported(CannotRun::LacksProjection));
    }
    if needs.reads(Representation::Property) && lanes.weights[0].is_none() {
        return Err(RunError::Unsupported(CannotRun::LacksProperty));
    }
    Ok(call.run(lanes, memory)?)
}

/// The result of `call` on the graph of `file`, a graph of `nodes` nodes that is
/// `directed` or not, if the file keeps one: each column checked against its hash and
/// read into `memory`, with its validity and the facts of the run that made it. A
/// column of node ids may be stored as `uint32` or `uint64` (`eg-container.md` § 6).
///
/// # Errors
///
/// [`RunError::Stored`] for a result that is damaged, or whose columns are not of the
/// types its key's schema gives (a result the key names is the operation's);
/// [`RunError::Kernel`] with [`Error::Memory`] when its values do not fit the budget.
pub fn stored<S: ByteSource>(
    file: &Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
    memory: &Memory,
) -> Result<Option<Table>, RunError> {
    let Some(found) = find(file, call, directed, nodes)? else {
        return Ok(None);
    };
    let schema = kept_schema(call, directed);
    let unlike = ContainerError::InvalidResult("a stored result unlike its schema");
    let mut output = Output::default();
    for spec in schema.columns {
        let column = found.column(spec.name)?;
        let layout = column.layout();
        let wide_nodes = spec.ty == ResultColumnType::Node && layout.ty() == StoredType::UInt64;
        if (layout.ty() != stored_type(spec.ty) && !wide_nodes)
            || layout.nullable() != spec.nullable
        {
            return Err(unlike.into());
        }
        for section in ["arrow", "layout"] {
            file.verify(&format!("{}/{section}/{}", found.name(), spec.name))?;
        }
        let rows = usize::try_from(layout.rows())
            .map_err(|_| Error::Invalid("a result longer than the address space"))?;
        let read = column.open()?;
        let values = match spec.ty {
            ResultColumnType::Node if wide_nodes => {
                let wide: NodeArray<u64> = read_values(&read, rows, memory)?;
                // A null row stores 0; every other is a node of the graph.
                if wide.iter().any(|&v| v >= u64::from(nodes)) && nodes > 0 {
                    return Err(unlike.into());
                }
                let narrow = |v: usize| u32::try_from(wide[v]).unwrap_or(u32::MAX);
                Column::Node(NodeArray::try_from_fn(
                    memory,
                    "stored result",
                    rows,
                    narrow,
                )?)
            }
            ResultColumnType::Node => Column::Node(read_values(&read, rows, memory)?),
            ResultColumnType::U32 => Column::U32(read_values(&read, rows, memory)?),
            ResultColumnType::U64 => Column::U64(read_values(&read, rows, memory)?),
            ResultColumnType::I64 => Column::I64(read_values(&read, rows, memory)?),
            ResultColumnType::F32 => Column::F32(read_values(&read, rows, memory)?),
            ResultColumnType::F64 => Column::F64(read_values(&read, rows, memory)?),
            ResultColumnType::Bool => Column::Bool(read_bools(&read, rows, memory)?),
        };
        if spec.nullable {
            output
                .valid
                .push((spec.name, read_validity(&read, rows, memory)?));
        }
        output.columns.push((spec.name, values));
    }
    let table = Table::new(schema, output, nodes).map_err(|_| unlike)?;
    Ok(Some(table.recorded(found.facts())))
}

/// Rows read at a time for their validity.
const VALID_ROWS: usize = 1 << 12;

/// The format's type of a column of `ty`: node ids are written `uint32` below 2^32
/// nodes, which every graph of this version has.
fn stored_type(ty: ResultColumnType) -> StoredType {
    match ty {
        ResultColumnType::Node | ResultColumnType::U32 => StoredType::UInt32,
        ResultColumnType::U64 => StoredType::UInt64,
        ResultColumnType::I64 => StoredType::Int64,
        ResultColumnType::F32 => StoredType::Float32,
        ResultColumnType::F64 => StoredType::Float64,
        ResultColumnType::Bool => StoredType::Bool,
    }
}

/// The `rows` values of `column`; a null row reads as the zero it stores.
fn read_values<T: Fixed + Default + Send>(
    column: &Stored<'_, &Section<'_, impl ByteSource>>,
    rows: usize,
    memory: &Memory,
) -> Result<NodeArray<T>, RunError> {
    let mut values = NodeArray::try_from_fn(memory, "stored result", rows, |_| T::default())?;
    let mut first = 0;
    for segment in values.segments_mut() {
        column.read(first, segment).map_err(stored_error)?;
        first += segment.len() as u64;
    }
    Ok(values)
}

/// The `rows` values of a `bool` column.
fn read_bools(
    column: &Stored<'_, &Section<'_, impl ByteSource>>,
    rows: usize,
    memory: &Memory,
) -> Result<NodeArray<bool>, RunError> {
    let mut values = NodeArray::try_from_fn(memory, "stored result", rows, |_| false)?;
    let mut first = 0;
    for segment in values.segments_mut() {
        column.read_bools(first, segment).map_err(stored_error)?;
        first += segment.len() as u64;
    }
    Ok(values)
}

/// Which of the `rows` rows of `column` hold a value.
fn read_validity(
    column: &Stored<'_, &Section<'_, impl ByteSource>>,
    rows: usize,
    memory: &Memory,
) -> Result<Validity, RunError> {
    let mut validity = Validity::from_fn(memory, rows, |_| true)?;
    let mut valid = [true; VALID_ROWS];
    for first in (0..rows).step_by(VALID_ROWS) {
        let valid = &mut valid[..VALID_ROWS.min(rows - first)];
        column
            .read_valid(first as u64, valid)
            .map_err(stored_error)?;
        for (i, &ok) in valid.iter().enumerate() {
            if !ok {
                validity.set(first + i, false);
            }
        }
    }
    Ok(validity)
}

fn stored_error(e: everygraph_format::columns::ColumnError) -> RunError {
    RunError::Stored(e.into())
}

/// The facts of the run that made the result [`stored`] serves of `call` on the graph
/// of `file`, of `nodes` nodes and `directed` or not, if it serves one, without reading
/// its values: whether there is one is what [`planner::GraphFacts::kept`] must be, and the
/// facts are what [`planner::Plan::with_measured`] shows.
///
/// # Errors
///
/// As [`stored`], for the key and the table of the file.
pub fn kept<S: ByteSource>(
    file: &Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
) -> Result<Option<RunFacts>, RunError> {
    Ok(find(file, call, directed, nodes)?.map(|found| RunFacts::recorded(found.facts())))
}

/// The kept result of `call` that [`stored`] serves: one of `nodes` rows when its
/// domain is the nodes. Reads its record and the layout of its first column.
fn find<'f, S: ByteSource>(
    file: &'f Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
) -> Result<Option<ResultColumns<'f, S>>, RunError> {
    if !kept_schema(call, directed).stored {
        return Ok(None);
    }
    // A file that records no graph identity keeps no result (`eg-container.md` § 6).
    let graph = match file.graph_identity() {
        Ok(graph) => graph,
        Err(ContainerError::NoIdentity) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let schema = kept_schema(call, directed);
    let Some(found) = file.find_columns(&key(call, graph, directed)?)? else {
        return Ok(None);
    };
    // A result of the domain nodes has one row per node: its first column says.
    if let (Domain::Nodes, Some(first)) = (schema.domain, schema.columns.first())
        && found.column(first.name)?.layout().rows() != u64::from(nodes)
    {
        return Ok(None);
    }
    Ok(Some(found))
}

/// Adds `table` to `writer` as the result of `call` on the graph `graph` it was computed
/// on, a graph that is `directed` or not, with `about` for the engine, the times and the
/// inputs, and the facts of `table`; [`Writer::commit`] makes it stored. It is keyed as
/// [`stored`] finds it. The validity bitmap of one batch of a nullable column is held in
/// `memory`.
///
/// # Errors
///
/// [`RunError::Stored`] with [`ContainerError::InvalidResult`] when `table` has another
/// schema than the one the file keeps for `call`, or when the writer's file holds
/// another graph than `graph` (it was replaced during the run), and the other errors of
/// [`Writer::begin_result`] and [`Writer::result_column`]; [`RunError::Kernel`] when the
/// bitmap does not fit `memory`.
pub fn store<K: ByteSink>(
    writer: &mut Writer<K>,
    call: &Call,
    (graph, directed): (GraphIdentity, bool),
    about: &Provenance,
    table: &Table,
    memory: &Memory,
) -> Result<(), RunError> {
    if *table.schema() != kept_schema(call, directed) {
        return Err(RunError::Stored(ContainerError::InvalidResult(
            "a result of another schema than the one its file keeps",
        )));
    }
    let key = key(call, graph, directed)?;
    let mut about = about.clone();
    about.parameters.extend(
        table
            .record()
            .into_iter()
            .map(|(k, v)| (format!("{FACTS}{k}"), v)),
    );
    writer.begin_result(&key, &about)?;
    for (spec, column, valid) in table.columns() {
        let rows = column.len();
        match column {
            Column::Node(v) | Column::U32(v) => {
                write_column(writer, &key, spec, rows, valid, memory, |r| {
                    pieces(v, r).into_iter().map(Values::U32).collect()
                })
            }
            Column::U64(v) => write_column(writer, &key, spec, rows, valid, memory, |r| {
                pieces(v, r).into_iter().map(Values::U64).collect()
            }),
            Column::I64(v) => write_column(writer, &key, spec, rows, valid, memory, |r| {
                pieces(v, r).into_iter().map(Values::I64).collect()
            }),
            Column::F32(v) => write_column(writer, &key, spec, rows, valid, memory, |r| {
                pieces(v, r).into_iter().map(Values::F32).collect()
            }),
            Column::F64(v) => write_column(writer, &key, spec, rows, valid, memory, |r| {
                pieces(v, r).into_iter().map(Values::F64).collect()
            }),
            Column::Bool(v) => write_column(writer, &key, spec, rows, valid, memory, |r| {
                pieces(v, r).into_iter().map(Values::Bool).collect()
            }),
        }?;
    }
    Ok(())
}

/// The pieces of `values` that hold rows `range`, in order.
fn pieces<T>(values: &NodeArray<T>, range: std::ops::Range<usize>) -> Vec<&[T]> {
    let mut at = 0;
    let mut out = Vec::new();
    for segment in values.segments() {
        let (start, end) = (at, at + segment.len());
        at = end;
        let (from, to) = (range.start.max(start), range.end.min(end));
        if from < to {
            out.push(&segment[from - start..to - start]);
        }
    }
    out
}

/// Writes column `spec` of `rows` rows, the values of each batch's rows given by
/// `values`, as column of the result of `key`, batch by batch, with the validity of a
/// nullable column.
fn write_column<'v, K: ByteSink>(
    writer: &mut Writer<K>,
    key: &ResultKey,
    spec: &ColumnSpec,
    rows: usize,
    valid: Option<&Validity>,
    memory: &Memory,
    values: impl Fn(std::ops::Range<usize>) -> Vec<Values<'v>>,
) -> Result<(), RunError> {
    let stored = StoredSpec {
        nullable: spec.nullable,
        ..StoredSpec::new(spec.name, stored_type(spec.ty), rows as u64)
    };
    let per = usize::try_from(stored.batch_rows)
        .unwrap_or(usize::MAX)
        .min(rows);
    let mut bitmap = NodeArray::try_from_fn(
        memory,
        "a validity bitmap",
        if valid.is_some() { per.div_ceil(8) } else { 0 },
        |_| 0u8,
    )?;
    let bitmap = bitmap
        .as_mut_slice()
        .ok_or(Error::Invalid("a bitmap of more than one segment"))?;
    let mut column = writer.result_column(key, &stored).map_err(stored_error)?;
    let mut start = 0;
    while start < rows {
        let end = rows.min(start + per);
        let nulls = valid.is_some_and(|v| (start..end).any(|i| !v.get(i)));
        if let (true, Some(v)) = (nulls, valid) {
            bitmap.fill(0);
            for i in (start..end).filter(|&i| v.get(i)) {
                bitmap[(i - start) / 8] |= 1 << ((i - start) % 8);
            }
        }
        let validity = [Bits {
            bytes: bitmap,
            offset: 0,
            len: (end - start) as u64,
        }];
        column
            .write_batch(&values(start..end), if nulls { &validity } else { &[] })
            .map_err(stored_error)?;
        start = end;
    }
    column.finish().map_err(stored_error)?;
    Ok(())
}

/// What the executor measured of a run, as `meta.run` of a result holds it: its absent
/// facts left out, with the error of the memory estimate (`docs/ux-contract.md` P-9),
/// the read rate and the compute per byte (P-20).
pub fn run_json(run: &RunFacts) -> Value {
    let mut out = serde_json::Map::new();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            out.insert(k.to_owned(), v);
        }
    };
    put("regime", run.regime.map(|r| regime_name(r).into()));
    put("read_mode", run.read_mode.map(|m| m.name().into()));
    put("resident_share", run.resident_share.map(Value::from));
    put("threads", run.threads.map(Value::from));
    let reserved: serde_json::Map<String, Value> = run
        .reserved
        .iter()
        .map(|(p, b)| (p.clone(), (*b).into()))
        .collect();
    put(
        "reserved_bytes",
        (!run.reserved.is_empty()).then(|| reserved.into()),
    );
    put("estimate_bytes", run.estimate.map(Value::from));
    put("peak_memory_bytes", run.peak.map(Value::from));
    put("untracked_peak_bytes", run.untracked.map(Value::from));
    if let (Some(estimate), Some(peak)) = (run.estimate, run.peak) {
        let absolute = i64::try_from(i128::from(estimate) - i128::from(peak)).ok();
        put(
            "estimate_error",
            Some(json!({"relative": run.estimate_error(), "absolute": absolute})),
        );
    }
    put("passes_counted", run.passes_counted.map(Value::from));
    put("passes", run.passes.map(Value::from));
    put("bytes_read", run.bytes_read.map(Value::from));
    put("read_ns", run.read_ns.map(Value::from));
    put("read_bytes_per_second", run.read_rate().map(Value::from));
    put(
        "compute_seconds_per_gb",
        run.compute_per_gb().map(Value::from),
    );
    put("fixed_ns", run.fixed_ns.map(Value::from));
    let adaptations: Vec<Value> = run
        .adaptations
        .iter()
        .map(|a| json!({"pass": a.pass, "what": a.what, "why": a.why}))
        .collect();
    put(
        "adaptations",
        (!run.adaptations.is_empty()).then(|| adaptations.into()),
    );
    put("wall_ns", run.wall_ns.map(Value::from));
    put("cpu_ns", run.cpu_ns.map(Value::from));
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

    use everygraph_core::{ByteSource, Clock, ReadError, par};

    use super::Timed;

    /// A clock that shows the time the test sets.
    #[derive(Default)]
    struct Manual(AtomicU64);

    impl Clock for Manual {
        fn now_ns(&self) -> u64 {
            self.0.load(SeqCst)
        }

        fn thread_cpu_ns(&self) -> Option<u64> {
            None
        }
    }

    /// A data part whose reads run `F` and read nothing.
    struct Hook<F>(F);

    impl<F: Fn() + Sync> ByteSource for Hook<F> {
        fn len(&self) -> u64 {
            1 << 20
        }

        fn read_at(&self, _: u64, _: &mut [u8]) -> Result<(), ReadError> {
            (self.0)();
            Ok(())
        }
    }

    /// Two reads under way together count once: the read time is the union of their
    /// intervals, not their sum. A read that panics still ends its interval.
    #[test]
    fn reads_under_way_together_count_once() {
        let clock = Manual::default();
        // Two reads on two threads both begin at 0 and meet; one sets the clock to 10,
        // and both end then. The core's dev-dependency has threads.
        let (met, set) = (Barrier::new(2), Barrier::new(2));
        let both = Hook(|| {
            if met.wait().is_leader() {
                clock.0.store(10, SeqCst);
            }
            set.wait();
        });
        let timed = Timed::new(&both, &clock);
        let two = NonZeroUsize::new(2).unwrap();
        par::with_threads(two, || {
            par::for_each_range(2, NonZeroUsize::MIN, |_| timed.read_at(0, &mut []).unwrap());
        })
        .unwrap();
        assert_eq!(timed.ns(), Some(10), "the union, not the sum (20)");

        // Each read moves the clock on by 5; the first panics.
        let step = Hook(|| {
            if clock.0.fetch_add(5, SeqCst) == 10 {
                panic!("a read that panics");
            }
        });
        let timed = Timed::new(&step, &clock);
        let panicked = catch_unwind(AssertUnwindSafe(|| timed.read_at(0, &mut [])));
        assert!(panicked.is_err());
        timed.read_at(0, &mut []).unwrap();
        assert_eq!(timed.ns(), Some(10), "each read's interval closed");
    }
}
