// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Whole-graph operations by name, through their registry entries (ADR 0032): the key a
//! stored result is found by (`docs/spec/eg-container.md` § 6), and the run of an entry's
//! kernel on the lists of a graph file.
//!
//! [`stored`] finds a result in the graph file before it is computed, and [`store`]
//! keeps one there (`docs/api-sketch.md` § 2.8), when the entry's result says it is kept.
//!
//! The command line and Python run an operation in three calls: [`kept`] says whether
//! the file serves its result, [`crate::planner::plan`] decides how it runs (its
//! `Display` is `explain`, its `to_json` the plan document, its `refusal` the error
//! before any work), and [`execute`] carries the plan out on its threads: it serves the
//! kept result by the same lookup, or builds the representations the plan names
//! (`crate::represent`) and runs the kernel, with a [`Session`] that keeps what was
//! built from one call to the next.
//!
//! An undirected graph's out-lists are its lists. A directed graph's kernels read what
//! their entry's needs say (`docs/spec/graph-semantics.md` § 3): the in-lists, the
//! undirected projection merged from both, or the out-lists alone. In-lists that the file
//! does not hold are built from the out-lists when a call needs them.

use std::fmt;

use everygraph_core::par::{self, ThreadsError};
use everygraph_core::{AccessHint, ByteSink, ByteSource, Memory, MemoryError, NodeArray, SegVec};
use everygraph_format::adjacency::{Adjacency, AdjacencyEvents, AdjacencyIndex};
use everygraph_format::container::{
    Container, ContainerError, GraphIdentity, Provenance, ResultKey, StoredResult, Value,
    ValueType, Writer,
};
use everygraph_kernels::edge_map::{Compressed, Error, Plan, Raw, one_segment_mut};
pub use everygraph_kernels::operation::{Call, Column, Lanes, Output};
use everygraph_kernels::operation::{Lists as Source, Rep, Shape};

use crate::planner::{self, Request, Supply, Tier};
use crate::represent::{self, Encoded};

/// Why an operation did not run.
#[derive(Debug)]
pub enum RunError {
    /// The kernel failed.
    Kernel(Error),
    /// The operation cannot run on this graph; the reason.
    Unsupported(&'static str),
    /// A stored result could not be read: the file is damaged.
    Stored(ContainerError),
    /// The plan does not fit its budget, or cannot run: [`execute`] did no work.
    Refused(Box<planner::Refusal>),
    /// The threads of the plan could not be started.
    Threads(ThreadsError),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kernel(e) => e.fmt(f),
            Self::Unsupported(why) => f.write_str(why),
            Self::Stored(e) => e.fmt(f),
            Self::Refused(r) => write!(f, "{} {}", r.message, r.why),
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

const ONE_SEGMENT: &str = "it needs per-node state of more than one segment (more than \
     134,217,728 nodes), which this version does not run; \
     https://github.com/VincenzoImp/everygraph/issues/169 lifts this limit";

const NEEDS_IN_LISTS: &str =
    "on a directed graph it needs the in-adjacency, which these lists do not include";

const NEEDS_PROJECTION: &str =
    "on a directed graph it reads the undirected projection, which `execute` merges";

const NEEDS_PROPERTY: &str = "it reads an edge property, which these lists do not include";

/// Why `call` cannot run on a graph of `nodes` nodes that is `directed` or not, whatever
/// the lists it is given; `None` if it can.
#[must_use]
pub fn unsupported(call: &Call, directed: bool, nodes: u32) -> Option<&'static str> {
    if u64::from(nodes) * 8 > everygraph_core::MAX_ALLOCATION_BYTES {
        Some(ONE_SEGMENT)
    } else {
        call.needs(directed).err()
    }
}

/// The key the result of `call` on the graph `graph` is kept under: every run is
/// deterministic.
///
/// # Errors
///
/// As [`ResultKey::with`], for a parameter the key cannot hold.
pub fn key(call: &Call, graph: GraphIdentity) -> Result<ResultKey, ContainerError> {
    call.parameters().into_iter().try_fold(
        ResultKey::new(graph, call.name(), call.entry().version, true)?,
        |key, (name, value)| key.with(name, &value),
    )
}

/// The result `call` gives on a graph that is `directed` or not, as the file keeps it.
fn kept_schema(call: &Call, directed: bool) -> everygraph_kernels::operation::Schema {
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
pub struct Lists<'a, S: ByteSource> {
    /// The graph file: its identity, and its kept results.
    pub file: &'a Container<S>,
    /// The index of its out-adjacency.
    pub index: &'a AdjacencyIndex,
    /// The data part: held in memory (a memory map or a buffer), or in the streamed
    /// regime any source, read by positional reads (a file, for direct reads).
    pub data: &'a (dyn ByteSource + Sync),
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
    pub fn request<S: ByteSource>(&self, lists: &Lists<'_, S>, request: Request) -> Request {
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
    fn held(&self) -> impl Iterator<Item = (Rep, u64)> + '_ {
        let raw = self.raw.as_ref().map(|r| (Rep::Raw, r.held()));
        let inn = self.inn.as_ref().map(|e| (Rep::InLists, e.held()));
        let projection = self
            .projection
            .as_ref()
            .map(|e| (Rep::Projection, e.held()));
        raw.into_iter().chain(inn).chain(projection)
    }

    /// Bytes it holds beside the run of `plan`, which drops what does not fit first.
    #[must_use]
    pub fn held_beside(&self, plan: &planner::Plan) -> u64 {
        self.held()
            .filter(|(rep, _)| !plan.drops(*rep))
            .map(|(_, bytes)| bytes)
            .sum()
    }

    /// Bytes it holds in all.
    #[must_use]
    pub fn held_bytes(&self) -> u64 {
        self.held().map(|(_, bytes)| bytes).sum()
    }

    /// Bytes the raw copy holds, if the session has one.
    #[must_use]
    pub fn raw_bytes(&self) -> Option<u64> {
        self.raw.as_ref().map(Raw::held)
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
    fn drop_for(&mut self, plan: &planner::Plan) {
        if plan.drops(Rep::Raw) {
            self.raw = None;
        }
        if plan.drops(Rep::InLists) {
            self.inn = None;
        }
        if plan.drops(Rep::Projection) {
            self.projection = None;
        }
    }
}

/// Carries out `plan`, made with [`Session::request`] on `lists`, within `memory`, on
/// `plan.threads()` threads: it serves a kept result through [`stored`], or builds the
/// representations the plan names and runs the kernel on the plan's tier with its
/// settings and the advice of each phase, calling `begin` with each phase as it starts.
/// It drops what the session holds first when the plan says so, or when it is of another
/// graph; it keeps what the run builds in `session`.
///
/// # Errors
///
/// [`RunError::Refused`] for a plan that does not fit, and for a kept result that the
/// file no longer serves; [`RunError::Threads`]; [`RunError::Kernel`] with
/// [`Error::Invalid`] when a data part is not in memory and the plan does not stream
/// it; the errors of [`run`] and [`stored`].
pub fn execute<S: ByteSource + Sync>(
    plan: &planner::Plan,
    lists: &Lists<'_, S>,
    memory: &Memory,
    session: &mut Session,
    begin: &(dyn Fn(&planner::Phase) + Sync),
) -> Result<Output, RunError> {
    let call = plan.call();
    if let Some(refusal) = plan.refusal() {
        return Err(RunError::Refused(Box::new(refusal.clone())));
    }
    let session = session.on(lists.file.graph_identity().ok());
    session.drop_for(plan);
    let work = || {
        if plan.kept() {
            let nodes = lists.index.nodes();
            return stored(lists.file, call, lists.directed, nodes, memory)?
                .ok_or_else(|| RunError::Refused(Box::new(planner::Refusal::not_kept(call))));
        }
        compute(plan, lists, memory, session, begin)
    };
    par::with_threads(plan.threads(), work).map_err(RunError::Threads)?
}

/// Runs the kernel of `plan` on its tier: the raw copy of the out-lists, built first if
/// the plan builds it, or the compressed lists of `lists`, held in memory or streamed,
/// with the in-lists and the projection from the file, the session, or built.
fn compute<S: ByteSource + Sync>(
    plan: &planner::Plan,
    lists: &Lists<'_, S>,
    memory: &Memory,
    session: &mut Session,
    begin: &(dyn Fn(&planner::Phase) + Sync),
) -> Result<Output, RunError> {
    let (call, directed, settings) = (plan.call(), lists.directed, plan.settings());
    let counted = plan.needs().reads(Rep::Events);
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
        return Plan::with(source, memory, settings, |p| {
            run(
                call,
                &Lanes::out(&p, directed)
                    .with_settings(settings)
                    .weighted([weights.as_ref(), None]),
                memory,
            )
        });
    }
    if plan.regime() == planner::Regime::Streamed {
        // The stream advises its own reads, by phase.
        next(false);
        let source = Compressed::streamed(lists.index, lists.data, plan.window())?;
        let weights = edge_weights(counted, lists.events[0], memory)?;
        return Plan::with(&source, memory, settings, |p| {
            run(
                call,
                &Lanes::out(&p, directed)
                    .with_settings(settings)
                    .weighted([weights.as_ref(), None]),
                memory,
            )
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
        return Plan::with(&both, memory, settings, |p| {
            run(call, &Lanes::out(&p, false).with_settings(settings), memory)
        });
    }
    let out = Compressed::mapped(lists.index, lists.data)?;
    let output = match &in_lists {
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
            let mut output = Plan::with_pair(&out, &back, memory, settings, |o, i| {
                let lanes = Lanes {
                    inn: Some(&i),
                    ..Lanes::out(&o, directed)
                        .with_settings(settings)
                        .weighted([weights[0].as_ref(), weights[1].as_ref()])
                };
                run(call, &lanes, memory)
            })??;
            if plan.needs().reads(Rep::Degrees) {
                let degrees = represent::projection_degrees(&out_lists, inn, memory)?;
                output.columns.push((Rep::DEGREE, Column::labels(degrees)));
            }
            output
        }
        None => {
            next(true);
            let weights = edge_weights(counted, lists.events[0], memory)?;
            Plan::with(&out, memory, settings, |p| {
                run(
                    call,
                    &Lanes::out(&p, directed)
                        .with_settings(settings)
                        .weighted([weights.as_ref(), None]),
                    memory,
                )
            })?
        }
    };
    advise(AccessHint::Normal);
    Ok(output)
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
/// them and some pair repeats.
fn edge_weights(
    counts: bool,
    events: Option<&AdjacencyEvents<'_>>,
    memory: &Memory,
) -> Result<Option<SegVec<f64>>, Error> {
    let Some(events) = events.filter(|_| counts) else {
        return Ok(None);
    };
    let entries = usize::try_from(events.entries())
        .map_err(|_| Error::Invalid("more entries than the address space"))?;
    let mut w = SegVec::try_with_len(memory, "pair weights", entries, 0.0)?;
    let counts = events.multiplicities().map_err(Error::Format)?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of events, exact below 2^53"
    )]
    for (slot, m) in one_segment_mut(&mut w)?.iter_mut().zip(counts) {
        *slot = m as f64;
    }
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
    lanes: &Lanes<'_, '_, '_, S>,
    memory: &Memory,
) -> Result<Output, RunError> {
    if let Some(why) = unsupported(call, lanes.directed, lanes.out.nodes()) {
        return Err(RunError::Unsupported(why));
    }
    let needs = call.needs(lanes.directed).map_err(RunError::Unsupported)?;
    if lanes.directed && needs.requires_in() && lanes.inn.is_none() {
        return Err(RunError::Unsupported(NEEDS_IN_LISTS));
    }
    if lanes.directed && needs.reads(Rep::Projection) {
        return Err(RunError::Unsupported(NEEDS_PROJECTION));
    }
    if needs.reads(Rep::Property) && lanes.weights[0].is_none() {
        return Err(RunError::Unsupported(NEEDS_PROPERTY));
    }
    Ok(call.run(lanes, memory)?)
}

/// The result of `call` on the graph of `file`, a graph of `nodes` nodes that is
/// `directed` or not, if the file keeps one with one value per node: checked against
/// its hash and read into `memory`.
///
/// # Errors
///
/// [`RunError::Stored`] for a result that is damaged; [`RunError::Kernel`] with
/// [`Error::Memory`] when its values do not fit the budget; [`RunError::Unsupported`]
/// for a graph whose node state is longer than one segment.
pub fn stored<S: ByteSource>(
    file: &Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
    memory: &Memory,
) -> Result<Option<Output>, RunError> {
    let Some(found) = find(file, call, directed, nodes)? else {
        return Ok(None);
    };
    file.verify_result(&found)?;
    let len = usize::try_from(found.len())
        .map_err(|_| Error::Invalid("a result longer than the address space"))?;
    let column = match found.value_type() {
        ValueType::U32 => Column::labels(read(&found, len, memory)?),
        ValueType::F64 => Column::F64(read(&found, len, memory)?),
        _ => Column::F32(read(&found, len, memory)?),
    };
    let name = kept_schema(call, directed)
        .columns
        .first()
        .map_or(call.name(), |c| c.name);
    Ok(Some(Output::column(name, column)))
}

/// Whether [`stored`] serves `call` on the graph of `file`, of `nodes` nodes and
/// `directed` or not, without reading its values: what [`planner::Graph::kept`] must be.
///
/// # Errors
///
/// As [`stored`], for the key and the table of the file.
pub fn kept<S: ByteSource>(
    file: &Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
) -> Result<bool, RunError> {
    Ok(find(file, call, directed, nodes)?.is_some())
}

/// The kept result of `call` that [`stored`] serves: one value per node, of a type a
/// column holds.
fn find<'f, S: ByteSource>(
    file: &'f Container<S>,
    call: &Call,
    directed: bool,
    nodes: u32,
) -> Result<Option<StoredResult<'f, S>>, RunError> {
    if !kept_schema(call, directed).stored {
        return Ok(None);
    }
    if u64::from(nodes) * 8 > everygraph_core::MAX_ALLOCATION_BYTES {
        return Err(RunError::Unsupported(ONE_SEGMENT));
    }
    // A file that records no graph identity keeps no result (`eg-container.md` § 6).
    let graph = match file.graph_identity() {
        Ok(graph) => graph,
        Err(ContainerError::NoIdentity) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let found = file.find_result(&key(call, graph)?)?;
    Ok(found.filter(|f| {
        f.len() == u64::from(nodes)
            && matches!(
                f.value_type(),
                ValueType::U32 | ValueType::F64 | ValueType::F32
            )
    }))
}

fn read<S: ByteSource, T: Value + Default + Send>(
    found: &StoredResult<'_, S>,
    len: usize,
    memory: &Memory,
) -> Result<NodeArray<T>, RunError> {
    let mut values = NodeArray::try_from_fn(memory, "stored result", len, |_| T::default())?;
    let mut first = 0;
    for segment in values.segments_mut() {
        found.read(first, segment)?;
        first += segment.len() as u64;
    }
    Ok(values)
}

/// Adds the first column of `output` to `writer` as the result of `call` on the graph
/// `graph` it was computed on, with `about` for the engine and the times;
/// [`Writer::commit`] makes it stored.
///
/// # Errors
///
/// [`ContainerError::InvalidResult`] when the writer's file holds another graph than
/// `graph` (it was replaced during the run), or for a column longer than one segment;
/// the other errors of [`Writer::add_result`].
pub fn store<K: ByteSink>(
    writer: &mut Writer<K>,
    call: &Call,
    graph: GraphIdentity,
    about: &Provenance,
    output: &Output,
) -> Result<(), ContainerError> {
    let key = key(call, graph)?;
    let Some((_, column)) = output.columns.first() else {
        return Ok(());
    };
    let long = ContainerError::InvalidResult(
        "a result longer than one segment, which this version does not store; \
         https://github.com/VincenzoImp/everygraph/issues/169 lifts this limit",
    );
    match column {
        Column::U32 { values, .. } => {
            writer.add_result(&key, about, values.as_slice().ok_or(long)?)
        }
        Column::F64(values) => writer.add_result(&key, about, values.as_slice().ok_or(long)?),
        Column::F32(values) => writer.add_result(&key, about, values.as_slice().ok_or(long)?),
    }
    .map(|_| ())
}
