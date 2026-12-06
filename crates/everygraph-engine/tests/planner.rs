// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The planner (#45) through `run::execute`, on the oracle's CI corpus:
//!
//! - every choice it can make — tier, regime, threads, read mode, advice — gives the
//!   bits of the in-memory run on raw arrays (DESIGN D14), the mapped regime reading a
//!   memory map of a file and the streamed regime the file in its plan's read mode; a directed graph's operations read its in-lists as a graph file stores
//!   them, and its undirected projection, merged in memory;
//! - a plan's peak bounds what the run reserves, and at a budget of exactly the
//!   smallest budget it names the run fits, while one byte less is refused before any
//!   work; the smallest budget is the one of the fewest threads;
//! - a session builds the raw copy only when a plan forces it, reads it in later
//!   searches, counts it in every later plan, drops it when it does not fit or belongs
//!   to another graph, and serves a kept result by the lookup the plan was made with;
//! - plan and error documents are valid against the closed schemas of
//!   `docs/ux-contract.md`, and neither form of a plan predicts a time (P-19);
//! - on synthetic counts up to 2^32 − 1 nodes and 2^40 entries, with no graph, a plan is
//!   monotone in the budget, names a smallest budget S that fits while S − 1 does not,
//!   adds up its stages from their holders, and saturates no figure.

#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::disallowed_macros,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    reason = "test code: small graphs; files for the mapped source and the schemas; the runs on real graphs print what they measured"
)]

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use everygraph_core::{
    AccessHint, Budget, ByteSource, InsufficientBudget, Memory, MemoryAccountant, MemoryKind,
    MemorySource, NoDirect, PROCESS_RESERVE, Pages, ReadMode, Rounding, Storage, SystemMemory, par,
    reserve,
};
use everygraph_engine::planner::{
    self, BuildInput, Force, Graph, InLists, Machine, Origin, Plan, Refusal, Regime, Request,
    Stage, Tier, advice,
};
use everygraph_engine::run::{
    self, Call, Column, Lists, Output, RunError, Session, Table, execute,
};
use everygraph_format::adjacency::{
    AdjacencyEvents, AdjacencyIndex, DegreeProfile, Encoded, IndexBuilder, append_record, encode,
    encode_events, merge,
};
use everygraph_format::container::{Container, Kind, Provenance, Writer};
use everygraph_format::identity;
use everygraph_io::{FileRange, MmapSource};
use everygraph_kernels::edge_map::{Plan as Lanes, Raw, Settings};
use everygraph_kernels::operation::{Fact, Rep, Shape, Use, Value as Arg};
use everygraph_oracle::corpus::{Tier as Corpus, entries};
use everygraph_oracle::projection::Projection;
use proptest::prelude::*;
use serde_json::Value;

#[path = "../../everygraph-kernels/tests/support/mod.rs"]
mod support;

mod schema;
use schema::{check_schema, schema_errors};

fn threads(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

/// A machine of 16 cores whose memory is not known, so that no budget is above it.
fn machine() -> Machine {
    Machine {
        cores: threads(16),
        hardware_threads: threads(32),
        memory: None,
        storage: Some(Storage {
            memory_backed: false,
            free_bytes: 1 << 40,
        }),
        pages: Rounding::NONE,
    }
}

type File = Container<MemorySource<Vec<u8>>>;

/// A graph file in memory whose graph is the adjacency `side`, with the identity the
/// build records, keeping the result `kept` of an operation.
fn graph_file(side: &Side, kept: Option<(&Call, &Table)>) -> File {
    let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
    let data = side.data.as_slice().unwrap();
    w.add_section(
        "adjacency.out.index",
        Kind::ADJACENCY_INDEX,
        &side.index_bytes,
        None,
    )
    .unwrap();
    w.add_section("adjacency.out.data", Kind::ADJACENCY_DATA, data, None)
        .unwrap();
    // The identity, by which a session and a kept result know their graph. The events
    // of a multigraph are kept beside the file, so its file records none.
    if !side.index.has_events() {
        let record = Provenance::default();
        let memory = Memory::unlimited();
        identity::seal(&mut w, "provenance/ingest", record, true, &memory).unwrap();
    }
    if let Some((op, out)) = kept {
        let graph = w.graph_identity().unwrap();
        let memory = Memory::unlimited();
        run::store(
            &mut w,
            op,
            (graph, false),
            &Provenance::default(),
            out,
            &memory,
        )
        .unwrap();
    }
    w.commit().unwrap();
    Container::open(w.into_sink()).unwrap()
}

/// One adjacency of a test graph, encoded as a graph file holds it: its lists, its
/// index, and its data part in the heap and memory-mapped from a file.
struct Side {
    offsets: Vec<u64>,
    targets: Vec<u32>,
    index_bytes: Vec<u8>,
    index: AdjacencyIndex,
    data: MemorySource<Vec<u8>>,
    map: MmapSource,
    /// The data part as a file range, which a streamed plan reads in its read mode.
    part: FileRange,
    path: PathBuf,
}

impl Drop for Side {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Side {
    fn new(offsets: Vec<u64>, targets: Vec<u32>) -> Self {
        Self::of(offsets, targets, encode)
    }

    /// The in-adjacency of the out-lists `out`, built as the ingest builds it.
    fn inn(out: &Self) -> Self {
        let (offsets, targets) = support::in_lists(&out.offsets, &out.targets);
        Self::of(offsets, targets, |_, _| {
            let encoded = encode(&out.offsets, &out.targets)?;
            Ok::<_, everygraph_format::adjacency::EncodeError>(support::in_adjacency(&encoded))
        })
    }

    fn of<E: std::fmt::Debug>(
        offsets: Vec<u64>,
        targets: Vec<u32>,
        encoder: impl FnOnce(&[u64], &[u32]) -> Result<everygraph_format::adjacency::Encoded, E>,
    ) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let encoded = encoder(&offsets, &targets).unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kernels-planner");
        std::fs::create_dir_all(&dir).unwrap();
        let k = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{}-{k}.data", std::process::id()));
        std::fs::write(&path, &encoded.data).unwrap();
        Self {
            index: AdjacencyIndex::parse(&encoded.index).unwrap(),
            index_bytes: encoded.index,
            data: MemorySource::new(encoded.data),
            map: MmapSource::open(&path).unwrap(),
            part: FileRange::new(
                &std::fs::File::open(&path).unwrap(),
                0..std::fs::metadata(&path).unwrap().len(),
            )
            .unwrap(),
            path,
            offsets,
            targets,
        }
    }

    fn data(&self, mapped: bool) -> &(dyn ByteSource + Sync) {
        if mapped { &self.map } else { &self.data }
    }

    fn csr(&self) -> Raw<'_> {
        Raw::new(&self.offsets, &self.targets).unwrap()
    }
}

/// The lists of `offsets` and `targets`, encoded with the flag of an adjacency that
/// has a `.events` section, and that section, of `counts` events an entry.
fn counted(offsets: &[u64], targets: &[u32], counts: &[u64]) -> (Encoded, &'static [u8]) {
    let nodes = (offsets.len() - 1) as u32;
    let mut builder = IndexBuilder::new(&Memory::unlimited(), nodes).unwrap();
    let mut data = Vec::new();
    for v in 0..nodes as usize {
        let before = data.len();
        let list = targets[offsets[v] as usize..offsets[v + 1] as usize]
            .iter()
            .copied();
        let degree = append_record(v as u32, list, &mut data).unwrap();
        builder.push(degree, (data.len() - before) as u64).unwrap();
    }
    let index = builder.finish(true).unwrap().to_vec();
    let total = counts.iter().sum();
    let events = encode_events(targets.len() as u64, total, counts.iter().copied()).unwrap();
    (
        Encoded { index, data },
        Box::leak(events.into_boxed_slice()),
    )
}

/// The events of an adjacency: the section, parsed, and its counts as weights.
struct Events {
    bytes: &'static [u8],
    parsed: AdjacencyEvents<'static>,
    weights: everygraph_core::NodeArray<f64>,
}

impl Events {
    fn of(bytes: &'static [u8], index: &AdjacencyIndex, counts: &[u64]) -> Self {
        let weights = everygraph_core::NodeArray::try_from_fn(
            &Memory::unlimited(),
            "weights",
            counts.len(),
            |i| counts[i] as f64,
        )
        .unwrap();
        Self {
            bytes,
            parsed: AdjacencyEvents::parse(bytes, index).unwrap(),
            weights,
        }
    }
}

/// A test graph as a graph file holds it: its out-adjacency and, for a directed graph,
/// its in-adjacency and the size of its in-lists, which the statistics keep when the
/// in-adjacency is left out; with the events of each when some pair repeats.
struct Stored {
    out: Side,
    inn: Option<Side>,
    in_size: Option<InLists>,
    events: [Option<Events>; 2],
    file: File,
    directed: bool,
}

/// The size of the lists of `side`: the in-lists of their transpose.
fn size(side: &Side) -> InLists {
    InLists {
        data_bytes: side.index.data_bytes(),
        max_degree: DegreeProfile::of(&side.index).max_degree(),
    }
}

impl Stored {
    fn new(offsets: Vec<u64>, targets: Vec<u32>, directed: bool) -> Self {
        let out = Side::new(offsets, targets);
        let inn = directed.then(|| Side::inn(&out));
        Self {
            file: graph_file(&out, None),
            in_size: inn.as_ref().map(size),
            inn,
            events: [None, None],
            out,
            directed,
        }
    }

    /// The graph whose lists are `lists`, each entry with its number of edges (some
    /// above 1), and, for a directed graph, its in-lists with the same counts.
    fn with_counts(lists: &[Vec<(u32, u64)>], directed: bool) -> Self {
        let csr = |lists: &[Vec<(u32, u64)>]| {
            let mut offsets = vec![0];
            let (mut targets, mut counts) = (Vec::new(), Vec::new());
            for list in lists {
                for &(t, c) in list {
                    targets.push(t);
                    counts.push(c);
                }
                offsets.push(targets.len() as u64);
            }
            (offsets, targets, counts)
        };
        let side = |lists: &[Vec<(u32, u64)>]| {
            let (offsets, targets, counts) = csr(lists);
            let (encoded, bytes) = counted(&offsets, &targets, &counts);
            let side = Side::of(offsets, targets, |_, _| {
                Ok::<_, std::convert::Infallible>(encoded)
            });
            let events = Events::of(bytes, &side.index, &counts);
            (side, events)
        };
        let (out, out_events) = side(lists);
        let (inn, in_events) = if directed {
            let mut back = vec![Vec::new(); lists.len()];
            for (u, list) in lists.iter().enumerate() {
                for &(v, c) in list {
                    back[v as usize].push((u as u32, c));
                }
            }
            let (side, events) = side(&back);
            (Some(side), Some(events))
        } else {
            (None, None)
        };
        Self {
            file: graph_file(&out, None),
            in_size: inn.as_ref().map(size),
            inn,
            events: [Some(out_events), in_events],
            out,
            directed,
        }
    }

    fn of(p: &Projection) -> Self {
        let adj = if p.directed { &p.out } else { &p.undirected };
        let l = support::with_loops(adj, p);
        assert_eq!(
            (l.weight.len(), l.cost.len()),
            (l.targets.len(), l.targets.len())
        );
        Self::new(l.offsets, l.targets, p.directed)
    }

    fn nodes(&self) -> u32 {
        self.out.index.nodes()
    }

    /// The lists, their data parts in the heap or `mapped` from the files.
    fn lists(&self, mapped: bool) -> Lists<'_, MemorySource<Vec<u8>>> {
        Lists {
            file: &self.file,
            index: &self.out.index,
            data: self.out.data(mapped),
            stream: Some(&self.out.part),
            inn: self.inn.as_ref().map(|i| (&i.index, i.data(mapped))),
            events: [0, 1].map(|i| self.events[i].as_ref().map(|e| &e.parsed)),
            directed: self.directed,
        }
    }

    fn graph(&self) -> Graph {
        let bytes = self.out.index.data_bytes();
        let graph = Graph {
            directed: self.directed,
            in_size: self.in_size,
            ..Graph::of(
                &self.out.index,
                &DegreeProfile::of(&self.out.index),
                Some("graphs/test.eg".into()),
                bytes,
                self.out.index.entries(),
            )
        };
        let mut graph = match &self.inn {
            Some(inn) => graph.with_in(&inn.index, &DegreeProfile::of(&inn.index)),
            None => graph,
        };
        // The plan sees the data part cold, whatever the page cache holds of the test's
        // file, so that it does not depend on the state of the machine.
        graph.stored = Some(planner::Stored {
            cached: Some(0),
            ..planner::Stored::of(&self.out.part)
        });
        // A caller opens the events in the graph's budget, twice their section.
        graph.held += self
            .events
            .iter()
            .flatten()
            .map(|e| 2 * e.bytes.len() as u64)
            .sum::<u64>();
        graph
    }

    /// The weights of the entries of each adjacency, for `op` if it counts edges.
    fn weights(&self, op: &Call) -> [Option<&everygraph_core::NodeArray<f64>>; 2] {
        let counts = op.needs(self.directed).is_ok_and(|n| n.reads(Rep::Events));
        [0, 1].map(|i| {
            self.events[i]
                .as_ref()
                .filter(|_| counts)
                .map(|e| &e.weights)
        })
    }

    /// The undirected projection of a directed graph: the sorted union of each node's
    /// two lists.
    fn projection(&self, inn: &Side) -> Side {
        let mut offsets = vec![0];
        let mut targets = Vec::new();
        for v in 0..self.nodes() as usize {
            let list =
                |s: &Side| s.targets[s.offsets[v] as usize..s.offsets[v + 1] as usize].to_vec();
            let mut union = list(&self.out);
            union.extend(list(inn));
            union.sort_unstable();
            union.dedup();
            targets.extend(union);
            offsets.push(targets.len() as u64);
        }
        Side::new(offsets, targets)
    }

    /// `op` on raw arrays in the heap, 1 thread, no budget: the reference. A directed
    /// graph's projection is merged here by sorting, its degrees counted on it.
    fn in_memory(&self, op: &Call) -> Result<Output, RunError> {
        let memory = Memory::unlimited();
        let alone = |side: &Side, op: &Call, directed, weights| {
            let csr = side.csr();
            Lanes::with(&csr, &memory, Settings::default(), |p| {
                let lanes = run::Lanes::out(&p, directed).weighted([weights, None]);
                run::run(op, &lanes, &memory)
            })
        };
        let weights = self.weights(op);
        par::with_threads(threads(1), || {
            let Some(inn) = self.inn.as_ref() else {
                return alone(&self.out, op, self.directed, weights[0]);
            };
            let needs = op
                .needs(true)
                .map_err(|u| RunError::Unsupported(u.reason))?;
            if needs.reads(Rep::Projection) {
                return alone(&self.projection(inn), op, false, None);
            }
            let (out, back) = (self.out.csr(), inn.csr());
            let mut output = Lanes::with_pair(&out, &back, &memory, Settings::default(), |o, i| {
                let lanes = run::Lanes {
                    inn: Some(&i),
                    ..run::Lanes::out(&o, true).weighted(weights)
                };
                run::run(op, &lanes, &memory)
            })
            .unwrap()?;
            if needs.reads(Rep::Degrees) {
                let mut both = alone(&self.projection(inn), &degrees(), false, None)?;
                output.columns.push((Rep::DEGREE, both.columns.remove(0).1));
            }
            Ok(output)
        })
        .unwrap()
    }
}

/// A result as the tests compare them: its columns and its facts.
trait Bits {
    fn fact(&self, name: &str) -> Option<Fact>;
    fn values(&self) -> Vec<&Column>;
}

impl Bits for Output {
    fn fact(&self, name: &str) -> Option<Fact> {
        self.facts.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
    }
    fn values(&self) -> Vec<&Column> {
        self.columns.iter().map(|(_, c)| c).collect()
    }
}

impl Bits for Table {
    fn fact(&self, name: &str) -> Option<Fact> {
        Table::fact(self, name)
    }
    fn values(&self) -> Vec<&Column> {
        self.columns().map(|(_, c, _)| c).collect()
    }
}

/// Every value of every column, as bits, and the iteration facts.
fn bits(o: &impl Bits) -> Vec<u64> {
    let mut out = vec![
        match o.fact("iterations") {
            Some(Fact::Count(i)) => i,
            _ => u64::from(u32::MAX),
        },
        u64::from(o.fact("converged") == Some(Fact::Bool(true))),
    ];
    for column in o.values() {
        match column {
            Column::Node(values) | Column::U32(values) => {
                out.extend(values.segments().flatten().map(|&x| u64::from(x)));
            }
            Column::U64(values) => out.extend(values.segments().flatten().copied()),
            Column::I64(values) => {
                out.extend(values.segments().flatten().map(|x| x.cast_unsigned()));
            }
            Column::F64(values) => out.extend(values.segments().flatten().map(|x| x.to_bits())),
            Column::F32(values) => {
                out.extend(values.segments().flatten().map(|x| u64::from(x.to_bits())));
            }
            Column::Bool(values) => out.extend(values.segments().flatten().map(|&x| u64::from(x))),
        }
    }
    out
}

/// The call of `name` with `given`.
fn call(name: &str, given: Vec<(&str, Arg)>) -> Call {
    everygraph_engine::call(name, given).unwrap()
}

fn pagerank(precision: &'static str) -> Call {
    call("pagerank", vec![("precision", Arg::Choice(precision))])
}

fn search(source: u32, max_hops: Option<u32>, direction: &'static str) -> Call {
    let hops = max_hops.map_or(Arg::Unset, Arg::Count);
    call(
        "bfs",
        vec![
            ("source", Arg::Node(source)),
            ("max_hops", hops),
            ("direction", Arg::Choice(direction)),
        ],
    )
}

fn wcc() -> Call {
    call("components", Vec::new())
}

fn strong() -> Call {
    call("components", vec![("strong", Arg::Bool(true))])
}

fn kcore() -> Call {
    call("kcore", Vec::new())
}

fn degrees() -> Call {
    call("degrees", Vec::new())
}

/// Every call of every entry of the registry ([`Entry::variants`]), a search from the
/// middle node; none of a node on a graph without nodes.
///
/// [`Entry::variants`]: everygraph_kernels::operation::Entry::variants
fn operations(nodes: u32) -> Vec<Call> {
    everygraph_engine::operations()
        .into_iter()
        .flat_map(|e| e.variants(nodes / 2))
        .filter(|c| nodes > 0 || c.entry().params.iter().all(|p| p.default.is_some()))
        .collect()
}

fn request(memory: u64, force: Force) -> Request {
    Request {
        memory: Some((memory, Origin::Argument)),
        force,
        ..Request::default()
    }
}

/// Plans `op` under `budget` with `force` for `session`, and runs it in `memory`; the
/// mapped regime reads the memory maps. Each phase that begins is named to `begin`.
fn planned_with(
    s: &Stored,
    op: &Call,
    budget: u64,
    force: Force,
    session: &mut Session,
    memory: &Memory,
    begin: &(dyn Fn(&'static str) + Sync),
) -> (Plan, Result<Vec<u64>, RunError>) {
    let heap = s.lists(false);
    let plan = planner::plan(
        op,
        &s.graph(),
        &machine(),
        &session.request(&heap, request(budget, force)),
    )
    .unwrap();
    let lists = s.lists(plan.regime() == Regime::Mapped);
    let out = execute(&plan, &lists, memory, session, &|p| begin(p.name), None).map(|o| {
        // A run reads in the read mode of its plan.
        if !plan.kept() {
            assert_eq!(o.run.read_mode, Some(plan.read_mode()), "{}", op.name());
        }
        bits(&o)
    });
    (plan, out)
}

/// As [`planned_with`], checking that the phases began in the plan's order.
fn planned_in(
    s: &Stored,
    op: &Call,
    budget: u64,
    force: Force,
    session: &mut Session,
    memory: &Memory,
) -> (Plan, Result<Vec<u64>, RunError>) {
    planned_in_with(s, op, budget, force, session, memory, &|_| {})
}

/// As [`planned_in`], naming each phase that begins to `begin` too.
fn planned_in_with(
    s: &Stored,
    op: &Call,
    budget: u64,
    force: Force,
    session: &mut Session,
    memory: &Memory,
    begin: &(dyn Fn(&'static str) + Sync),
) -> (Plan, Result<Vec<u64>, RunError>) {
    let began = Mutex::new(Vec::new());
    let begin = |name| {
        began.lock().unwrap().push(name);
        begin(name);
    };
    let (plan, out) = planned_with(s, op, budget, force, session, memory, &begin);
    if out.is_ok() && !plan.kept() {
        let names: Vec<&str> = plan.phases().iter().map(|p| p.name).collect();
        assert_eq!(began.into_inner().unwrap(), names, "{}", op.name());
    }
    (plan, out)
}

/// As [`planned_in`], in a budget of `budget` bytes of its own; with the budget's peak.
fn planned(
    s: &Stored,
    op: &Call,
    budget: u64,
    force: Force,
    session: &mut Session,
) -> (Plan, Result<Vec<u64>, RunError>, u64) {
    let (plan, out, accountant) = planned_budget(s, op, budget, force, session);
    (plan, out, accountant.budget.peak())
}

/// As [`planned`], with the run's own budget, which keeps the peak of each stage. The
/// reservations of a holder the plan has no bound for are kept apart from it
/// ([`Apart`]): its peak is the one the plan bounds.
fn planned_budget(
    s: &Stored,
    op: &Call,
    budget: u64,
    force: Force,
    session: &mut Session,
) -> (Plan, Result<Vec<u64>, RunError>, Arc<Apart>) {
    let unbounded = planner::plan(op, &s.graph(), &machine(), &request(budget, force))
        .unwrap()
        .unbounded();
    // As Python does, the run's own budget leaves out what the plan counts of the open
    // graph (`held`), which the graph holds in its own.
    let accountant = Arc::new(Apart::new(
        Budget::new(budget.saturating_sub(s.graph().held)),
        unbounded.map_or(&[][..], |(_, purposes)| purposes),
    ));
    let memory = Memory::from(Arc::clone(&accountant));
    let begin = |name| accountant.begin(name);
    let (plan, out) = planned_in_with(s, op, budget, force, session, &memory, &begin);
    (plan, out, accountant)
}

/// An accountant that keeps the reservations made under the purposes `aside` apart from
/// `budget`, so that the budget's peak is the peak of the others, and keeps that peak for
/// each stage of the run ([`Apart::begin`]).
#[derive(Debug)]
struct Apart {
    budget: Budget,
    aside: &'static [&'static str],
    apart: Budget,
    stages: Mutex<Stages>,
}

/// The peak of the budget in each stage that has ended, and in the one that runs.
#[derive(Debug, Default)]
struct Stages {
    ended: Vec<(&'static str, u64)>,
    running: Option<&'static str>,
    peak: u64,
}

impl Apart {
    fn new(budget: Budget, aside: &'static [&'static str]) -> Self {
        Self {
            budget,
            aside,
            apart: Budget::unlimited(),
            stages: Mutex::new(Stages::default()),
        }
    }

    fn of(&self, purpose: &str) -> &Budget {
        if self.aside.contains(&purpose) {
            &self.apart
        } else {
            &self.budget
        }
    }

    /// Ends the stage that runs, and starts `name`. What was reserved before the first
    /// stage counts in it.
    fn begin(&self, name: &'static str) {
        let mut stages = self.stages.lock().unwrap();
        if let Some(running) = stages.running {
            let peak = stages.peak;
            stages.ended.push((running, peak));
            stages.peak = self.budget.used();
        }
        stages.running = Some(name);
    }

    /// The budget's peak in each stage, in order.
    fn stage_peaks(&self) -> Vec<(&'static str, u64)> {
        let stages = self.stages.lock().unwrap();
        let mut peaks = stages.ended.clone();
        peaks.extend(stages.running.map(|name| (name, stages.peak)));
        peaks
    }
}

impl MemoryAccountant for Apart {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        // One reservation at a time, so that each stage's peak is exact.
        let mut stages = self.stages.lock().unwrap();
        self.of(purpose).try_reserve(purpose, kind, bytes)?;
        stages.peak = stages.peak.max(self.budget.used());
        Ok(())
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        let _one = self.stages.lock().unwrap();
        self.of(purpose).release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.budget.available()
    }

    fn pages(&self) -> Pages {
        self.budget.pages()
    }
}

/// Each stage a run went through, as `accountant` measured it, held no more than the plan
/// counts for it in the ledger, with `held` bytes of the open graph beside it; and the run
/// went through every stage of the plan after the opening.
fn check_stages(plan: &Plan, accountant: &Apart, held: u64, what: &str) {
    let peaks = accountant.stage_peaks();
    let ran: Vec<&str> = peaks.iter().map(|(name, _)| *name).collect();
    let planned: Vec<&str> = plan
        .stages()
        .iter()
        .map(|s| s.name)
        .filter(|name| *name != "opening")
        .collect();
    assert_eq!(ran, planned, "{what}");
    for ((name, peak), stage) in peaks
        .iter()
        .zip(plan.stages().iter().filter(|s| s.name != "opening"))
    {
        let (_, ledger) = stage.holders.split_last().unwrap();
        let counted: u64 = ledger.iter().map(planner::Holder::planned).sum();
        assert!(
            peak + held <= counted,
            "{what}: stage {name} reserved {peak} beside {held}, planned {counted}"
        );
    }
}

const PLENTY: u64 = 1 << 40;

/// Checks one graph: every forced choice against the reference, the plan's peak, and
/// the smallest budget. A raw copy holds the out-lists only, so an operation that reads
/// the in-lists is refused on it; strong components have no bound to check.
fn check(name: &str, s: &Stored) -> usize {
    check_against(name, s, s)
}

/// As [`check`], with the bits of the same graph held as `full`, a file with its in-lists
/// where `s` lacks them; a call that gives more with in-lists is checked against `s`.
fn check_against(name: &str, s: &Stored, full: &Stored) -> usize {
    let mut checked = 0;
    for op in operations(s.nodes()) {
        let gives_more = op
            .needs(s.directed)
            .is_ok_and(|n| n.get(Rep::InLists) == Use::Reads);
        let reference = if gives_more {
            s.in_memory(&op)
        } else {
            full.in_memory(&op)
        };
        if let Err(RunError::Unsupported(_)) = reference {
            let plan = planner::plan(
                &op,
                &s.graph(),
                &machine(),
                &request(PLENTY, Force::default()),
            )
            .unwrap();
            assert_eq!(
                plan.refusal().map(|r| r.error),
                Some("Unsupported"),
                "{name}"
            );
            continue;
        }
        let reference = bits(&reference.unwrap_or_else(|e| panic!("{name} {}: {e}", op.name())));
        let needs = op.needs(s.directed).unwrap();
        // In-lists the file lacks are built, in memory: neither a raw copy nor a stream
        // can read them.
        let builds = s.directed && s.inn.is_none() && needs.requires_in();
        let no_raw = (s.inn.is_some() && needs.reads_in()) || builds;
        let no_stream = (s.inn.is_some()
            && (needs.reads(Rep::Projection) || needs.reads(Rep::InLists)))
            || builds;
        for tier in [Tier::Compressed, Tier::Raw] {
            for regime in [Regime::InMemory, Regime::Mapped, Regime::Streamed] {
                // A stream reads buffered on one thread and direct on three.
                for (t, read_mode) in [(1, ReadMode::Buffered), (3, ReadMode::Direct)] {
                    let force = Force {
                        tier: Some(tier),
                        regime: Some(regime),
                        threads: Some(threads(t)),
                        read_mode: Some(read_mode),
                        ..Force::default()
                    };
                    let (plan, got, accountant) =
                        planned_budget(s, &op, PLENTY, force, &mut Session::new());
                    let peak = accountant.budget.peak();
                    let refused = (tier, regime) == (Tier::Raw, Regime::Streamed)
                        || (tier == Tier::Raw && no_raw)
                        || (regime == Regime::Streamed && no_stream);
                    if refused {
                        let r = plan.refusal().map(|r| r.error);
                        assert_eq!(r, Some("Unsupported"), "{name} {}", op.name());
                        assert!(matches!(got, Err(RunError::Refused(_))) && peak == 0);
                        continue;
                    }
                    let got = got.unwrap_or_else(|e| panic!("{name} {}: {e}", op.name()));
                    assert!(
                        got == reference || !op.deterministic(),
                        "{name} {} {tier:?} {regime:?} {t}",
                        op.name()
                    );
                    // A holder without a bound (strong components' pairs) is kept apart;
                    // the rest must stay within the plan's ledger, stage by stage.
                    let what = format!("{name} {} {tier:?} {regime:?} {t} threads", op.name());
                    let ledger = plan.peak_bytes() - plan.reserve();
                    assert!(
                        peak + s.graph().held <= ledger,
                        "{what}: reserved {peak}, planned {ledger}"
                    );
                    check_stages(&plan, &accountant, s.graph().held, &what);
                }
            }
        }
        // The smallest budget is the one of a single thread: it runs; a byte less is
        // refused before any reservation, naming it.
        let one = Force {
            threads: Some(threads(1)),
            ..Force::default()
        };
        let smallest = planned(s, &op, PLENTY, one, &mut Session::new())
            .0
            .peak_bytes();
        let (plan, got, _) = planned(s, &op, smallest, Force::default(), &mut Session::new());
        assert!(plan.fits(), "{name} {}", op.name());
        assert!(
            !plan.bounded()
                || got
                    .as_ref()
                    .is_ok_and(|g| *g == reference || !op.deterministic()),
            "{name} {} at its smallest budget {smallest}: {:?}",
            op.name(),
            got.err()
        );
        if smallest > 0 {
            let (plan, got, peak) =
                planned(s, &op, smallest - 1, Force::default(), &mut Session::new());
            let r = plan.refusal().expect("refused");
            let named = plan.bounded().then_some(smallest);
            assert_eq!(r.shortfall.as_ref().unwrap().smallest_budget_bytes, named);
            assert!(
                matches!(got, Err(RunError::Refused(_))) && peak == 0,
                "{name}"
            );
        }
        checked += 1;
    }
    checked
}

/// A directed graph of `n` nodes with `m` seeded arcs, a kept loop, and every arc
/// sorted into its list.
fn directed(n: u32, m: usize, seed: u64) -> Stored {
    let mut x = seed;
    let mut next = || {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as u32 % n
    };
    let mut lists = vec![Vec::new(); n as usize];
    for _ in 0..m {
        let (u, v) = (next(), next());
        lists[u as usize].push(v);
    }
    lists[1].push(1);
    let mut offsets = vec![0];
    let mut targets = Vec::new();
    for mut l in lists {
        l.sort_unstable();
        l.dedup();
        targets.extend(l);
        offsets.push(targets.len() as u64);
    }
    Stored::new(offsets, targets, true)
}

/// Directed graphs read their in-lists and their projection, small enough for a debug
/// build: every choice gives the in-memory bits, and the bounds hold.
#[test]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_directed_graphs() {
    for (n, m, seed) in [(40, 120, 1), (300, 900, 2), (1, 0, 3)] {
        let s = directed(n.max(2), m, seed);
        assert!(check(&format!("directed {n}"), &s) > 0);
        // The same file without its in-adjacency: what a call needs is built, and gives
        // the bits of the file that holds it within the plan's peak.
        let mut bare = directed(n.max(2), m, seed);
        bare.inn = None;
        assert!(check_against(&format!("directed {n}, no in-lists"), &bare, &s) > 0);
    }
}

/// The in-lists a directed file lacks are planned from its statistics: their size is
/// that of the in-adjacency the file would hold, below the bound that nodes and entries
/// give, so the plan that builds them needs less; and at the smallest budget it names,
/// the run fits within its peak.
#[test]
fn the_in_lists_a_file_lacks_are_planned_from_its_statistics() {
    for (n, m, seed) in [(40, 120, 1), (300, 900, 2), (3000, 40_000, 4)] {
        let mut s = directed(n, m, seed);
        let inn = s.inn.take().unwrap();
        assert_eq!(s.in_size, Some(size(&inn)));
        let counted = s.graph();
        let unknown = Graph {
            in_size: None,
            ..s.graph()
        };
        let (got, bound) = (
            everygraph_engine::represent::in_lists_bound(&counted),
            everygraph_engine::represent::in_lists_bound(&unknown),
        );
        assert_eq!(got, size(&inn));
        assert!(got.data_bytes < bound.data_bytes && got.max_degree <= bound.max_degree);
        for op in [pagerank("full"), kcore()] {
            let smallest = |g: &Graph| {
                planner::plan(&op, g, &machine(), &request(1, Force::default()))
                    .unwrap()
                    .refusal()
                    .unwrap()
                    .shortfall
                    .as_ref()
                    .unwrap()
                    .smallest_budget_bytes
                    .unwrap()
            };
            let budget = smallest(&counted);
            assert!(budget < smallest(&unknown), "{n} {}", op.name());
            let (plan, out, peak) = planned(&s, &op, budget, Force::default(), &mut Session::new());
            assert!(plan.fits() && out.is_ok(), "{n} {}: {plan}", op.name());
            assert!(peak + s.graph().held <= budget, "{n} {}", op.name());
        }
    }
}

/// A directed band of `n` nodes, each `v` listing `v + 1 … v + 5`, in a file without its
/// in-adjacency: its in-lists, as the statistics count them, take far fewer bytes than
/// their bound.
fn band(n: u32) -> Stored {
    let mut offsets = vec![0];
    let mut targets = Vec::new();
    for v in 0..n {
        targets.extend((v + 1..=v.saturating_add(5)).take_while(|&t| t < n));
        offsets.push(targets.len() as u64);
    }
    let mut s = Stored::new(offsets, targets, true);
    s.inn = None;
    s
}

/// Plans `op` on `g`, the graph of `s` as its file's statistics give it, at the smallest
/// budget the plan names, and runs it in the plan's ledger (the budget less the reserve
/// and the open graph). Returns the plan, the run, and its ledger's stages.
fn at_smallest(s: &Stored, g: &Graph, op: &Call) -> (Plan, Result<Table, RunError>, Arc<Apart>) {
    let refused = planner::plan(op, g, &machine(), &request(1, Force::default())).unwrap();
    let smallest = refused
        .refusal()
        .unwrap()
        .shortfall
        .as_ref()
        .unwrap()
        .smallest_budget_bytes
        .unwrap();
    let plan = planner::plan(op, g, &machine(), &request(smallest, Force::default())).unwrap();
    assert!(plan.fits(), "{plan}");
    let accountant = Arc::new(Apart::new(Budget::new(plan.ledger() - g.held), &[]));
    let memory = Memory::from(Arc::clone(&accountant));
    let lists = s.lists(plan.regime() == Regime::Mapped);
    let begin = |p: &planner::Phase| accountant.begin(p.name);
    let out = execute(&plan, &lists, &memory, &mut Session::new(), &begin, None);
    (plan, out, accountant)
}

/// The build of the in-lists reserves what its plan counts from the statistics, stage by
/// stage, on a graph where their bound is far above their size (1.5 MB more on 100,000
/// nodes, above the slack of a block of out-lists): the run at the smallest budget fits
/// its ledger. `n = 2,000,000` is the case the review of PR 616 found refused at
/// 115,068,735 bytes.
fn in_lists_build_stays_within_its_plan(n: u32, smallest: Option<u64>) {
    let s = band(n);
    let g = s.graph();
    let bound = everygraph_engine::represent::in_lists_bound(&Graph {
        in_size: None,
        ..g.clone()
    });
    assert!(g.in_size.unwrap().data_bytes + (1 << 20) < bound.data_bytes);
    for op in [pagerank("full"), kcore()] {
        let (plan, out, accountant) = at_smallest(&s, &g, &op);
        assert!(plan.in_lists().is_some(), "{plan}");
        if let (Some(budget), "pagerank") = (smallest, op.name()) {
            assert_eq!(plan.budget(), budget);
        }
        out.unwrap_or_else(|e| panic!("{n} {}: {e}\n{plan}", op.name()));
        let what = format!("band {n} {}", op.name());
        let counted = plan.peak_bytes() - plan.reserve() - g.held;
        assert!(accountant.budget.peak() <= counted, "{what}");
        check_stages(&plan, &accountant, g.held, &what);
    }
}

#[test]
fn the_in_lists_build_reserves_what_its_plan_counts() {
    in_lists_build_stays_within_its_plan(100_000, None);
}

#[test]
#[ignore = "2,000,000 nodes: run in a release build, under a memory limit"]
fn the_in_lists_build_reserves_what_its_plan_counts_on_two_million_nodes() {
    in_lists_build_stays_within_its_plan(2_000_000, Some(115_068_735));
}

/// Statistics that lie low (a longest list at the bottom of its bucket, in-lists at the
/// least size the record's rules allow) give a plan that fits a smaller budget than the
/// graph needs. The run reserves what the lists hold: it fits the ledger, or the ledger
/// refuses it with a typed error. It never holds more than the budget, nor panics.
#[test]
fn statistics_that_lie_low_give_a_typed_refusal_or_a_run_within_the_ledger() {
    // Lists of far nodes, so that the in-lists' words take 3 bytes, not the 1 byte the
    // least size gives them.
    let n = 100_000_u32;
    let (mut offsets, mut targets) = (vec![0], Vec::new());
    for v in 0..n {
        let mut list: Vec<u32> = (1..=5_u64)
            .map(|k| ((u64::from(v) * 7919 + k * 104_729) % u64::from(n)) as u32)
            .collect();
        list.sort_unstable();
        list.dedup();
        targets.extend(list);
        offsets.push(targets.len() as u64);
    }
    let mut s = Stored::new(offsets, targets, true);
    s.inn = None;
    let truth = s.graph();
    let entries = truth.entries;
    let lying = Graph {
        // 5 lies in the bucket of 4 to 7.
        max_degree: truth.max_degree.min(4),
        in_size: Some(InLists {
            data_bytes: entries + entries.div_ceil(4),
            max_degree: u32::try_from(entries.div_ceil(u64::from(truth.nodes))).unwrap(),
        }),
        ..truth.clone()
    };
    let mut refused = 0;
    for op in operations(truth.nodes) {
        if op.needs(true).is_err() {
            continue;
        }
        let unbounded = planner::plan(&op, &lying, &machine(), &request(1, Force::default()))
            .unwrap()
            .unbounded()
            .is_some();
        if unbounded {
            continue;
        }
        let (plan, out, accountant) = at_smallest(&s, &lying, &op);
        let ledger = plan.ledger() - lying.held;
        assert!(accountant.budget.peak() <= ledger, "{}", op.name());
        match out {
            Ok(_) => {}
            Err(RunError::Kernel(everygraph_kernels::edge_map::Error::Memory(_))) => refused += 1,
            Err(e) => panic!("{}: {e}", op.name()),
        }
    }
    assert!(refused > 0, "the lie was never caught by the ledger");
}

/// The edge list `text` built into a graph file by the ingest, with its in-adjacency or
/// not; and the same file without its `.stats` sections.
fn built(text: &str, directed: bool, in_adjacency: bool) -> [Vec<u8>; 2] {
    use everygraph_ingest::build::{self, BuildOptions, GraphOptions, IN_STATS, OUT_STATS};
    let reader = everygraph_ingest::text::TextReader::open(
        MemorySource::new(text.as_bytes()),
        &everygraph_ingest::text::TextOptions::default(),
    )
    .unwrap();
    let graph = GraphOptions {
        directed,
        ..GraphOptions::default()
    };
    let mut options = BuildOptions::new(graph, threads(1));
    options.in_adjacency = in_adjacency;
    let memory = Memory::unlimited();
    let sink = MemorySource::new(Vec::new());
    let scratch = everygraph_ingest::ids::MemoryScratch;
    let with = build::build(&reader, &options, &memory, &scratch, sink, &build::Silent)
        .unwrap()
        .commit(Provenance::default())
        .unwrap()
        .0
        .into_inner();
    let mut w = Writer::update(MemorySource::new(with.clone())).unwrap();
    for name in [OUT_STATS, IN_STATS] {
        if w.get(name).is_some() {
            w.remove(name).unwrap();
        }
    }
    w.commit().unwrap();
    [with, w.into_sink().into_inner()]
}

/// The planner's view of the open graph file `file` of `bytes` bytes, as Python opens
/// it: its indexes and the statistics of its adjacencies.
fn view<S: ByteSource + Sync>(file: &everygraph_ingest::graph::Graph<S>, bytes: u64) -> Graph {
    let memory = Memory::unlimited();
    let stats = file.stats(&memory).unwrap();
    let mut graph = Graph {
        directed: file.directed(),
        in_size: stats.in_lists,
        ..Graph::of(
            file.index(),
            &stats.profile,
            Some("graphs/built.eg".into()),
            bytes,
            file.edges(),
        )
    };
    if let (Some(index), Some(inn)) = (file.in_index(), file.in_stats(&memory).unwrap()) {
        graph = graph.with_in(index, &inn.profile);
    }
    graph
}

/// The planner reads a graph file's statistics: the view of a file with its `.stats`
/// sections and of the same file without them has the same counts (the nodes and
/// entries, so the entries per node, and the longest lists), and every operation plans
/// the same on both, at every budget tried. Without its in-adjacency, a directed file's
/// statistics give the size of the in-lists to build; without them, the planner bounds
/// it from above.
#[test]
fn a_file_without_statistics_plans_the_same() {
    // A hub of out-lists, a hub of in-lists elsewhere, and a ring.
    let mut text: String = (1..200).map(|i| format!("0 {i}\n")).collect();
    text.extend((1..300).map(|i| format!("{i} 500\n")));
    text.extend((1..400).map(|i| format!("{i} {}\n", (i * 7) % 401 + 1)));
    for (directed, in_adjacency) in [(false, true), (true, true), (true, false)] {
        let [with, without] = built(&text, directed, in_adjacency);
        let memory = Memory::unlimited();
        let open = |bytes: &[u8]| {
            everygraph_ingest::graph::Graph::open(MemorySource::new(bytes.to_vec()), &memory)
                .unwrap()
        };
        let file = open(&with);
        // The file's length enters the plan; the sections removed shorten it.
        let (a, b) = (
            view(&file, with.len() as u64),
            view(&open(&without), with.len() as u64),
        );
        let stats = file.stats(&memory).unwrap();
        assert!(stats.lists.is_some(), "a .stats section");
        let d = &stats.profile;
        assert_eq!(
            (a.nodes, a.entries, a.max_degree),
            (d.nodes(), d.entries(), d.max_degree())
        );
        assert_eq!(a.max_degree, if directed { 199 } else { 299 });
        assert_eq!(
            (a.nodes, a.entries, a.max_degree),
            (b.nodes, b.entries, b.max_degree)
        );
        assert_eq!((a.inn, a.held), (b.inn, b.held));
        if directed {
            assert_eq!(a.inn.map(|i| i.max_degree), in_adjacency.then_some(299));
        }
        assert_eq!(b.in_size, None);
        let in_size = a.in_size.expect("version 2");
        let in_built = directed && !in_adjacency;
        let mut building = 0;
        for op in operations(a.nodes) {
            let plan = |g: &Graph, budget| {
                planner::plan(&op, g, &machine(), &request(budget, Force::default())).unwrap()
            };
            for budget in [1, 1 << 16, 1 << 20, PLENTY] {
                let (pa, pb) = (plan(&a, budget), plan(&b, budget));
                if in_built && pb.in_lists().is_some() {
                    assert_eq!(in_size.max_degree, 299);
                    assert!(pa.peak_bytes() <= pb.peak_bytes(), "{}", op.name());
                    building += 1;
                } else {
                    assert_eq!(pa.to_json(), pb.to_json(), "{} at {budget}", op.name());
                    assert_eq!(pa.to_string(), pb.to_string());
                }
            }
        }
        assert_eq!(building > 0, in_built);
    }
}

/// A session that kept the raw copy of a directed file without in-lists does not read it
/// for a search that needs the in-lists or the projection: those are built on the
/// compressed lists, and the search runs. Nor for a search forced to stream: the copy is
/// in memory.
#[test]
fn a_kept_raw_copy_is_not_chosen_for_a_search_that_builds_in_lists() {
    let full = directed(300, 900, 6);
    let mut s = directed(300, 900, 6);
    s.inn = None;
    let raw = Force {
        tier: Some(Tier::Raw),
        threads: Some(threads(1)),
        ..Force::default()
    };
    let mut session = Session::new();
    let (plan, got, _) = planned(&s, &search(7, None, "out"), PLENTY, raw, &mut session);
    assert!(got.is_ok() && plan.builds_raw(), "{plan}");
    for direction in ["in", "both"] {
        let op = search(7, None, direction);
        let (plan, got, _) = planned(&s, &op, PLENTY, Force::default(), &mut session);
        assert_eq!(plan.tier(), Tier::Compressed, "{plan}");
        assert_eq!(
            got.unwrap(),
            bits(&full.in_memory(&op).unwrap()),
            "{direction}"
        );
    }
    let op = search(7, None, "out");
    let streamed = Force {
        regime: Some(Regime::Streamed),
        ..Force::default()
    };
    let (plan, got, _) = planned(&s, &op, PLENTY, streamed, &mut session);
    assert_eq!(
        (plan.tier(), plan.regime()),
        (Tier::Compressed, Regime::Streamed)
    );
    assert_eq!(got.unwrap(), bits(&s.in_memory(&op).unwrap()));
}

/// A directed graph's core numbers merge the projection in a phase of its own, which
/// the plan counts; strong components plan their per-node state only and name no
/// smallest budget.
#[test]
fn a_directed_graph_plans_its_merge_and_its_strong_components() {
    let s = directed(300, 900, 4);
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let (plan, got, _) = planned(&s, &kcore(), PLENTY, one, &mut Session::new());
    let names: Vec<&str> = plan.phases().iter().map(|p| p.name).collect();
    assert_eq!(names, ["merging", "kcore"]);
    // The merge decodes both lists twice: it counts, then it fills.
    let g = s.graph();
    let both = g.data_bytes + g.inn.unwrap().data_bytes;
    assert_eq!(plan.phases()[0].bytes_read.unwrap().value, 2 * both);
    // Degrees read the union of both lists once; without in-lists, only the index.
    let read = |graph: &Graph| {
        let plan = planner::plan(&degrees(), graph, &machine(), &request(PLENTY, one));
        plan.unwrap().phases()[0].bytes_read.unwrap().value
    };
    assert_eq!(read(&g), both);
    assert!(
        got.is_ok()
            && plan
                .to_string()
                .contains("merge both directions into memory")
    );
    let strong = strong();
    let plan = planner::plan(&strong, &s.graph(), &machine(), &request(10, one)).unwrap();
    assert!(!plan.bounded());
    let pairs = &[everygraph_kernels::scc::PAIRS][..];
    assert_eq!(plan.unbounded(), Some(("pairs found", pairs)));
    let r = plan.refusal().unwrap();
    assert_eq!(r.shortfall.as_ref().unwrap().smallest_budget_bytes, None);
    assert_eq!(r.ways_forward.len(), 1);
    assert!(
        r.ways_forward[0]
            .python
            .starts_with("g.components(strong=True, memory=")
    );
    // Without its in-adjacency the file answers what the out-lists answer.
    let mut bare = s.graph();
    bare.inn = None;
    assert_eq!(read(&bare), 0);
    let plan = planner::plan(&kcore(), &bare, &machine(), &request(PLENTY, one)).unwrap();
    let names: Vec<&str> = plan.phases().iter().map(|p| p.name).collect();
    assert_eq!(names, ["transposing", "merging", "kcore"]);
    let plan = planner::plan(&degrees(), &bare, &machine(), &request(PLENTY, one)).unwrap();
    assert!(plan.fits());
}

/// A directed graph file without its in-adjacency: a call that needs the in-lists plans
/// their builder, `explain` shows it, the run gives the bits of a file that holds them
/// within the plan's peak, and a second call in the session reads what the first built.
/// The projection is built the same way, from the in-lists built first, and kept too.
#[test]
fn representations_a_file_lacks_are_built_shown_and_kept() {
    let mut s = directed(300, 900, 6);
    let full = directed(300, 900, 6);
    s.inn = None;
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let names = |plan: &Plan| plan.phases().iter().map(|p| p.name).collect::<Vec<_>>();
    let mut session = Session::new();
    for (op, built, rep) in [
        (
            pagerank("full"),
            "transpose the edges into memory",
            Rep::InLists,
        ),
        (
            kcore(),
            "merge both directions into memory",
            Rep::Projection,
        ),
    ] {
        let reference = bits(&full.in_memory(&op).unwrap());
        let (plan, got, peak) = planned(&s, &op, PLENTY, one, &mut session);
        assert_eq!(got.unwrap(), reference, "{}", op.name());
        assert!(peak + s.graph().held <= plan.peak_bytes(), "{plan}");
        let text = plan.to_string();
        assert!(
            text.contains(built) && text.contains("once, kept for later calls"),
            "{text}"
        );
        let first = names(&plan);
        assert!(
            first.len() > 1 && first.last() == Some(&op.name()),
            "{first:?}"
        );
        // Again in the same session: read from what the session kept.
        let (plan, got, _) = planned(&s, &op, PLENTY, one, &mut session);
        assert_eq!(got.unwrap(), reference, "{}", op.name());
        assert_eq!(names(&plan), [op.name()], "{plan}");
        assert!(
            plan.to_string().contains("kept from an earlier call"),
            "{plan}"
        );
        let request = session.request(&s.lists(false), request(PLENTY, one));
        assert!(request.held.iter().any(|h| h.rep == rep && h.usable));
    }
    // A search in both directions reads the projection the session kept.
    let both = search(7, None, "both");
    let (plan, got, _) = planned(&s, &both, PLENTY, one, &mut session);
    assert_eq!(got.unwrap(), bits(&full.in_memory(&both).unwrap()));
    assert_eq!(plan.projection(), Some(planner::Supply::Held));
    // What does not fit beside a call is dropped first.
    let alone = planned(&s, &wcc(), PLENTY, one, &mut Session::new())
        .0
        .peak_bytes();
    let (plan, got, _) = planned(&s, &wcc(), alone, one, &mut session);
    assert!(
        got.is_ok() && plan.drops(Rep::Projection) && plan.drops(Rep::InLists),
        "{plan}"
    );
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "minutes in a debug build; `oracle/run-ci.sh` (the oracle job) runs it in release"
)]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_the_corpus() {
    let mut checked = 0;
    for entry in entries(Corpus::Ci) {
        let p = Projection::new(&entry.graph);
        let s = Stored::of(&p);
        checked += check(&entry.graph.name, &s);
        if s.directed {
            // The same file without its in-adjacency: what a call needs is built.
            let mut bare = Stored::of(&p);
            bare.inn = None;
            let name = format!("{}, no in-lists", entry.graph.name);
            checked += check_against(&name, &bare, &s);
        }
    }
    assert!(checked > 1000, "{checked}");
}

/// A star (one hub of degree 20,000, so k-core samples it and readers grow), a star of
/// 18,000 that k-core does not sample (its list is cut into parts and copied out), and a
/// path: the extremes of the frontier and reader bounds, small enough for a debug build.
#[test]
fn every_choice_gives_the_bits_of_the_in_memory_run_on_a_star_and_a_path() {
    let stars = [("star", star(20_001)), ("star of parts", star(18_001))];
    for (name, s) in stars.into_iter().chain([("path", path(20_001))]) {
        assert!(check(name, &s) > 0);
    }
}

/// A star of `n` nodes: node 0 lists every other node.
fn star(n: u32) -> Stored {
    let mut offsets = vec![0_u64];
    let mut targets = Vec::new();
    for v in 0..n {
        if v == 0 {
            targets.extend(1..n);
        } else {
            targets.push(0);
        }
        offsets.push(targets.len() as u64);
    }
    Stored::new(offsets, targets, false)
}

/// A path of `n` nodes.
fn path(n: u32) -> Stored {
    let mut offsets = vec![0_u64];
    let mut targets = Vec::new();
    for v in 0..n {
        if v > 0 {
            targets.push(v - 1);
        }
        if v + 1 < n {
            targets.push(v + 1);
        }
        offsets.push(targets.len() as u64);
    }
    Stored::new(offsets, targets, false)
}

fn small() -> Stored {
    // Two triangles joined by an edge, and an isolated node.
    let lists: [&[u32]; 7] = [
        &[1, 2],
        &[0, 2],
        &[0, 1, 3],
        &[2, 4, 5],
        &[3, 5],
        &[3, 4],
        &[],
    ];
    let mut offsets = vec![0];
    let mut targets = Vec::new();
    for l in lists {
        targets.extend_from_slice(l);
        offsets.push(targets.len() as u64);
    }
    Stored::new(offsets, targets, false)
}

/// The raw copy is built only when a plan forces it; a later search of the whole graph
/// reads the copy the session holds while its plan fits the budget. Scans and a search
/// cut at a depth never read it.
#[test]
fn the_raw_copy_is_built_only_on_request_and_read_while_it_fits() {
    let s = small();
    let bfs = search(0, None, "out");
    let reference = bits(&s.in_memory(&bfs).unwrap());
    let force = Force {
        threads: Some(threads(4)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..force
    };
    let mut session = Session::new();
    for _ in 0..8 {
        let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
        assert_eq!(got.unwrap(), reference);
        assert!(plan.tier() == Tier::Compressed && !plan.builds_raw());
    }
    let (plan, got, _) = planned(&s, &bfs, PLENTY, raw, &mut session);
    assert_eq!(got.unwrap(), reference);
    assert!(plan.builds_raw());
    let names: Vec<&str> = plan.phases().iter().map(|p| p.name).collect();
    assert_eq!(names, ["decoding", "bfs"]);
    let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
    assert_eq!(got.unwrap(), reference);
    assert!(plan.tier() == Tier::Raw && !plan.builds_raw());
    let near = search(0, Some(1), "out");
    for op in [wcc(), near] {
        let (plan, got, _) = planned(&s, &op, PLENTY, force, &mut session);
        assert!(got.is_ok() && plan.tier() == Tier::Compressed && !plan.builds_raw());
    }
    // A held copy is read exactly while the plan on it fits.
    let on_copy = planned(&s, &bfs, PLENTY, raw, &mut session).0;
    assert!(!on_copy.builds_raw());
    let tight = on_copy.peak_bytes();
    let tier = |budget, session: &mut Session| planned(&s, &bfs, budget, force, session).0.tier();
    assert_eq!(tier(tight, &mut session), Tier::Raw);
    assert_eq!(tier(tight - 1, &mut session), Tier::Compressed);
    // At that budget, on a graph whose arrays take many pages, each stage of the run on
    // the copy reserves no more than the plan counts.
    let s = path(200_000);
    let mut session = Session::new();
    planned(&s, &bfs, PLENTY, raw, &mut session).1.unwrap();
    let tight = planned(&s, &bfs, PLENTY, raw, &mut session).0.peak_bytes();
    let (plan, got, accountant) = planned_budget(&s, &bfs, tight, force, &mut session);
    assert!(plan.tier() == Tier::Raw && !plan.builds_raw(), "{plan}");
    assert_eq!(got.unwrap(), bits(&s.in_memory(&bfs).unwrap()));
    check_stages(&plan, &accountant, s.graph().held, "bfs on a held copy");
}

/// A search builds the raw copy, then k-core runs in the same budget: the copy counts
/// in its plan, it does not fit beside k-core, so the plan drops it first and the run
/// fits. Beside an operation it fits with, the copy is kept and counted.
#[test]
fn a_held_copy_counts_in_every_plan_and_is_dropped_when_it_does_not_fit() {
    let s = path(20_001);
    let bfs = search(0, None, "out");
    let core = kcore();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..one
    };
    let ledger = |p: Plan| p.peak_bytes() - p.reserve();
    let with_raw = ledger(planned(&s, &bfs, PLENTY, raw, &mut Session::new()).0);
    let alone = ledger(planned(&s, &core, PLENTY, one, &mut Session::new()).0);
    let room = (with_raw * 10 / 9 + 1).max(alone);
    let budget = room + everygraph_core::reserve(1, s.graph().bytes, room);
    let accountant = Arc::new(Budget::new(budget));
    let memory = Memory::from(Arc::clone(&accountant));
    let mut session = Session::new();
    let (plan, got) = planned_in(&s, &bfs, budget, raw, &mut session, &memory);
    assert!(got.is_ok() && plan.builds_raw(), "{plan}");
    let held = session.raw_bytes().expect("the copy is built");
    assert!(
        alone + held > room,
        "the test needs a copy that does not fit beside"
    );
    let (plan, got) = planned_in(&s, &core, budget, one, &mut session, &memory);
    assert!(plan.fits() && plan.drops(Rep::Raw), "{plan}");
    assert_eq!(got.unwrap(), bits(&s.in_memory(&core).unwrap()));
    assert!(session.raw_bytes().is_none());
    // Beside an operation that fits with it, the copy is kept and counted.
    let mut kept = Session::new();
    let _ = planned(&s, &bfs, PLENTY, raw, &mut kept);
    let held = kept.raw_bytes().unwrap();
    let (plan, _, _) = planned(&s, &degrees(), PLENTY, one, &mut kept);
    let degrees = planned(&s, &degrees(), PLENTY, one, &mut Session::new()).0;
    let ledger = |p: &Plan| p.peak_bytes() - p.reserve();
    assert!(!plan.drops(Rep::Raw) && ledger(&plan) == ledger(&degrees) + held);
    assert!(kept.raw_bytes().is_some());
}

/// A forced choice meets the checks of an automatic one: a forced raw tier that cannot
/// run is refused, and a held copy counts beside a kept result. A list of 2^32 − 1
/// entries has a raw copy where a segment holds it: on 64-bit targets (ADR 0002).
#[test]
fn a_forced_choice_is_checked_as_an_automatic_one() {
    let s = path(1000);
    let bfs = search(0, None, "out");
    let raw = Force {
        tier: Some(Tier::Raw),
        threads: Some(threads(1)),
        ..Force::default()
    };
    let streamed = Force {
        regime: Some(Regime::Streamed),
        ..raw
    };
    let plan = planner::plan(&bfs, &s.graph(), &machine(), &request(PLENTY, streamed)).unwrap();
    assert_eq!(plan.refusal().map(|r| r.error), Some("Unsupported"));
    let mut hub = s.graph();
    hub.max_degree = u32::MAX;
    let plan = planner::plan(&bfs, &hub, &machine(), &request(PLENTY, raw)).unwrap();
    let refused = plan.refusal().map(|r| r.error);
    let expected = cfg!(target_pointer_width = "32").then_some("Unsupported");
    assert_eq!(refused, expected, "{plan}");
    let held = planner::Held {
        rep: Rep::Raw,
        bytes: 1000,
        usable: true,
    };
    let mut kept = s.graph();
    kept.kept = true;
    let op = wcc();
    let at = |force, held: Option<planner::Held>| {
        let r = Request {
            held: held.into_iter().collect(),
            ..request(PLENTY, force)
        };
        let plan = planner::plan(&op, &kept, &machine(), &r).unwrap();
        // The ledger's part: the reserve grows with it by its page tables.
        plan.peak_bytes() - plan.reserve()
    };
    assert_eq!(at(raw, Some(held)), at(raw, None) + 1000);
    assert_eq!(
        at(Force::default(), Some(held)),
        at(Force::default(), None) + 1000
    );
}

/// A session that built the raw copy of a path, asked for a BFS on a star, drops the
/// path's copy and gives the star's distances.
#[test]
fn a_session_belongs_to_one_graph() {
    let (p, s) = (path(1000), star(1000));
    let bfs = search(0, None, "out");
    let force = Force {
        threads: Some(threads(2)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..force
    };
    let mut session = Session::new();
    let _ = planned(&p, &bfs, PLENTY, raw, &mut session);
    assert!(session.raw_bytes().is_some());
    let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
    assert!(plan.drops(Rep::Raw) && plan.tier() == Tier::Compressed);
    assert_eq!(got.unwrap(), bits(&s.in_memory(&bfs).unwrap()));
    assert!(session.raw_bytes().is_none());
}

/// A plan sized for serving a kept result serves it from the file, by the lookup it was
/// made with; a plan told of a result that the file does not keep is refused, with
/// nothing reserved.
#[test]
fn a_kept_result_is_served_by_the_lookup_the_plan_was_made_with() {
    let mut s = path(20_001);
    let op = wcc();
    let shape = Shape {
        directed: false,
        in_lists: false,
    };
    let reference = Table::new(op.result(shape), s.in_memory(&op).unwrap(), s.nodes()).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    assert!(run::kept(&s.file, &op, false, s.nodes()).unwrap().is_none());
    s.file = graph_file(&s.out, Some((&op, &reference)));
    assert!(run::kept(&s.file, &op, false, s.nodes()).unwrap().is_some());
    assert!(
        run::kept(&s.file, &kcore(), false, s.nodes())
            .unwrap()
            .is_none()
    );
    let mut graph = s.graph();
    graph.kept = true;
    let heap = s.lists(false);
    let plan = planner::plan(&op, &graph, &machine(), &request(PLENTY, one)).unwrap();
    let served = plan.peak_bytes();
    let plan = planner::plan(&op, &graph, &machine(), &request(served, one)).unwrap();
    assert!(plan.fits() && plan.kept());
    let accountant = Arc::new(Budget::new(served));
    let memory = Memory::from(Arc::clone(&accountant));
    let got = execute(&plan, &heap, &memory, &mut Session::new(), &|_| {}, None).unwrap();
    assert_eq!(bits(&got), bits(&reference));
    // A kept result the file does not hold: refused before any reservation.
    let other = Stored::new(s.out.offsets.clone(), s.out.targets.clone(), false);
    let accountant = Arc::new(Budget::new(served));
    let memory = Memory::from(Arc::clone(&accountant));
    let lists = other.lists(false);
    let refused = execute(&plan, &lists, &memory, &mut Session::new(), &|_| {}, None);
    assert!(matches!(refused, Err(RunError::Refused(_))), "{refused:?}");
    assert_eq!(accountant.peak(), 0);
}

/// The planner takes fewer threads before it refuses, since each holds a reader of a
/// hub's length (a star). The refused plan is the one on the threads it would choose:
/// its refusal says what that needs, on how many threads, and offers two budgets, the
/// one-thread budget and the budget for all those threads.
#[test]
fn the_smallest_budget_is_the_one_of_the_fewest_threads() {
    let s = star(200_001);
    let op = kcore();
    let at = |t| {
        let force = Force {
            threads: Some(threads(t)),
            ..Force::default()
        };
        planner::plan(&op, &s.graph(), &machine(), &request(PLENTY, force))
            .unwrap()
            .peak_bytes()
    };
    let (many, one) = (at(4), at(1));
    assert!(one < many);
    let ask =
        |b| planner::plan(&op, &s.graph(), &machine(), &request(b, Force::default())).unwrap();
    let chosen = ask(PLENTY).threads();
    assert!(chosen.get() > 1);
    let plan = ask(one);
    assert!(plan.fits() && plan.threads() == threads(1));
    let refused = ask(one - 1);
    assert_eq!(refused.threads(), chosen);
    let all = at(chosen.get());
    assert_eq!(refused.peak_bytes(), all);
    let r = refused.refusal().unwrap();
    let shortfall = r.shortfall.as_ref().unwrap();
    assert_eq!(shortfall.smallest_budget_bytes, Some(one));
    assert_eq!(shortfall.needs_bytes, all);
    let on = format!(" on {chosen} threads: ");
    assert!(
        r.why.starts_with("kcore needs ") && r.why.contains(&on),
        "{}",
        r.why
    );
    let ways: Vec<(&str, Option<u64>)> = r
        .ways_forward
        .iter()
        .map(|w| (w.note.as_str(), w.needs_bytes))
        .collect();
    let every = format!("the budget for all {chosen} threads");
    assert_eq!(
        ways,
        [
            ("the smallest budget that works (1 thread)", Some(one)),
            (every.as_str(), Some(all)),
        ]
    );
    assert!(refused.to_string().ends_with(&format!(
        "  Ways forward:\n    --memory {:<15} the smallest budget that works (1 thread)\n    \
         --memory {:<15} {every}",
        planner::typed(one),
        planner::typed(all)
    )));
    // Both round to the same budget: one way, the smallest.
    let forced = Force {
        threads: Some(chosen),
        ..Force::default()
    };
    let r = planner::plan(&op, &s.graph(), &machine(), &request(1, forced)).unwrap();
    let notes: Vec<&str> = r
        .refusal()
        .unwrap()
        .ways_forward
        .iter()
        .map(|w| w.note.as_str())
        .collect();
    assert_eq!(notes, ["the smallest budget that works"]);
}

#[test]
fn threads_are_the_physical_cores_and_fewer_for_a_small_graph() {
    let s = small();
    let op = wcc();
    let plan = |r: Request| planner::plan(&op, &s.graph(), &machine(), &r).unwrap();
    assert_eq!(
        plan(request(PLENTY, Force::default())).threads(),
        threads(1)
    );
    let mut big = s.graph();
    big.entries = 1 << 40;
    let plan = |r: Request| planner::plan(&op, &big, &machine(), &r).unwrap();
    assert_eq!(plan(Request::default()).threads(), threads(16));
    let asked = Request {
        threads: Some((threads(4), Origin::Argument)),
        ..Request::default()
    };
    assert_eq!(plan(asked).threads(), threads(4));
}

#[test]
fn advice_is_random_only_for_random_access_over_its_budget() {
    assert_eq!(advice(true, Regime::Mapped, 10, 9), AccessHint::Random);
    assert_eq!(advice(true, Regime::Mapped, 9, 9), AccessHint::Normal);
    assert_eq!(advice(false, Regime::Mapped, 10, 9), AccessHint::Normal);
    assert_eq!(advice(true, Regime::InMemory, 10, 9), AccessHint::WillNeed);
}

/// Where the system gives no memory figure, the budget stands for the memory the page
/// cache could use: the edges are in memory when they fit beside the state.
#[test]
fn the_regime_follows_the_edges_beside_the_state() {
    let s = small();
    let op = degrees();
    let plan =
        |b| planner::plan(&op, &s.graph(), &machine(), &request(b, Force::default())).unwrap();
    let state = plan(PLENTY).peak_bytes();
    let edges = s.out.index.data_bytes();
    assert_eq!(plan(state + edges).regime(), Regime::InMemory);
    assert_eq!(plan(state + edges - 1).regime(), Regime::Mapped);
    assert!(plan(state).fits() && !plan(state - 1).fits());
}

/// The obvious choice with the machine's figures (ADR 0031, step 2): in memory when the
/// holders fit and the data part S is within M, the memory the operating system could give
/// the page cache beside the run; otherwise a scan streams and a search reads the map as
/// needed. M = min(machine available, limit available) − what the process's ledger holds
/// elsewhere − the plan's peak, and each figure counts the page cache it can reclaim, the
/// cached bytes of the data part among them, once. A data part the page cache holds but
/// cannot keep beside the run's peak streams. A budget that leaves only a little of what
/// is available, as the default of P-11 does, still plans in memory a cold graph that the
/// page cache can keep. The threads are the same on both sides of the switch, and the plan
/// says why.
#[test]
fn the_regime_follows_the_page_cache_beside_the_run() {
    let s = path(200_000);
    let (rank, bfs) = (pagerank("full"), search(0, None, "out"));
    let data = s.out.index.data_bytes();
    let in_memory = Force {
        regime: Some(Regime::InMemory),
        ..Force::default()
    };
    let held = |op| planner::plan(op, &s.graph(), &machine(), &request(PLENTY, in_memory)).unwrap();
    let peak = |op| held(op).peak_bytes();
    // The edges do not fit beside the state in the budget: only the page cache can
    // keep them.
    let budget = peak(&rank) + data - 1;
    let plan_in =
        |op, budget, available: u64, limit: Option<u64>, cached: Option<u64>, elsewhere| {
            let memory = SystemMemory::new(1 << 40, available, limit.map(|_| 1 << 40), limit);
            let machine = Machine {
                memory: Some(memory),
                ..machine()
            };
            let graph = Graph {
                stored: cached.map(|cached| planner::Stored {
                    cached: Some(cached),
                    direct: Ok(()),
                }),
                ..s.graph()
            };
            let request = Request {
                elsewhere,
                ..request(budget, Force::default())
            };
            planner::plan(op, &graph, &machine, &request).unwrap()
        };
    let plan = |op, available, limit, cached, elsewhere| {
        plan_in(op, budget, available, limit, cached, elsewhere)
    };
    let (p, threads) = (peak(&rank), plan(&rank, 0, None, Some(0), 0).threads());
    assert!(threads.get() > 1);
    let expect = |plan: Plan, regime, reason: &str| {
        assert_eq!(plan.regime(), regime, "{plan}");
        assert_eq!(plan.threads(), threads, "{plan}");
        let doc = json(&plan.to_json());
        assert!(
            doc["regime"]["reason"].as_str().unwrap().ends_with(reason),
            "{doc}"
        );
    };
    let keeps = "the page cache can keep the graph: 600 kB free";
    let fits = "the graph fits the memory budget";
    assert_eq!(data, 599_998);
    expect(
        plan(&rank, p + data, None, Some(0), 0),
        Regime::InMemory,
        keeps,
    );
    expect(
        plan(&rank, p + data - 1, None, Some(0), 0),
        Regime::Streamed,
        "of it",
    );
    expect(
        plan(&rank, p + data + 7, None, Some(0), 8),
        Regime::Streamed,
        "of it",
    );
    // The available memory counts the cached bytes once: a data part the page cache
    // holds is in memory only while it can keep it beside the run's peak.
    expect(
        plan(&rank, p + data, None, Some(data), 0),
        Regime::InMemory,
        "holds the graph",
    );
    expect(
        plan(&rank, p + data - 1, None, Some(data), 0),
        Regime::Streamed,
        "of it",
    );
    // What a limit leaves counts the page cache charged to it as free, as the probe
    // reports it (its usage less the file pages): the cached bytes are not added again.
    // As under `MemoryMax=1G` with S = 600 MB of which 400 MB are cached in the group, a
    // peak of 400 MB and 100 MB used besides: the limit leaves 900 MB, M = 500 MB < S.
    let (cached, plenty) = (data * 2 / 3, 1 << 39);
    let limited = |left, cached| plan(&rank, plenty, Some(left), Some(cached), 0);
    expect(limited(p + data, cached), Regime::InMemory, keeps);
    expect(limited(p + data - 1, cached), Regime::Streamed, "of it");
    // A container whose limit leaves S beside a run it cannot keep S beside: the first
    // call filled the page cache, charged to the limit; the second's peak would evict part
    // of S on every pass, so it streams, buffered from what the page cache holds.
    let second = limited(p + data - 1, data);
    expect(second.clone(), Regime::Streamed, "of it");
    assert_eq!(second.read_mode(), ReadMode::Buffered, "{second}");
    expect(limited(p + data, data), Regime::InMemory, "holds the graph");
    // A graph that was never written is in memory.
    expect(plan(&rank, 0, None, None, 0), Regime::InMemory, fits);
    // A search reads lists at random: it never streams by itself.
    let search = |available| plan(&bfs, available, None, Some(0), 0).regime();
    assert_eq!(search(peak(&bfs) + data), Regime::InMemory);
    assert_eq!(search(peak(&bfs) + data - 1), Regime::Mapped);
    // At the smallest budget the plan fits, the holders fit exactly and the plan is in
    // memory.
    let smallest = plan_in(&rank, p, plenty, None, Some(0), 0);
    expect(smallest.clone(), Regime::InMemory, "550 GB free");
    assert_eq!(smallest.peak_bytes(), p);
    // The edges fit the budget beside the holders exactly when the ledger leaves their
    // bytes; one byte less and only the page cache keeps them.
    let ledger = p - held(&rank).reserve();
    let edges_fit = ledger + data + reserve(threads.get(), s.graph().bytes, ledger + data);
    let at = |b| plan_in(&rank, b, plenty, None, Some(0), 0);
    assert_eq!(at(edges_fit).ledger(), ledger + data);
    expect(at(edges_fit), Regime::InMemory, fits);
    expect(at(edges_fit - 1), Regime::InMemory, "free");
    // All that is available but a little for the budget, as P-11's default leaves it.
    let available = 4 * (p + data);
    let machine = Machine {
        memory: Some(SystemMemory::new(1 << 40, available, None, None)),
        ..machine()
    };
    let near_all = request(available - (1 << 20), Force::default());
    let plan = planner::plan(&rank, &s.graph(), &machine, &near_all).unwrap();
    assert_eq!(plan.regime(), Regime::InMemory, "{plan}");
}

/// Where the system reports no memory figure (wasm32, a platform with no memory query),
/// the default budget is the smallest that fits the plan on its threads (P-11). The
/// budget stands for the memory the page cache could use and leaves it none, so a
/// written graph stays on disk, a graph never written is in memory, and the plan says
/// why its budget is no larger.
#[test]
fn without_a_memory_figure_the_default_budget_is_the_smallest_that_fits() {
    let s = path(200_000);
    let why = "the system reports no memory figure";
    for op in [pagerank("full"), search(0, None, "out")] {
        let plenty = planner::plan(
            &op,
            &s.graph(),
            &machine(),
            &request(PLENTY, Force::default()),
        );
        let plenty = plenty.unwrap();
        // What the ledger holds for other calls changes nothing: no figure is read.
        for elsewhere in [0, 1 << 30] {
            let default = Request {
                elsewhere,
                ..Request::default()
            };
            let plan = planner::plan(&op, &s.graph(), &machine(), &default).unwrap();
            assert!(plan.fits() && plan.regime() != Regime::InMemory, "{plan}");
            assert_eq!(plan.threads(), plenty.threads(), "{plan}");
            assert_eq!(plan.budget(), plan.peak_bytes(), "{plan}");
            let text = plan.to_string();
            let smallest = format!("the budget is the smallest that fits: {why}");
            assert!(text.contains(&smallest), "{text}");
            assert!(text.contains("stay on disk"), "{text}");
            let doc = json(&plan.to_json());
            check_schema("plan:1", &doc);
            assert_eq!(doc["budget"]["memory_from"], "default", "{doc}");
            assert_eq!(doc["regime"]["reason"], why, "{doc}");
            assert!(doc["machine"].get("memory_bytes").is_none(), "{doc}");
            // The smallest: a byte less does not fit on those threads.
            let fixed = Force {
                threads: Some(plan.threads()),
                ..Force::default()
            };
            let below = request(plan.budget() - 1, fixed);
            let below = planner::plan(&op, &s.graph(), &machine(), &below).unwrap();
            assert!(!below.fits(), "{below}");
        }
        // The same graph, never written: in memory within the same kind of budget.
        let unwritten = Graph {
            stored: None,
            ..s.graph()
        };
        let plan = planner::plan(&op, &unwritten, &machine(), &Request::default()).unwrap();
        assert!(plan.fits() && plan.regime() == Regime::InMemory, "{plan}");
        assert_eq!(plan.budget(), plan.peak_bytes(), "{plan}");
        assert_eq!(
            json(&plan.to_json())["regime"]["reason"],
            "the graph fits the memory budget"
        );
        assert!(plan.to_string().contains(why), "{plan}");
        // A budget the caller gives stands for the memory, as before: the reason is the
        // budget's arithmetic.
        let given = planner::plan(
            &op,
            &s.graph(),
            &machine(),
            &request(PLENTY, Force::default()),
        );
        assert!(!given.unwrap().to_string().contains(why));
    }
}

/// A graph whose compressed edges do not fit beside the state is streamed when the
/// stream's readers do: the plan fits, gives the bits of the in-memory run, and the
/// run reserves no more than the plan's peak. The edges of the path are not in the
/// budget; only the windows are. Without a forced thread count the planner takes the
/// most threads the plan fits on, and no fewer to hold the edges.
#[test]
fn edges_that_do_not_fit_are_streamed_within_the_planned_peak() {
    let s = path(200_000);
    let op = pagerank("full");
    let reference = bits(&s.in_memory(&op).unwrap());
    // On 4 threads: on fewer, the decode readers are smaller and the edges fit.
    let four = Force {
        threads: Some(threads(4)),
        ..Force::default()
    };
    let in_memory = planner::plan(&op, &s.graph(), &machine(), &request(PLENTY, four)).unwrap();
    assert_eq!(in_memory.regime(), Regime::InMemory);
    let budget = in_memory.peak_bytes() + s.out.index.data_bytes() - 1;
    let (plan, got, peak) = planned(&s, &op, budget, four, &mut Session::new());
    assert_eq!(plan.regime(), Regime::Streamed, "{plan}");
    assert!(plan.fits() && plan.window() > 0, "{plan}");
    assert!(plan.to_string().contains("read in passes"), "{plan}");
    assert_eq!(got.unwrap(), reference);
    assert!(
        peak <= plan.peak_bytes() && plan.peak_bytes() <= budget,
        "reserved {peak}, planned {}, budget {budget}",
        plan.peak_bytes()
    );
    let free = planned(&s, &op, budget, Force::default(), &mut Session::new());
    assert_eq!(free.0.threads(), plan.threads(), "{}", free.0);
    assert!(free.0.fits() && free.2 <= free.0.peak_bytes());
    assert_eq!(free.1.unwrap(), reference);
}

#[test]
fn a_budget_above_the_machine_is_a_usage_error_and_above_free_memory_is_honoured() {
    let s = small();
    let mut m = machine();
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        None,
        None,
    ));
    let op = kcore();
    let refused = planner::plan(
        &op,
        &s.graph(),
        &m,
        &request(80_000_000_000, Force::default()),
    )
    .unwrap_err();
    assert_eq!(refused.error, "UsageError");
    check_schema("error:1", &json(&refused.to_json()));
    let plan = planner::plan(
        &op,
        &s.graph(),
        &m,
        &request(40_000_000_000, Force::default()),
    )
    .unwrap();
    assert!(plan.fits());
    assert_eq!(
        json(&plan.to_json())["budget"]["above_free"],
        Value::Bool(true)
    );
    // The default follows what is free, less the reserve of the process and the plan's
    // threads (P-11): the share of the machine is more.
    let default = planner::plan(&op, &s.graph(), &m, &Request::default()).unwrap();
    assert_eq!(default.threads(), plan.threads());
    assert_eq!(
        default.budget(),
        16_000_000_000 - reserve(plan.threads().get(), 0, 0)
    );
    assert_eq!(
        json(&default.to_json())["budget"]["memory_from"],
        Value::String("default".to_owned())
    );
    // On an idle machine it is the share of the memory the process may use: of the
    // limit, when one is set.
    for (limit, share) in [
        (None, 51_200_000_000),
        (Some(10_000_000_000), 8_000_000_000_u64),
    ] {
        m.memory = Some(SystemMemory::new(
            64_000_000_000,
            60_000_000_000,
            limit,
            limit,
        ));
        let idle = planner::plan(&op, &s.graph(), &m, &Request::default()).unwrap();
        assert_eq!(idle.budget(), share);
    }
    // Windows: the commit charge left bounds it.
    m.memory = Some(
        SystemMemory::new(64_000_000_000, 60_000_000_000, None, None).with_commit(4_000_000_000),
    );
    let committed = planner::plan(&op, &s.graph(), &m, &Request::default()).unwrap();
    assert_eq!(
        committed.budget(),
        4_000_000_000 - reserve(plan.threads().get(), 0, 0)
    );
}

/// Memory and free space the platform does not report are absent from the plan, never 0
/// (`docs/ux-contract.md` § 3.6); what it reports is written.
#[test]
fn memory_the_platform_does_not_report_is_absent_from_the_plan() {
    let s = small();
    let mut m = Machine {
        storage: None,
        ..machine()
    };
    let unknown = planner::plan(&kcore(), &s.graph(), &m, &Request::default()).unwrap();
    let doc = json(&unknown.to_json());
    check_schema("plan:1#/$defs/machine", &doc["machine"]);
    check_schema("plan:1#/properties/scratch", &doc["scratch"]);
    assert!(doc["machine"].get("memory_bytes").is_none(), "{doc}");
    assert!(doc["machine"].get("memory_free_bytes").is_none(), "{doc}");
    assert!(doc["scratch"].get("free_bytes").is_none(), "{doc}");
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        None,
        None,
    ));
    let known = planner::plan(&kcore(), &s.graph(), &m, &Request::default()).unwrap();
    let doc = json(&known.to_json());
    assert_eq!(doc["machine"]["memory_bytes"], 64_000_000_000_u64, "{doc}");
    assert_eq!(
        doc["machine"]["memory_free_bytes"], 16_000_000_000_u64,
        "{doc}"
    );
}

#[test]
fn a_refusal_offers_only_what_works() {
    let s = small();
    let full = pagerank("full");
    let low = pagerank("low");
    let plan = |op: &Call, b| {
        planner::plan(op, &s.graph(), &machine(), &request(b, Force::default())).unwrap()
    };
    let need_low = plan(&low, PLENTY).peak_bytes();
    let refused = plan(&full, need_low);
    let ways: Vec<&str> = refused
        .refusal()
        .unwrap()
        .ways_forward
        .iter()
        .map(|w| w.command.as_str())
        .collect();
    assert_eq!(ways.len(), 2, "{ways:?}");
    assert!(ways[0].starts_with("--memory ") && ways[1] == "--precision low");
    let refused = plan(&full, need_low - 1);
    assert_eq!(refused.refusal().unwrap().ways_forward.len(), 1);
    // No budget on a machine smaller than the smallest: no `--memory` line (P-15), and
    // the smallest budget is still named (M-5).
    let mut m = machine();
    m.memory = Some(SystemMemory::new(100, 50, None, None));
    let p = planner::plan(&full, &s.graph(), &m, &request(10, Force::default())).unwrap();
    let r = p.refusal().unwrap();
    assert_eq!(
        r.shortfall.as_ref().unwrap().smallest_budget_bytes,
        Some(p.peak_bytes())
    );
    assert!(
        r.ways_forward[0]
            .command
            .starts_with("a machine with at least")
    );
}

#[test]
fn smallest_budgets_are_typed_rounded_up() {
    assert_eq!(planner::typed(5_598_053_768), "6GB");
    assert_eq!(planner::typed(1_200_000_001), "1.5GB");
    assert_eq!(planner::typed(100_000_001), "200MB");
    // Below 100 MB, two significant digits.
    assert_eq!(planner::typed(2_860_001), "2.9MB");
    assert_eq!(planner::typed(64), "64B");
    assert_eq!(planner::typed(1_501), "1.6kB");
    assert_eq!(planner::typed(99_000_001), "100MB");
}

// ---- Documents ----------------------------------------------------------------------

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn plans_and_refusals_are_valid_against_the_closed_schemas() {
    let s = small();
    let mut m = machine();
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        Some(32_000_000_000),
        None,
    ));
    let mut directed = s.graph();
    directed.directed = true;
    let mut kept = s.graph();
    kept.kept = true;
    let raw = Force {
        tier: Some(Tier::Raw),
        ..Force::default()
    };
    for op in operations(7) {
        for (graph, budget, force) in [
            (s.graph(), PLENTY.min(1 << 30), Force::default()),
            (s.graph(), 1 << 30, raw),
            (s.graph(), 100, Force::default()),
            (directed.clone(), 1 << 30, Force::default()),
            (kept.clone(), 1 << 30, Force::default()),
        ] {
            let plan = planner::plan(&op, &graph, &m, &request(budget, force)).unwrap();
            let doc = json(&plan.to_json());
            let high = holders_add_up(&doc, plan.stages(), plan.refusal(), plan.fits());
            assert_eq!(high, plan.high_bytes(), "{doc}");
            let value = plan.peak_bytes();
            let capped = high.unwrap_or(u64::MAX).min(budget).max(value);
            assert_eq!(
                doc["estimate"]["peak_memory_bytes"]["high"], capped,
                "{doc}"
            );
            // The text form is the step table of `explain`.
            let text = plan.to_string();
            assert!(
                text.starts_with(&format!("Plan for {}() on test.eg", op.name())),
                "{text}"
            );
        }
    }
    // The plan of a build, admitted or refused before any work, on integer and text
    // identifiers: its holders are its own, its basis is the sample's, and it reads no
    // graph file.
    for (directed, prefix, budget) in [
        (false, "", 1 << 30),
        (true, "n", 1 << 30),
        (true, "", 40 << 20),
        (false, "n", 1 << 20),
    ] {
        use everygraph_ingest::build::DirectedFrom;
        use everygraph_ingest::hooks::open_with_chunk;
        use everygraph_ingest::text::TextOptions;
        let (text, input) = build_keys(5_000, 1_000, 4_096, directed, prefix);
        let reader =
            open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), 4_096).unwrap();
        let site = planner::BuildSite {
            python: "eg.read(\"e.txt\")",
            command: "everygraph ingest e.txt",
            input: std::path::Path::new("e.txt"),
            input_bytes: text.len() as u64,
            layout: reader.layout(),
            kept: &[],
            directed_from: DirectedFrom::Caller,
            scratch: std::path::Path::new("."),
            scratch_from: Origin::Default,
            scratch_storage: Some(Storage {
                memory_backed: false,
                free_bytes: 1 << 40,
            }),
            output: Some(std::path::Path::new("e.eg")),
            output_storage: None,
        };
        let plan = planner::build(&input, &m, &request(budget, Force::default())).unwrap();
        let doc = json(&plan.to_json(&site));
        // The per-node state has no bound before the input is read. Admitted, the build
        // holds its budget until its cut decides it; refused, it needs its largest stage
        // at the least, which is above the budget.
        let high = holders_add_up(&doc, plan.stages(), plan.refusal(), plan.fits());
        assert_eq!(high, None, "{doc}");
        let peak = &doc["estimate"]["peak_memory_bytes"];
        let least = largest_stage(&doc);
        if plan.fits() {
            assert!(least <= budget, "{doc}");
            assert_eq!(
                (&peak["value"], &peak["high"]),
                (&budget.into(), &budget.into())
            );
        } else {
            assert!(least > budget, "{doc}");
            assert_eq!(
                (&peak["value"], &peak["high"]),
                (&least.into(), &least.into())
            );
        }
        for e in ["peak_memory_bytes", "scratch_bytes", "output_bytes"] {
            assert_eq!(doc["estimate"][e]["basis"], "sampled", "{doc}");
        }
        let regime = &doc["regime"];
        assert!(regime["read_mode"].is_null() && regime["read_mode_reason"].is_null());
        assert_eq!(regime["resident_share"], 0);
        assert_eq!(doc["detected"]["edges"]["directed"], directed);
        let kind = if prefix.is_empty() { "integer" } else { "text" };
        assert_eq!(doc["detected"]["ids"]["kind"], kind);
        assert_eq!(doc["fits"], budget == 1 << 30, "{doc}");
    }
}

/// The largest stage of the plan document `doc` at its least: its holders' least added up.
fn largest_stage(doc: &Value) -> u64 {
    let mut sums: BTreeMap<&str, u64> = BTreeMap::new();
    for h in doc["holders"].as_array().unwrap() {
        *sums.entry(h["stage"].as_str().unwrap()).or_default() +=
            h["least_bytes"].as_u64().unwrap();
    }
    sums.into_values().max().unwrap_or(0)
}

/// Checks the plan document `doc` of a plan of `stages`, refused as `refusal`, against
/// the closed plan schema and § 3.6: holders come stage by stage, each stage's name its
/// own; the least of the peak is its largest stage at the least; a refusal is the error
/// document. Returns the largest stage at the most, `None` without a bound.
fn holders_add_up(
    doc: &Value,
    stages: &[Stage],
    refusal: Option<&Refusal>,
    fits: bool,
) -> Option<u64> {
    check_schema("plan:1", doc);
    assert_eq!(doc["fits"], Value::Bool(fits));
    let mut sums: BTreeMap<&str, (u64, Option<u64>)> = BTreeMap::new();
    let mut order: Vec<&str> = doc["holders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["stage"].as_str().unwrap())
        .collect();
    order.dedup();
    let ran: Vec<&str> = stages.iter().map(|s| s.name).collect();
    assert_eq!(order, ran, "{doc}");
    for h in doc["holders"].as_array().unwrap() {
        let (least, most) = sums
            .entry(h["stage"].as_str().unwrap())
            .or_insert((0, Some(0)));
        *least += h["least_bytes"].as_u64().unwrap();
        *most = most.zip(h["most_bytes"].as_u64()).map(|(a, b)| a + b);
    }
    let low = sums.values().map(|s| s.0).max();
    assert_eq!(
        low,
        doc["estimate"]["peak_memory_bytes"]["low"].as_u64(),
        "{doc}"
    );
    match refusal {
        Some(r) => {
            check_schema("error:1", &json(&r.to_json()));
            assert_eq!(doc["refusal"], json(&r.to_json()));
        }
        None => assert!(doc["refusal"].is_null()),
    }
    sums.values().try_fold(0, |high, s| Some(high.max(s.1?)))
}

#[test]
fn a_refusal_states_its_arithmetic() {
    let s = small();
    let op = wcc();
    let plan = planner::plan(&op, &s.graph(), &machine(), &request(10, Force::default())).unwrap();
    let doc = json(&plan.refusal().unwrap().to_json());
    assert_eq!(doc["error"], "InsufficientBudget");
    assert_eq!(doc["arithmetic"]["count"], 7);
    // 7 × 12 bytes, the roots' offsets (24), one partial value (8) and the start and end
    // of the one reduction block (8): 124 bytes, 17 a node.
    assert_eq!(doc["arithmetic"]["bytes_each"], 17);
    assert_eq!(doc["smallest_budget_bytes"], plan.peak_bytes());
    assert_eq!(doc["changed"], Value::Bool(false));
}

/// Both forms of a plan, whole: the step table of `explain` and the plan document. They
/// predict no time (P-19), name no storage kind, and are valid against the closed plan
/// schema.
#[test]
fn both_forms_of_a_plan_match_the_contract_without_a_predicted_time() {
    let s = small();
    let mut m = machine();
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        Some(32_000_000_000),
        None,
    ));
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let plan = |op, budget| planner::plan(&op, &s.graph(), &m, &request(budget, one)).unwrap();
    let (fits, refused) = (plan(pagerank("full"), 1 << 30), plan(wcc(), 100));
    assert_eq!(
        fits.to_string(),
        "\
Plan for pagerank() on test.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
  fits     peak 18.9 MB of 1.1 GB budget (--memory)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory              256 B
  2  compute ranks                    memory            12.4 kB   at most 101 passes
  3  write the result                 disk                    —

  stages
    pagerank, at its peak                                      18.9 MB
      graph indexes                                              136 B
      strengths                  7 × 8 bytes                      56 B
      ranks                      7 × 24 bytes                    168 B
      node sets                                                   16 B
      partial values                                            ≤ 16 B
      read buffers               1 × 12.4 kB                 ≤ 12.4 kB
      outside the ledger         reserve                       18.9 MB

  why      7 nodes × 36 bytes = 256 B of state
           the edges (20 B) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  1 · reads: pagerank warmed ahead"
    );
    assert_eq!(
        refused.to_string(),
        "\
Plan for components() on test.eg
  fits     no — needs 18.9 MB, the budget is 100 B

  1  keep per-node state              memory              124 B
  2  join components                  edges from disk   12.4 kB   1 pass
  3  write the result                 disk                    —

  stages
    components, at its peak                                    18.9 MB
      graph indexes                                              136 B
      labels, sizes and numbers                                  108 B
      partial values                                            ≤ 16 B
      read buffers               1 × 12.4 kB                 ≤ 12.4 kB
      outside the ledger         reserve                       18.9 MB

  why      7 nodes × 17 bytes = 124 B of state
           the edges (20 B) stay on disk and are read as needed
  reads    mapped · in place, through the graph file's memory map
  threads  1 · reads: components default read-ahead

  Ways forward:
    --memory 19MB            the smallest budget that works"
    );
    let doc = json(&fits.to_json());
    assert_eq!(
        doc,
        json(
            r#"{"schema":1,"operation":"pagerank",
            "parameters":{"damping":0.85,"max_iter":100,"precision":"full","tol":1e-6},
            "input":null,
            "graph":{"path":"graphs/test.eg","bytes":20,"nodes":7,"edges":14,"directed":false,
                "hints":{"largest_component":null,"levels":null}},
            "detected":null,
            "machine":{"cores":16,"hardware_threads":32,"memory_bytes":32000000000,
                "memory_free_bytes":16000000000,"memory_limit_bytes":32000000000},
            "budget":{"memory_bytes":1073741824,"memory_from":"argument","above_free":false,
                "threads":1,"threads_from":"default"},
            "regime":{"name":"in_memory","reason":"the graph fits the memory budget",
                "working_bytes":20,"ratio":1.862645149230957e-8,"read_mode":"mapped",
                "read_mode_reason":"in place, through the graph file's memory map",
                "resident_share":0},
            "holders":[
                {"name":"graph indexes","stage":"pagerank","least_bytes":136,"most_bytes":136,
                    "elastic":false,"reclaimable":false},
                {"name":"strengths","stage":"pagerank","least_bytes":56,"most_bytes":56,
                    "elastic":false,"reclaimable":false},
                {"name":"ranks","stage":"pagerank","least_bytes":168,"most_bytes":168,
                    "elastic":false,"reclaimable":false},
                {"name":"node sets","stage":"pagerank","least_bytes":16,"most_bytes":16,
                    "elastic":false,"reclaimable":false},
                {"name":"partial values","stage":"pagerank","least_bytes":0,"most_bytes":16,
                    "elastic":false,"reclaimable":false},
                {"name":"read buffers","stage":"pagerank","least_bytes":0,"most_bytes":12424,
                    "elastic":false,"reclaimable":false},
                {"name":"memory outside the ledger","stage":"pagerank","least_bytes":18874369,
                    "most_bytes":18874394,"elastic":false,"reclaimable":false}],
            "steps":[
                {"step":"keep per-node state","where":"memory","memory_bytes":256,"work":null},
                {"step":"compute ranks","where":"memory","memory_bytes":12424,
                    "work":"at most 101 passes"},
                {"step":"write the result","where":"disk","memory_bytes":null,"work":null}],
            "phases":[{"name":"pagerank","kept":false,"regime":"in_memory",
                "bytes_read":{"value":2020,"low":40,"high":2020,"basis":"model"}}],
            "estimate":{
                "peak_memory_bytes":{"value":18887210,"low":18874745,"high":18887210,"basis":"model"},
                "scratch_bytes":{"value":0,"low":0,"high":0,"basis":"exact"},
                "output_bytes":{"value":56,"low":56,"high":56,"basis":"model"}},
            "scratch":{"path":"graphs","from":"default","memory_backed":false,
                "free_bytes":1099511627776},
            "output":{"path":"graphs/test.eg","kind":"result","free_bytes":1099511627776},
            "fits":true,"refusal":null,"measured":null}"#
        )
    );
    for plan in [&fits, &refused] {
        let doc = json(&plan.to_json());
        check_schema("plan:1", &doc);
        if let Some(r) = plan.refusal() {
            check_schema("error:1", &doc["refusal"]);
            assert_eq!(doc["refusal"], json(&r.to_json()));
        }
        assert!(!doc.to_string().contains("seconds"), "{doc}");
    }
    // The closed schema refuses a predicted time.
    let mut timed = doc["estimate"].clone();
    timed["seconds"] = doc["estimate"]["scratch_bytes"].clone();
    assert!(!schema_errors("plan:1#/properties/estimate", &timed).is_empty());
}

/// This machine, as `everygraph_io` probes it, with the storage of `dir`.
fn probed(dir: &std::path::Path) -> Machine {
    use everygraph_core::MemoryProbe;
    let hardware = std::thread::available_parallelism().unwrap();
    Machine {
        cores: everygraph_io::physical_cores(),
        hardware_threads: hardware,
        memory: everygraph_io::SystemMemoryProbe::new().probe().ok(),
        storage: everygraph_io::storage(dir),
        pages: everygraph_io::PAGES.rounding(),
    }
}

/// Exploratory, on the graphs of the dataset registry: what each operation reserves
/// against what its plan names, and the iterations `PageRank` runs. Both are counts that
/// do not depend on the machine's load.
#[test]
#[ignore = "reads export/lj and export/orkut under $EVERYGRAPH_DATA; run under a memory limit"]
fn the_plan_bounds_what_runs_reserve_on_real_graphs() {
    let data = std::path::PathBuf::from(std::env::var("EVERYGRAPH_DATA").unwrap());
    let words = |path: std::path::PathBuf, width: usize| -> Vec<u64> {
        let bytes = std::fs::read(path).unwrap();
        bytes
            .chunks_exact(width)
            .map(|c| c.iter().rev().fold(0, |x, &b| x << 8 | u64::from(b)))
            .collect()
    };
    for name in ["lj", "orkut"] {
        let dir = data.join("export").join(name);
        let offsets = words(dir.join("offsets.u64"), 8);
        let targets = words(dir.join("targets.u32"), 4)
            .into_iter()
            .map(|t| t as u32)
            .collect();
        let s = Stored::new(offsets, targets, false);
        let force = Force {
            threads: Some(threads(16)),
            ..Force::default()
        };
        // A session builds the raw copy when asked, then reads it.
        let bfs = search(0, None, "out");
        let mut session = Session::new();
        let mut first = None;
        let raw = Force {
            tier: Some(Tier::Raw),
            ..force
        };
        for (run, force) in [force, raw, force].into_iter().enumerate() {
            let (plan, out, peak) = planned(&s, &bfs, 8 << 30, force, &mut session);
            let out = out.unwrap();
            assert_eq!(*first.get_or_insert_with(|| out.clone()), out);
            eprintln!(
                "{name} bfs run {run}: {:?}, builds {}, reserved {peak} of {}",
                plan.tier(),
                plan.builds_raw(),
                plan.peak_bytes()
            );
        }
        for op in operations(s.nodes()) {
            let (plan, out, peak) = planned(&s, &op, PLENTY, force, &mut Session::new());
            // Strong components: an undirected graph has no direction to use.
            if op.needs(false).is_err() {
                let r = plan.refusal().map(|r| r.error);
                assert_eq!(r, Some("Unsupported"), "{name} {}", op.name());
                assert!(matches!(out, Err(RunError::Refused(_))) && peak == 0);
                continue;
            }
            assert!(
                out.is_ok() && peak <= plan.peak_bytes(),
                "{name} {}",
                op.name()
            );
            let out = out.unwrap();
            let iterations = out[0];
            // The other choices give the same bits, on a graph of the registry too.
            for (tier, regime, t) in [
                (Tier::Raw, Regime::InMemory, 3),
                (Tier::Compressed, Regime::Mapped, 5),
            ] {
                let other = Force {
                    tier: Some(tier),
                    regime: Some(regime),
                    threads: Some(threads(t)),
                    ..Force::default()
                };
                let got = planned(&s, &op, PLENTY, other, &mut Session::new()).1;
                assert!(
                    got.unwrap() == out || !op.deterministic(),
                    "{name} {} {tier:?} {regime:?}",
                    op.name()
                );
            }
            if name == "orkut" && op.name() == "pagerank" {
                let probed = probed(&dir);
                for budget in [None, Some((50_000_000, Origin::Argument))] {
                    let r = Request {
                        memory: budget,
                        ..Request::default()
                    };
                    let plan = planner::plan(&op, &s.graph(), &probed, &r).unwrap();
                    eprintln!("{plan}\n{}\n", plan.to_json());
                }
            }
            eprintln!(
                "{name} {:10} {:?} planned {:>12} reserved {:>12} ({:.2}) iterations {iterations}",
                op.name(),
                op.parameters(),
                plan.peak_bytes(),
                peak,
                peak as f64 / plan.peak_bytes() as f64,
            );
        }
    }
}

/// Exploratory, on the twitter-2010 graph file (1.47 B entries): a forced raw copy of
/// its out-lists fits the budget, and its parts each hold at most one segment of
/// targets (`Raw::PART_ENTRIES`, ADR 0002). The plan reads the file's statistics.
#[test]
#[ignore = "opens twitter-2010/twitter-2010.eg under $EVERYGRAPH_DATA (6 GB, mapped); run under a memory limit"]
fn twitter_plans_a_raw_copy_in_parts_of_one_segment() {
    let data = std::path::PathBuf::from(std::env::var("EVERYGRAPH_DATA").unwrap());
    let path = data.join("twitter-2010/twitter-2010.eg");
    let memory = Memory::unlimited();
    let file =
        everygraph_ingest::graph::Graph::open(MmapSource::open(&path).unwrap(), &memory).unwrap();
    let index = file.index();
    let offsets: Vec<u64> = (0..=index.nodes())
        .map(|v| index.entry_offset(everygraph_core::NodeId::new(v)).get())
        .collect();
    let parts = Raw::parts(&offsets).unwrap();
    for r in &parts {
        let entries = offsets[r.end as usize] - offsets[r.start as usize];
        assert!(entries <= Raw::PART_ENTRIES, "{r:?}: {entries} entries");
    }
    let graph = view(&file, std::fs::metadata(&path).unwrap().len());
    assert_eq!(graph.entries, *offsets.last().unwrap());
    let bfs = search(0, None, "out");
    let budget = 16 << 30;
    for tier in [None, Some(Tier::Raw)] {
        let force = Force {
            tier,
            ..Force::default()
        };
        let r = Request {
            threads: Some((threads(16), Origin::Argument)),
            ..request(budget, force)
        };
        let plan = planner::plan(&bfs, &graph, &machine(), &r).unwrap();
        eprintln!(
            "twitter bfs, tier {tier:?}: {:?}, builds {}, peak {}",
            plan.tier(),
            plan.builds_raw(),
            plan.peak_bytes()
        );
        assert_eq!(plan.tier(), tier.unwrap_or(Tier::Compressed));
        assert!(plan.fits() && plan.peak_bytes() <= budget);
    }
    eprintln!("twitter raw copy: {} parts", parts.len());
}

/// Lists of `n` nodes from `m` seeded arcs (both ways when not `directed`), each pair
/// with the number of its arcs, a loop at node 1 among them.
fn multigraph(n: u32, m: usize, seed: u64, directed: bool) -> Vec<Vec<(u32, u64)>> {
    let mut x = seed;
    let mut next = || {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as u32 % n
    };
    let mut pairs = BTreeMap::new();
    let mut add = |u: u32, v: u32| {
        *pairs.entry((u, v)).or_insert(0_u64) += 1;
        if !directed && u != v {
            *pairs.entry((v, u)).or_insert(0) += 1;
        }
    };
    for _ in 0..m {
        let (u, v) = (next(), next());
        add(u, v);
        // A pair in three of every four arcs repeats.
        if next() % 4 != 0 {
            add(u, v);
        }
    }
    add(1, 1);
    let mut lists = vec![Vec::new(); n as usize];
    for ((u, v), c) in pairs {
        lists[u as usize].push((v, c));
    }
    lists
}

/// `PageRank` that counts the edges of a pair reads the `.events` of both lists: every
/// choice gives the bits of the in-memory run with the counts as weights, within the
/// plan's peak.
#[test]
fn counted_edges_give_the_bits_of_the_in_memory_run() {
    for directed in [true, false] {
        let s = Stored::with_counts(&multigraph(200, 700, 5, directed), directed);
        assert!(s.events[0].is_some() && s.events[1].is_some() == directed);
        let edges = call("pagerank", vec![("weight", Arg::Choice("edges"))]);
        let pairs = bits(&s.in_memory(&pagerank("full")).unwrap());
        assert_ne!(
            bits(&s.in_memory(&edges).unwrap()),
            pairs,
            "the counts change the ranks"
        );
        assert!(check(&format!("counted, directed {directed}"), &s) > 0);
    }
}

/// The projection's data is at most both data parts and 3 bytes a node: here an even
/// node's out-list starts just above it and its in-list far below, so the first entry of
/// each union becomes a long gap. The plan's step holds the merged data and index.
#[test]
fn the_projection_bound_holds_where_first_entries_become_gaps() {
    let n: u32 = 1 << 19;
    let mut offsets = vec![0];
    let mut targets = Vec::new();
    for v in 0..n {
        let base = if v % 2 == 0 { v } else { v + (1 << 17) };
        targets.extend(
            [1, 3, 5, 7]
                .map(|d| base + d)
                .into_iter()
                .filter(|&t| t < n),
        );
        offsets.push(targets.len() as u64);
    }
    let s = Stored::new(offsets, targets, true);
    let inn = s.inn.as_ref().unwrap();
    let [out, back] = [&s.out, inn].map(|side| {
        everygraph_format::adjacency::Adjacency::new(&side.index, side.data.as_slice().unwrap())
            .unwrap()
    });
    let (merged, _) = merge(&out, &back, &Memory::unlimited()).unwrap();
    let both = s.out.index.data_bytes() + inn.index.data_bytes();
    assert!(
        merged.data.len() as u64 > both,
        "the graph must defeat the old bound"
    );
    assert!(merged.data.len() as u64 <= both + 3 * u64::from(n));
    let plan = planner::plan(
        &kcore(),
        &s.graph(),
        &machine(),
        &request(PLENTY, Force::default()),
    )
    .unwrap();
    let doc = json(&plan.to_json());
    let step = doc["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["step"] == "merge both directions into memory")
        .unwrap();
    let held = (merged.data.len() + merged.index.len()) as u64;
    assert!(step["memory_bytes"].as_u64().unwrap() >= held);
}

// ---- The registry -------------------------------------------------------------------

/// Toy operations, declared as a crate of algorithms declares one: a kernel and an
/// entry. Each node's weighted degree, by an edge property or 1 an entry, plus `add`.
mod toy {
    use everygraph_core::{Memory, NodeArray};
    use everygraph_kernels::edge_map::{Error, Source, all, one_segment, one_segment_mut};
    use everygraph_kernels::operation::{
        Arg, Args, Bytes, Category, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, Kernel,
        Lanes, Needs, Output, Param, Pass, Range, Rep, Returns, Schema, Sheet, Times, Use, Work,
        kind,
    };

    /// Bytes the toy declares per worker.
    pub(super) const PER_WORKER: u64 = 1 << 20;

    static PARAMS: [Param; 2] = [
        Param::property(
            "weight",
            "the edge property each entry weighs; 1 when unset",
        ),
        Param::int("add", 0, "what each node gains").range(Range::Whole(-10, 10)),
    ];

    const WEIGHT: Arg<kind::Property> = Arg::new(&PARAMS, "weight");
    const ADD: Arg<kind::Int> = Arg::new(&PARAMS, "add");

    pub(super) static TOY: Entry = Entry::new(
        "toy",
        Category::Structure,
        "each node's weighted degree, plus a number",
        Returns::Fixed(Schema::nodes(&[ColumnSpec::new(
            "toy",
            ColumnType::F64,
            "a toy",
        )])),
        work,
        &Toy,
    )
    .params(&PARAMS)
    .needs(|args, _| {
        Ok(match args.get(WEIGHT) {
            Some(_) => Needs::OUT.with(Rep::Property, Use::Needs),
            None => Needs::OUT,
        })
    });

    /// The toy, stable, with state of no bound: refused.
    pub(super) static UNBOUNDED: Entry = Entry::new(
        "unbounded",
        Category::Structure,
        "the toy, with state of no bound",
        Returns::Fixed(Schema::nodes(&[ColumnSpec::new(
            "toy",
            ColumnType::F64,
            "a toy",
        )])),
        |_, _| Work {
            holders: vec![Holder::unknown("anything", &["toy"])],
            ..work_of(1)
        },
        &Toy,
    )
    .sheet(Sheet::STABLE);

    /// The toy with an elastic holder: 4 bytes a node at least, 40 in memory at most,
    /// 400 on scratch at most.
    pub(super) static SPILLING: Entry = Entry::new(
        "spilling",
        Category::Structure,
        "the toy, with an elastic holder",
        Returns::Fixed(Schema::nodes(&[ColumnSpec::new(
            "toy",
            ColumnType::F64,
            "a toy",
        )])),
        |_, _| Work {
            holders: vec![Holder::elastic(
                "runs",
                Bytes::nodes(4),
                Bytes::nodes(40),
                Bytes::nodes(400),
                &["toy"],
            )],
            ..work_of(1)
        },
        &Toy,
    );

    fn work(_: &Args, c: &Counts) -> Work {
        work_of(c.workers)
    }

    fn work_of(_workers: u64) -> Work {
        Work {
            step: "count",
            holders: vec![
                Holder::exact("column", Bytes::nodes(8), &["toy"]),
                Holder::upper("sums", Bytes::ZERO.and_workers(PER_WORKER)),
            ],
            readers: 1,
            passes: vec![Pass::scan("degrees", Times::exactly(1))],
        }
    }

    struct Toy;

    impl Kernel for Toy {
        fn run<S: Source>(
            &self,
            args: &Args,
            lanes: &Lanes<'_, '_, '_, S>,
            memory: &Memory,
        ) -> Result<Output, Error> {
            let n = lanes.out.nodes() as usize;
            let mut out = NodeArray::try_from_fn(memory, "toy", n, |_| 0.0_f64)?;
            let add = args.get(ADD) as f64;
            let weights = lanes.weights[0].map(one_segment).transpose()?;
            lanes.out.scan(
                one_segment_mut(&mut out)?,
                all,
                |(): &mut (), o, i, row, _| {
                    let w =
                        weights.map_or(row.list.len() as f64, |w| w[row.entries()].iter().sum());
                    o[i] = w + add;
                },
            )?;
            Ok(Output::column("toy", Column::F64(out)))
        }
    }
}

/// Adding an operation is its kernel, its entry and one line of a list: the listing
/// shows it, the registry checks its values, the planner plans it with its per-worker
/// state and the engine runs it, with no code of its own. One that reads an edge
/// property gets it as its lanes' weights.
#[test]
fn a_toy_operation_is_listed_planned_and_run_from_its_entry() {
    let mut all = everygraph_engine::operations();
    all.push(&toy::TOY);
    let listed = everygraph_engine::list(all);
    let toy = listed.iter().find(|l| l.entry.name == "toy").unwrap();
    assert_eq!(toy.entry.params[0].name, "weight");
    assert_eq!(toy.undirected[0].name, "toy");
    let err = toy::TOY.call([("add", Arg::Int(11))]).unwrap_err();
    assert_eq!(err.to_string(), "add must be between -10 and 10, not 11");

    let s = small();
    let call = toy::TOY.call([("add", Arg::Int(-2))]).unwrap();
    let at = |t| Force {
        threads: Some(threads(t)),
        ..Force::default()
    };
    let (plan, got, peak) = planned(&s, &call, PLENTY, at(1), &mut Session::new());
    let degrees: Vec<f64> = s
        .out
        .offsets
        .windows(2)
        .map(|w| (w[1] - w[0]) as f64)
        .collect();
    let expected: Vec<u64> = degrees.iter().map(|d| (d - 2.0).to_bits()).collect();
    assert_eq!(got.unwrap()[2..], expected[..]);
    assert!(
        plan.to_string()
            .contains("Plan for toy() on test.eg — add -2"),
        "{plan}"
    );
    assert!(peak + s.graph().held <= plan.peak_bytes());
    let three = planner::plan(&call, &s.graph(), &machine(), &request(PLENTY, at(3))).unwrap();
    assert!(three.peak_bytes() >= plan.peak_bytes() + 2 * toy::PER_WORKER);

    // An edge property: the lanes carry its values; a graph file has none to give.
    let weighed = toy::TOY
        .call([("weight", Arg::Text("w".to_owned())), ("add", Arg::Int(1))])
        .unwrap();
    let plan = planner::plan(&weighed, &s.graph(), &machine(), &request(PLENTY, at(1))).unwrap();
    assert_eq!(plan.refusal().map(|r| r.error), Some("Unsupported"));
    let memory = Memory::unlimited();
    let csr = s.out.csr();
    let entries = s.out.targets.len();
    let w = everygraph_core::NodeArray::try_from_fn(&memory, "w", entries, |e| {
        if e == 0 { 4.0 } else { 0.5 }
    })
    .unwrap();
    let run_with = |weights| {
        par::with_threads(threads(1), || {
            Lanes::with(&csr, &memory, Settings::default(), |p| {
                let lanes = run::Lanes::out(&p, false).weighted([weights, None]);
                run::run(&weighed, &lanes, &memory).map(|o| bits(&o))
            })
        })
        .unwrap()
    };
    assert!(matches!(run_with(None), Err(RunError::Unsupported(_))));
    let sums: Vec<u64> = s
        .out
        .offsets
        .windows(2)
        .map(|r| {
            let range = r[0] as usize..r[1] as usize;
            let total: f64 = range.map(|e| if e == 0 { 4.0 } else { 0.5 }).sum();
            (total + 1.0).to_bits()
        })
        .collect();
    assert_eq!(run_with(Some(&w)).unwrap()[2..], sums[..]);
}

/// A stable entry whose state has no bound is refused; an experimental one plans
/// without a bound. Each holder is listed in its stage with its least and its most; an
/// elastic holder plans with its least, reaches its most when the budget has room, and
/// writes the rest to scratch.
#[test]
fn holders_plan_as_their_range_says() {
    let s = small();
    let g = s.graph();
    let n = u64::from(g.nodes);
    let plan = |entry: &'static everygraph_kernels::operation::Entry, budget| {
        let call = entry.call([]).unwrap();
        planner::plan(&call, &g, &machine(), &request(budget, Force::default())).unwrap()
    };
    let refused = plan(&toy::UNBOUNDED, PLENTY);
    let r = refused.refusal().unwrap();
    assert_eq!(r.error, "Unsupported");
    assert!(r.why.contains("stable operation"), "{}", r.why);
    let toy = plan(&toy::TOY, PLENTY);
    let spilling = plan(&toy::SPILLING, PLENTY);
    assert!(spilling.fits() && spilling.bounded());
    // 4 bytes a node in place of the toy's 8 and its workers' sums.
    let ledger = |p: &Plan| p.peak_bytes() - p.reserve();
    let toy_state = ledger(&toy) - toy::PER_WORKER * toy.threads().get() as u64;
    assert_eq!(ledger(&spilling) + 4 * n, toy_state);
    assert_eq!(spilling.scratch_bytes(), 400 * n);
    let holder = |p: &Plan, name| {
        let stage = p.stages().last().unwrap();
        *stage.holders.iter().find(|h| h.name == name).unwrap()
    };
    let runs = holder(&spilling, "runs");
    assert_eq!((runs.least, runs.most), (4 * n, Some(40 * n)));
    assert!(runs.elastic && runs.reclaimable);
    let column = holder(&toy, "column");
    assert_eq!((column.least, column.most), (8 * n, Some(8 * n)));
    let sums = holder(&toy, "sums");
    let workers = toy::PER_WORKER * toy.threads().get() as u64;
    assert_eq!((sums.least, sums.most), (0, Some(workers)));
    assert!(!column.elastic && !sums.elastic && !sums.reclaimable);
    assert_eq!(
        toy.stages()
            .last()
            .unwrap()
            .holders
            .last()
            .map(|h| (h.name, h.most)),
        Some(("memory outside the ledger", Some(toy.reserve())))
    );
    // At the high end the elastic holder takes its most, with the reserve for it.
    let doc = json(&spilling.to_json());
    assert_eq!(doc["estimate"]["scratch_bytes"]["high"], 400 * n);
    let peak = &doc["estimate"]["peak_memory_bytes"];
    assert_eq!(peak["value"], spilling.peak_bytes());
    let high = spilling.high_bytes().unwrap();
    assert!(high >= spilling.peak_bytes() + 36 * n, "{high}");
    assert_eq!(peak["high"], high);
    let runs = doc["holders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["name"] == "runs")
        .unwrap();
    assert_eq!(
        runs,
        &json(&format!(
            r#"{{"name":"runs","stage":"spilling","least_bytes":{},"most_bytes":{},
                "elastic":true,"reclaimable":true}}"#,
            4 * n,
            40 * n
        ))
    );
    // In a budget of its least, it fits, and takes no more than the budget.
    let tight = plan(&toy::SPILLING, spilling.peak_bytes());
    let doc = json(&tight.to_json());
    assert!(tight.fits());
    assert_eq!(
        doc["estimate"]["peak_memory_bytes"]["high"],
        tight.peak_bytes()
    );
    // Without a bound, a holder has no most, and the run may take the whole budget.
    let d = directed(40, 160, 3).graph();
    let p = planner::plan(
        &strong(),
        &d,
        &machine(),
        &request(1 << 30, Force::default()),
    )
    .unwrap();
    assert!(!p.bounded() && p.fits());
    assert_eq!(p.high_bytes(), None);
    let doc = json(&p.to_json());
    let pairs: Vec<&Value> = doc["holders"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["name"] == "pairs found")
        .collect();
    assert_eq!(pairs.len(), 1, "{doc}");
    assert_eq!(pairs[0]["most_bytes"], Value::Null);
    assert_eq!(doc["estimate"]["peak_memory_bytes"]["high"], 1_u64 << 30);
}

/// A run is a sequence of stages, and its peak is the largest: the opening of the graph
/// file, the builds of the representations a file lacks, and the kernel's phase. The open
/// file's indexes are held in every stage after the opening. A kept result runs no
/// kernel, so its plan has a bound, and its refusal names its smallest budget.
#[test]
fn the_peak_is_the_largest_stage() {
    let s = small();
    let n = u64::from(s.graph().nodes);
    let at = |g: &Graph, op: &Call, budget| {
        planner::plan(op, g, &machine(), &request(budget, Force::default())).unwrap()
    };
    let names = |p: &Plan| p.stages().iter().map(|s| s.name).collect::<Vec<_>>();
    let spilling = toy::SPILLING.call([]).unwrap();
    let plain = at(&s.graph(), &spilling, PLENTY);
    assert_eq!(names(&plain), ["spilling"]);
    let least = plain.peak_bytes() - plain.reserve();
    // The kernel's phase holds 4 bytes a node of runs at least, 40 at most.
    for (opened, opening_wins) in [(least + 10 * n, false), (least + 100 * n, true)] {
        let g = Graph {
            opened,
            ..s.graph()
        };
        let p = at(&g, &spilling, PLENTY);
        assert_eq!(names(&p), ["opening", "spilling"]);
        let [opening, phase] = p.stages() else {
            unreachable!()
        };
        assert_eq!(opening.holders[0].name, "opening the graph file");
        assert_eq!(
            (p.peak_bytes(), opening.bytes - p.reserve()),
            (opening.bytes, opened)
        );
        assert_eq!(phase.holders[0].name, "graph indexes");
        assert_eq!(phase.bytes, plain.peak_bytes());
        // The high end is the larger stage at its most: the elastic runs at 40 bytes a
        // node pass the opening only in the first case.
        let high = opening.most().max(phase.most());
        assert_eq!(p.high_bytes(), high);
        assert_eq!(high == opening.most(), opening_wins);
    }
    let d = directed(40, 160, 3);
    let g = Graph {
        opened: 1 << 24,
        ..d.graph()
    };
    let p = at(&g, &strong(), 1 << 30);
    assert_eq!(p.stages()[0].name, "opening");
    assert!(!p.bounded() && p.fits());
    let kept = Graph {
        kept: true,
        ..d.graph()
    };
    let refused = at(&kept, &strong(), 1);
    assert!(refused.bounded());
    let smallest = refused
        .refusal()
        .unwrap()
        .shortfall
        .as_ref()
        .unwrap()
        .smallest_budget_bytes;
    assert_eq!(smallest, Some(refused.peak_bytes()));
    assert!(at(&kept, &strong(), refused.peak_bytes()).fits());
    // A file without its in-lists builds them, and the projection from them, each in a
    // stage of its own.
    let mut lacking = directed(300, 900, 6);
    lacking.inn = None;
    let g = lacking.graph();
    let p = at(&g, &pagerank("full"), PLENTY);
    assert_eq!(names(&p), ["transposing", "pagerank"]);
    let p = at(&g, &kcore(), PLENTY);
    assert_eq!(names(&p), ["transposing", "merging", "kcore"]);
    let merging = &p.stages()[1];
    let held: Vec<&str> = merging.holders.iter().map(|h| h.name).collect();
    assert_eq!(
        held,
        [
            "graph indexes",
            "edges turned around",
            "edges of both directions merged",
            "memory outside the ledger"
        ]
    );
    // The in-lists built first stay through the kernel's phase.
    let holders = |p: &Plan| -> Vec<(&str, Vec<&str>)> {
        p.stages()
            .iter()
            .map(|s| (s.name, s.holders.iter().map(|h| h.name).collect()))
            .collect()
    };
    let p = at(&g, &pagerank("full"), PLENTY);
    assert_eq!(
        holders(&p),
        [
            (
                "transposing",
                vec![
                    "graph indexes",
                    "edges turned around",
                    "memory outside the ledger"
                ]
            ),
            (
                "pagerank",
                vec![
                    "graph indexes",
                    "strengths",
                    "ranks",
                    "partial values",
                    "read buffers",
                    "edges turned around",
                    "memory outside the ledger"
                ]
            ),
        ]
    );
    // A run on the raw copy builds only the copy: a forced raw tier, which cannot read
    // the in-lists, plans no other build.
    let raw = Force {
        tier: Some(Tier::Raw),
        ..Force::default()
    };
    for op in [pagerank("full"), kcore()] {
        let r = planner::plan(&op, &g, &machine(), &request(PLENTY, raw)).unwrap();
        assert_eq!(r.refusal().map(|r| r.error), Some("Unsupported"));
        assert_eq!(names(&r), ["decoding", op.name()]);
    }
    // What the session keeps is checked against the largest stage: the build of the
    // in-lists holds more than pagerank's phase, so a copy that fits beside the phase
    // only is dropped, and the plan fits at its smallest budget.
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let p = planner::plan(&pagerank("full"), &g, &machine(), &request(PLENTY, one)).unwrap();
    let ledger = |s: &Stage| -> u64 {
        let (_, ledger) = s.holders.split_last().unwrap();
        ledger.iter().map(planner::Holder::planned).sum()
    };
    let [transposing, phase] = p.stages() else {
        unreachable!()
    };
    let (t, k) = (ledger(transposing), ledger(phase));
    assert!(t > k, "{t} {k}");
    let mut kept = request(p.peak_bytes(), one);
    kept.held = vec![planner::Held {
        rep: Rep::Raw,
        bytes: (t - k) / 2,
        usable: true,
    }];
    let p = planner::plan(&pagerank("full"), &g, &machine(), &kept).unwrap();
    assert!(p.fits() && p.drops(Rep::Raw), "{p}");
}

/// What every entry declares: a unique name and flag, the name a phase name, parameters
/// that bind at their defaults, at most one edge property, a bound kind for every
/// holder, none without a bound in a stable entry, and a listing. The engine builds
/// every representation it keeps, and no other.
#[test]
fn every_entry_declares_what_the_engine_reads() {
    use everygraph_engine::represent::builder;
    use everygraph_kernels::operation::{Counts, Stability, Type};
    // A new representation fails to compile here until it is placed.
    let place = |rep: Rep| match rep {
        Rep::Raw => (0, true),
        Rep::InLists => (1, true),
        Rep::Projection => (2, true),
        Rep::Degrees => (3, false),
        Rep::Events => (4, false),
        Rep::Property => (5, false),
    };
    assert_eq!(Rep::ALL.len(), 6);
    for (i, rep) in Rep::ALL.into_iter().enumerate() {
        let (at, kept) = place(rep);
        assert_eq!(at, i);
        assert_eq!(builder(rep).map(|b| b.rep), kept.then_some(rep));
    }
    let entries = everygraph_engine::operations();
    let mut names: Vec<_> = entries.iter().map(|e| (e.name, e.flag)).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), entries.len());
    assert!(names.contains(&("pagerank", None)) && names.contains(&("components", Some("strong"))));
    // A flagged entry has a sibling without a flag, whose parameters do not take the
    // flag's name; the listing shows the flag beside the sibling.
    let listed = everygraph_engine::listing();
    for e in entries.iter().filter(|e| e.flag.is_some()) {
        let flag = e.flag.unwrap();
        let sibling = entries
            .iter()
            .find(|s| s.name == e.name && s.flag.is_none());
        let sibling = sibling.unwrap_or_else(|| panic!("{} has no entry without a flag", e.name));
        assert!(
            sibling.params.iter().all(|p| p.name != flag),
            "{} {flag}",
            e.name
        );
        assert!(e.params.iter().all(|p| p.name != flag), "{} {flag}", e.name);
        let item = listed.iter().find(|l| l.entry.name == e.name).unwrap();
        assert!(
            item.flags
                .iter()
                .any(|(f, listed)| *f == flag && std::ptr::eq(listed.entry, *e))
        );
        // A result's key selects its entry again.
        let found = everygraph_engine::operation(e.name, [(flag, "true")]).unwrap();
        assert!(std::ptr::eq(found, *e));
        let found = everygraph_engine::operation(e.name, [(flag, "false")]).unwrap();
        assert!(std::ptr::eq(found, *sibling));
    }
    assert_eq!(
        listed.len(),
        entries.iter().filter(|e| e.flag.is_none()).count()
    );
    for e in &entries {
        assert!(
            (1..=11).contains(&e.name.len()) && e.name.bytes().all(|b| b.is_ascii_lowercase()),
            "{}",
            e.name
        );
        assert!(e.version >= 1 && !e.doc.is_empty());
        let properties = e.params.iter().filter(|p| p.ty == Type::Property).count();
        assert!(properties <= 1, "{}", e.name);
        let variants = e.variants(0);
        assert!(!variants.is_empty(), "{}", e.name);
        for call in variants {
            for (directed, in_lists) in [(false, false), (true, false), (true, true)] {
                let counts = Counts {
                    nodes: 10,
                    entries: 30,
                    max_degree: 5,
                    directed,
                    in_lists,
                    repeats: false,
                    workers: 2,
                };
                let work = call.work(&counts);
                assert!(
                    !work.holders.is_empty() && !work.step.is_empty(),
                    "{}",
                    e.name
                );
                for h in &work.holders {
                    // An exact holder names the reservations it is checked against.
                    assert!(
                        h.most != Some(h.least) || !h.purposes.is_empty(),
                        "{} {}",
                        e.name,
                        h.name
                    );
                    assert!(
                        h.most.is_some() || e.sheet.stability == Stability::Experimental,
                        "{} is stable, and {} has no bound",
                        e.name,
                        h.name
                    );
                }
            }
        }
    }
}

/// Every exact holder of every entry whose state is counted equals the peak of the
/// reservations it names, on the oracle's corpus and on directed graphs; the plan's peak
/// bounds the run's (`check` does that for every choice).
#[test]
fn exact_holders_equal_what_runs_reserve() {
    use everygraph_kernels::operation::Counts;
    let mut graphs: Vec<(String, Stored)> = vec![
        ("directed".into(), directed(300, 900, 7)),
        (
            "counted".into(),
            Stored::with_counts(&multigraph(200, 700, 5, true), true),
        ),
        ("small".into(), small()),
    ];
    let step = if cfg!(debug_assertions) { 7 } else { 1 };
    for entry in entries(Corpus::Ci).into_iter().step_by(step) {
        let p = Projection::new(&entry.graph);
        graphs.push((entry.graph.name.clone(), Stored::of(&p)));
    }
    let in_memory = Force {
        tier: Some(Tier::Compressed),
        regime: Some(Regime::InMemory),
        threads: Some(threads(1)),
        ..Force::default()
    };
    let mut checked = 0;
    for (name, s) in &graphs {
        for op in operations(s.nodes()) {
            if op.needs(s.directed).is_err() {
                continue;
            }
            let g = s.graph();
            let budget = Arc::new(Budget::new(PLENTY));
            let memory = Memory::from(Arc::clone(&budget));
            let (plan, got) = planned_in(s, &op, PLENTY, in_memory, &mut Session::new(), &memory);
            got.unwrap_or_else(|e| panic!("{name} {}: {e}", op.name()));
            if plan.projection().is_some() {
                continue;
            }
            let counts = Counts {
                nodes: g.nodes,
                entries: g.entries,
                max_degree: g.max_degree,
                directed: g.directed,
                in_lists: plan.in_lists().is_some(),
                repeats: g.repeats && plan.needs().reads(Rep::Events),
                workers: 1,
            };
            let report = budget.report();
            for h in op
                .work(&counts)
                .holders
                .iter()
                .filter(|h| h.most == Some(h.least))
            {
                let reserved: u64 = report
                    .purposes
                    .iter()
                    .filter(|u| h.purposes.contains(&u.purpose))
                    .map(|u| u.peak)
                    .sum();
                assert_eq!(
                    reserved,
                    h.least(&counts),
                    "{name} {} {:?}: {}",
                    op.name(),
                    op.parameters(),
                    h.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 10, "{checked}");
}

/// The estimate is monotone in the budget (r7 E4a): as the budget rises, a plan that
/// fits keeps fitting, its thread count never falls, and every refusal below the
/// smallest budget names the same one.
#[test]
fn the_estimate_is_monotone_in_the_budget() {
    for (name, s) in [
        ("small", small()),
        ("path", path(20_001)),
        ("star", star(20_001)),
        ("directed", directed(300, 900, 8)),
    ] {
        for op in operations(s.nodes()) {
            if op.needs(s.directed).is_err() {
                continue;
            }
            let plan = |b| {
                planner::plan(&op, &s.graph(), &machine(), &request(b, Force::default())).unwrap()
            };
            let smallest = {
                let one = Force {
                    threads: Some(threads(1)),
                    ..Force::default()
                };
                planner::plan(&op, &s.graph(), &machine(), &request(PLENTY, one))
                    .unwrap()
                    .peak_bytes()
            };
            let mut last: Option<Plan> = None;
            for k in 1..=64 {
                let budget = smallest / 2 + smallest * k / 16;
                let p = plan(budget);
                if let Some(before) = &last {
                    let what = format!("{name} {} {:?} at {budget}", op.name(), op.parameters());
                    assert!(!before.fits() || p.fits(), "{what}: fits, then not");
                    assert!(
                        p.threads() >= before.threads() || !before.fits(),
                        "{what}: threads fall"
                    );
                }
                if let Some(r) = p.refusal().and_then(|r| r.shortfall.as_ref()) {
                    let named = p.bounded().then_some(smallest);
                    assert_eq!(r.smallest_budget_bytes, named, "{name} {}", op.name());
                }
                assert!(!p.fits() || p.peak_bytes() <= budget);
                last = Some(p);
            }
            assert!(last.unwrap().fits(), "{name} {}", op.name());
        }
    }
}

/// Planted communities: `blocks` blocks of `size` nodes, about `inside` seeded edges a
/// node within its block and one to anywhere, both ways in sorted lists.
fn planted(blocks: u32, size: u32, inside: u32, seed: u64) -> Stored {
    let n = blocks * size;
    let mut x = seed;
    let mut next = |below: u32| {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as u32 % below
    };
    let mut lists = vec![Vec::new(); n as usize];
    for u in 0..n {
        let block = u / size * size;
        for _ in 0..inside / 2 {
            let v = block + next(size);
            lists[u as usize].push(v);
            lists[v as usize].push(u);
        }
        let v = next(n);
        lists[u as usize].push(v);
        lists[v as usize].push(u);
    }
    let mut offsets = vec![0];
    let mut targets = Vec::new();
    for mut l in lists {
        l.sort_unstable();
        l.dedup();
        targets.extend(l);
        offsets.push(targets.len() as u64);
    }
    Stored::new(offsets, targets, false)
}

/// Leiden's plan counts the quotient graph of every level beyond 0: on planted
/// communities and on a dense random graph, whose quotient graphs hold most of its
/// state, three levels or more each build one; a run in a budget of its plan's peak,
/// at one thread and at four, builds them and is not refused.
#[test]
fn leiden_plans_the_quotient_graph_of_every_level() {
    for s in [planted(64, 40, 12, 3), planted(1, 3000, 60, 5)] {
        leiden_within_its_plan(&s);
    }
}

fn leiden_within_its_plan(s: &Stored) {
    let side = Side::new(s.out.offsets.clone(), s.out.targets.clone());
    let csr = side.csr();
    let options = everygraph_community::Options::default();
    let direct =
        everygraph_community::leiden(&csr, &Memory::unlimited(), Settings::default(), &options)
            .unwrap();
    assert!(direct.levels.len() >= 3, "{} levels", direct.levels.len());
    let communities = call("communities", Vec::new());
    for t in [1, 4] {
        let force = Force {
            threads: Some(threads(t)),
            ..Force::default()
        };
        let peak = planner::plan(
            &communities,
            &s.graph(),
            &machine(),
            &request(PLENTY, force),
        )
        .unwrap()
        .peak_bytes();
        let (plan, got, accountant) =
            planned_budget(s, &communities, peak, force, &mut Session::new());
        assert!(plan.fits(), "{plan}");
        got.unwrap_or_else(|e| panic!("{t} threads, budget {peak}: {e}"));
        let quotient = accountant
            .budget
            .report()
            .purposes
            .iter()
            .filter(|u| u.purpose == "quotient weights")
            .map(|u| u.peak)
            .sum::<u64>();
        assert!(quotient > 0, "{t} threads: no quotient graph built");
    }
}

/// A view never needs more than its parent: no entry's counted work rises when the
/// nodes, the entries or the longest list fall, or when no pair repeats.
#[test]
fn a_view_never_needs_more_than_its_parent() {
    use everygraph_kernels::operation::Counts;
    let parent = Counts {
        nodes: 1 << 20,
        entries: 1 << 24,
        max_degree: 1 << 12,
        directed: false,
        in_lists: false,
        repeats: true,
        workers: 8,
    };
    let views = [
        Counts {
            nodes: 1 << 19,
            ..parent
        },
        Counts {
            entries: 1 << 20,
            ..parent
        },
        Counts {
            max_degree: 7,
            ..parent
        },
        Counts {
            repeats: false,
            ..parent
        },
        Counts {
            nodes: 3,
            entries: 5,
            max_degree: 2,
            ..parent
        },
    ];
    for e in everygraph_engine::operations() {
        for call in e.variants(0) {
            let most = |c: &Counts| -> u64 {
                let work = call.work(c);
                work.holders
                    .iter()
                    .map(|h| h.most(c).unwrap_or_else(|| h.least(c)))
                    .sum()
            };
            for v in &views {
                assert!(
                    most(v) <= most(&parent),
                    "{} {:?}: {v:?}",
                    e.name,
                    call.parameters()
                );
            }
        }
    }
}

/// Leiden runs through its entry as `PageRank` does: the engine's run gives the
/// membership of the community crate's own call, on an undirected graph and on the
/// projection of a directed one, within its plan also with three iterations.
#[test]
fn leiden_runs_through_its_entry() {
    let communities = call("communities", Vec::new());
    for s in [small(), directed(300, 900, 9)] {
        let (plan, got, _) = planned(
            &s,
            &communities,
            PLENTY,
            Force::default(),
            &mut Session::new(),
        );
        let got = got.unwrap();
        let side = match &s.inn {
            Some(inn) => s.projection(inn),
            None => Side::new(s.out.offsets.clone(), s.out.targets.clone()),
        };
        let csr = side.csr();
        let direct = everygraph_community::leiden(
            &csr,
            &Memory::unlimited(),
            Settings::default(),
            &everygraph_community::Options::default(),
        )
        .unwrap();
        let membership: Vec<u64> = direct.membership.iter().map(|&c| u64::from(c)).collect();
        assert_eq!(got[2..], membership[..], "{plan}");
        assert!(plan.bounded(), "{plan}");
        // A later iteration starts from the communities of the one before, which it
        // holds beside its own.
        let three = call("communities", vec![("iterations", Arg::Count(3))]);
        let (plan, got, peak) = planned(&s, &three, PLENTY, Force::default(), &mut Session::new());
        assert!(
            got.is_ok() && peak + s.graph().held <= plan.peak_bytes(),
            "{plan}"
        );
    }
}

/// Every refusal an entry gives for a graph declares a way forward, and the call it names
/// runs on that graph (`docs/ux-contract.md` T-5).
#[test]
fn every_refusal_of_an_entry_has_a_way_forward_that_runs() {
    let mut refused = 0;
    for e in everygraph_engine::operations() {
        for call in e.variants(0) {
            for directed in [false, true] {
                let Err(u) = call.needs(directed) else {
                    continue;
                };
                refused += 1;
                assert!(!u.instead.is_empty() && !u.gives.is_empty(), "{}", e.name);
                let mut given: Vec<(&str, Arg)> = call
                    .args()
                    .iter()
                    .map(|(p, v)| (p.name, v.clone()))
                    .collect();
                given.extend(e.flag.map(|f| (f, Arg::Bool(true))));
                for (name, value) in u.instead {
                    given.retain(|(n, _)| n != name);
                    given.push((name, Arg::from(*value)));
                }
                let other = everygraph_engine::call(e.name, given).unwrap();
                assert!(other.needs(directed).is_ok(), "{} {:?}", e.name, u.instead);
            }
        }
    }
    assert!(
        refused > 0,
        "components(strong=True) refuses an undirected graph"
    );
}

/// The line of a finished phase, as the command line and Python print it, fits 80
/// columns for every operation and any value of its facts (`docs/ux-contract.md` W-1),
/// and says at least one fact of a run of up to 2^32 of anything.
#[test]
fn the_phase_line_of_every_operation_fits_80_columns() {
    use everygraph_kernels::result::FactType;
    for listed in everygraph_engine::listing() {
        for big in [0, 1, 999, u64::from(u32::MAX), u64::MAX] {
            let facts: Vec<Fact> = listed
                .facts
                .iter()
                .map(|f| match f.ty {
                    FactType::Count => Fact::Count(big),
                    #[expect(clippy::cast_precision_loss, reason = "a large value")]
                    FactType::Real => Fact::Real(big as f64 / 3.0),
                    FactType::Bool => Fact::Bool(true),
                })
                .collect();
            let detail =
                everygraph_engine::run::phase_detail(listed.facts.iter().zip(facts), " · ");
            let line = format!(
                "  {:<13}{}  {detail:<32}  {:>11}",
                listed.entry.name,
                "█".repeat(16),
                "59 min 59 s"
            );
            assert!(line.chars().count() <= 80, "{line}");
            let phrased = listed.facts.iter().any(|f| f.phrase.is_some());
            assert!(
                !phrased || big > u64::from(u32::MAX) || !detail.is_empty(),
                "{}",
                listed.entry.name
            );
        }
    }
}

/// Audit D-01: the default `PageRank` of Python, which counts the edges of each pair, on
/// a multigraph of more than 2^27 entries runs within the budget its plan names. Its
/// pair weights were one segment of at most 2^27 values, so the run failed after a plan
/// that fit. The graph is the audit's: a ring lattice of 8.4 M nodes, each joined to
/// the next eight, with the pair 0–1 twice; 134.4 M entries.
#[test]
#[ignore = "a graph of 134 M entries, about 6 GB: run with --release --ignored"]
fn edge_counted_pagerank_runs_above_2_27_entries() {
    const N: u32 = 8_400_000;
    let mut offsets = Vec::with_capacity(N as usize + 1);
    let mut targets = Vec::with_capacity(16 * N as usize);
    let mut counts = Vec::with_capacity(16 * N as usize);
    offsets.push(0);
    for v in 0..N {
        let mut list: Vec<u32> = (1..=8)
            .flat_map(|k| [(v + k) % N, (v + N - k) % N])
            .collect();
        list.sort_unstable();
        for t in list {
            targets.push(t);
            counts.push(if v.min(t) == 0 && v.max(t) == 1 { 2 } else { 1 });
        }
        offsets.push(targets.len() as u64);
    }
    assert!(targets.len() > 1 << 27);
    let (encoded, bytes) = counted(&offsets, &targets, &counts);
    let out = Side::of(offsets, targets, |_, _| {
        Ok::<_, std::convert::Infallible>(encoded)
    });
    let events = Events::of(bytes, &out.index, &counts);
    drop(counts);
    let s = Stored {
        file: graph_file(&out, None),
        inn: None,
        in_size: None,
        events: [Some(events), None],
        out,
        directed: false,
    };
    let op = call("pagerank", vec![("weight", Arg::Choice("edges"))]);
    let named = planner::plan(
        &op,
        &s.graph(),
        &machine(),
        &request(PLENTY, Force::default()),
    )
    .unwrap()
    .peak_bytes();
    let (plan, got, peak) = planned(&s, &op, named, Force::default(), &mut Session::new());
    assert!(plan.fits(), "{plan}");
    let ranks = got.unwrap();
    assert!(peak <= named, "peak {peak} above the plan's {named}");
    let sum: f64 = ranks[2..].iter().map(|&b| f64::from_bits(b)).sum();
    assert!((sum - 1.0).abs() < 1e-9, "{sum}");
}

/// The plan counts the pages the ledger rounds each array to (`Pages::rounding`): with
/// pages of a forced size, every operation runs at the budget its own plan names, and
/// the ledger's peak stays within it. Without the rounding in the plan, a plan that fits
/// is refused during its run.
#[test]
fn a_plan_counts_the_pages_its_arrays_are_rounded_to() {
    fn forced() -> Rounding {
        Rounding {
            from: 1 << 10,
            page: 1 << 16,
        }
    }
    let pages = Pages::HEAP.with_rounding(forced);
    let m = Machine {
        pages: forced(),
        ..machine()
    };
    let mut lacking = directed(300, 900, 7);
    lacking.inn = None;
    let mut graphs: Vec<(String, Stored)> = vec![
        ("directed".into(), directed(300, 900, 7)),
        ("directed, no in-lists".into(), lacking),
        (
            "counted".into(),
            Stored::with_counts(&multigraph(200, 700, 5, true), true),
        ),
        ("star".into(), star(20_001)),
        ("path".into(), path(20_001)),
    ];
    let step = if cfg!(debug_assertions) { 23 } else { 3 };
    for entry in entries(Corpus::Ci).into_iter().step_by(step) {
        let p = Projection::new(&entry.graph);
        graphs.push((entry.graph.name.clone(), Stored::of(&p)));
    }
    let mut checked = 0;
    for (name, s) in &graphs {
        let g = s.graph();
        for op in operations(s.nodes()) {
            let ask =
                |budget| planner::plan(&op, &g, &m, &request(budget, Force::default())).unwrap();
            let plenty = ask(PLENTY);
            if plenty.refusal().is_some() || plenty.unbounded().is_some() {
                continue;
            }
            let named = plenty.peak_bytes();
            let plan = ask(named);
            assert!(plan.fits(), "{name} {}: {plan}", op.name());
            // As Python does: the ledger gets the budget less the reserve and the open
            // graph.
            let ledger = plan.ledger() - g.held;
            let accountant = Arc::new(Apart::new(Budget::new(ledger).with_pages(pages), &[]));
            let memory = Memory::from(Arc::clone(&accountant));
            let lists = s.lists(plan.regime() == Regime::Mapped);
            let begin = |p: &planner::Phase| accountant.begin(p.name);
            let got = execute(&plan, &lists, &memory, &mut Session::new(), &begin, None);
            got.unwrap_or_else(|e| panic!("{name} {}: {e}\n{plan}", op.name()));
            let counted = plan.peak_bytes() - plan.reserve() - g.held;
            let what = format!("{name} {}", op.name());
            assert!(accountant.budget.peak() <= counted, "{what}");
            check_stages(&plan, &accountant, g.held, &what);
            checked += 1;
        }
    }
    assert!(checked > 20, "{checked}");
}

/// The plan's read mode and its reason, as text and in the plan document.
fn read_mode_of(plan: &Plan) -> (ReadMode, String) {
    let doc: Value = serde_json::from_str(&plan.to_json()).unwrap();
    let regime = &doc["regime"];
    assert_eq!(regime["read_mode"], plan.read_mode().name());
    let reason = regime["read_mode_reason"].as_str().unwrap().to_owned();
    let line = format!("  reads    {} · {reason}\n", plan.read_mode());
    assert!(plan.to_string().contains(&line), "{plan}");
    (plan.read_mode(), reason)
}

/// A streamed plan reads direct only when M, the memory the page cache could use beside
/// the run (what the page cache holds of the data part counted once), is less than its
/// bytes and the page cache does not hold them; it reads buffered otherwise, and where
/// direct reads are not possible, saying why. A plan that does not stream a graph file
/// reads in place. The machine's figures are given beside the plan's peak, which M
/// leaves out with what the process's ledger holds for other calls.
#[test]
fn a_stream_reads_direct_only_when_the_page_cache_can_neither_keep_nor_hold_the_edges() {
    let s = small();
    let op = pagerank("full");
    let data = s.out.index.data_bytes();
    let budget = 1 << 30;
    let streamed = Force {
        regime: Some(Regime::Streamed),
        ..Force::default()
    };
    // The plan's peak, which the machine's memory does not change.
    let peak = |graph: &Graph, force| {
        planner::plan(&op, graph, &machine(), &request(budget, force))
            .unwrap()
            .peak_bytes()
    };
    let read_beside = |free: Option<u64>, stored, force, elsewhere| {
        let graph = Graph {
            stored,
            ..s.graph()
        };
        let peak = peak(&graph, force);
        let machine = Machine {
            memory: free.map(|f| SystemMemory::new(1 << 40, peak + elsewhere + f, None, None)),
            ..machine()
        };
        let request = Request {
            elsewhere,
            ..request(budget, force)
        };
        read_mode_of(&planner::plan(&op, &graph, &machine, &request).unwrap())
    };
    let read = |free, stored, force| read_beside(free, stored, force, 0);
    let disk = |cached| {
        Some(planner::Stored {
            cached,
            direct: Ok(()),
        })
    };
    // `small` has fewer than 1,000 bytes of edges, which the plan writes in bytes.
    assert!(data < 1000);
    assert_eq!(
        read(Some(data - 1), disk(Some(0)), streamed),
        (
            ReadMode::Direct,
            format!("the page cache cannot keep the edges: {} B free", data - 1)
        )
    );
    assert_eq!(read(Some(0), disk(None), streamed).0, ReadMode::Direct);
    assert_eq!(
        read(Some(data), disk(Some(0)), streamed),
        (
            ReadMode::Buffered,
            format!("the page cache can keep the edges: {data} B free")
        )
    );
    // Each cached byte counts once. `MemAvailable` counts the page cache, these bytes
    // included: a 10 GB data part with 6 GB cached and 1 GB more available reads direct.
    let (six, one) = (data * 6 / 10, data / 10);
    assert_eq!(
        read(Some(six + one), disk(Some(six)), streamed),
        (
            ReadMode::Direct,
            format!("the page cache cannot keep the edges: {} B free", six + one)
        )
    );
    assert_eq!(
        read(Some(data), disk(Some(six)), streamed),
        (
            ReadMode::Buffered,
            format!("the page cache holds {six} B of the edges")
        )
    );
    // A few cached pages do not decide.
    assert_eq!(
        read(Some(data - 1), disk(Some(1)), streamed).0,
        ReadMode::Direct
    );
    // What the process's ledger holds for other calls is not the page cache's.
    assert_eq!(
        read_beside(Some(data), disk(Some(0)), streamed, 1 << 20).0,
        ReadMode::Buffered
    );
    // A data part that can be read direct, nothing of it cached: what the test's own
    // file offers a stream depends on the platform
    // (`a_stream_opens_the_read_mode_of_its_plan`).
    let cold = Graph {
        stored: disk(Some(0)),
        ..s.graph()
    };
    let less = SystemMemory::new(1 << 40, peak(&cold, streamed) + data, None, None);
    let crowded = |elsewhere| {
        let request = Request {
            elsewhere,
            ..request(budget, streamed)
        };
        let machine = Machine {
            memory: Some(less),
            ..machine()
        };
        planner::plan(&op, &cold, &machine, &request)
            .unwrap()
            .read_mode()
    };
    assert_eq!(crowded(0), ReadMode::Buffered);
    assert_eq!(crowded(1), ReadMode::Direct);
    // A one-pass operation follows the same rule as one of many passes.
    let one_pass = |free: u64| {
        let force = streamed;
        let p = planner::plan(&degrees(), &cold, &machine(), &request(budget, force))
            .unwrap()
            .peak_bytes();
        let machine = Machine {
            memory: Some(SystemMemory::new(1 << 40, p + free, None, None)),
            ..machine()
        };
        planner::plan(&degrees(), &cold, &machine, &request(budget, force))
            .unwrap()
            .read_mode()
    };
    assert_eq!(one_pass(data - 1), ReadMode::Direct);
    assert_eq!(one_pass(data), ReadMode::Buffered);
    // What a control group's limit leaves counts the page cache charged to it as free
    // (the probe leaves the file pages out of `memory.current`), these bytes included:
    // they count once, as in `MemAvailable`. A limit that leaves 6 GB cached and 1 GB more
    // beside the run of a 10 GB data part reads direct.
    let limited = |left: u64, cached| {
        let graph = Graph {
            stored: disk(Some(cached)),
            ..s.graph()
        };
        let peak = peak(&graph, streamed);
        let memory = SystemMemory::new(1 << 40, peak + (1 << 30), Some(1 << 35), Some(peak + left));
        let machine = Machine {
            memory: Some(memory),
            ..machine()
        };
        read_mode_of(&planner::plan(&op, &graph, &machine, &request(budget, streamed)).unwrap())
    };
    assert_eq!(
        limited(six + one, six),
        (
            ReadMode::Direct,
            format!("the page cache cannot keep the edges: {} B free", six + one)
        )
    );
    assert_eq!(
        limited(data, six),
        (
            ReadMode::Buffered,
            format!("the page cache holds {six} B of the edges")
        )
    );
    assert_eq!(
        limited(data, 0),
        (
            ReadMode::Buffered,
            format!("the page cache can keep the edges: {data} B free")
        )
    );
    assert_eq!(
        read(Some(data), disk(Some(data)), streamed),
        (
            ReadMode::Buffered,
            format!("the page cache holds {data} B of the edges")
        )
    );
    assert_eq!(
        read(None, disk(Some(data - 1)), streamed),
        (ReadMode::Buffered, "the free memory is not known".into())
    );
    assert_eq!(
        read(None, disk(Some(data)), streamed),
        (
            ReadMode::Buffered,
            format!("the page cache holds {data} B of the edges")
        )
    );
    for (no, why) in [
        (
            NoDirect::Platform,
            "this platform reads through the page cache",
        ),
        (
            NoDirect::MemoryBacked,
            "the graph file is on a file system held in memory",
        ),
        (NoDirect::Refused, "the file system refuses direct reads"),
        (
            NoDirect::Unopened,
            "the graph file cannot be opened for direct reads",
        ),
    ] {
        let refused = Some(planner::Stored {
            cached: Some(0),
            direct: Err(no),
        });
        assert_eq!(
            read(Some(0), refused, streamed),
            (ReadMode::Buffered, why.into())
        );
        let forced = Force {
            read_mode: Some(ReadMode::Direct),
            ..streamed
        };
        assert_eq!(
            read(None, refused, forced),
            (ReadMode::Buffered, why.into())
        );
    }
    let forced = Force {
        read_mode: Some(ReadMode::Buffered),
        ..streamed
    };
    assert_eq!(
        read(Some(0), disk(Some(0)), forced),
        (ReadMode::Buffered, "forced".into())
    );
    let in_memory = Force {
        regime: Some(Regime::InMemory),
        read_mode: Some(ReadMode::Direct),
        ..Force::default()
    };
    assert_eq!(
        read(Some(0), disk(Some(0)), in_memory),
        (
            ReadMode::Mapped,
            "in place, through the graph file's memory map".into()
        )
    );
    assert_eq!(
        read(Some(0), None, streamed),
        (ReadMode::Mapped, "in place, from memory".into())
    );
}

/// A streamed run opens the read mode its plan gives, through the graph's file range:
/// direct on a Linux disk, and buffered from a file held in memory (tmpfs takes
/// `O_DIRECT`, but every byte there is cached), which the plan says. The bits and the
/// bytes read are the same in every read mode.
#[test]
fn a_stream_opens_the_read_mode_of_its_plan() {
    let s = Stored::of(&Projection::new(&entries(Corpus::Ci)[3].graph));
    let op = pagerank("full");
    let reference = bits(&s.in_memory(&op).unwrap());
    let shm = std::path::Path::new("/dev/shm").join(format!("planner-{}", std::process::id()));
    let held = cfg!(target_os = "linux").then(|| {
        std::fs::write(&shm, s.out.data.as_slice().unwrap()).unwrap();
        let file = std::fs::File::open(&shm).unwrap();
        FileRange::new(&file, 0..s.out.index.data_bytes()).unwrap()
    });
    let mut runs = vec![(
        &s.out.part,
        if cfg!(target_os = "linux") {
            ReadMode::Direct
        } else {
            ReadMode::Buffered
        },
    )];
    if let Some(part) = &held {
        runs.push((part, ReadMode::Buffered));
    }
    let mut read = Vec::new();
    for (part, expected) in runs {
        let force = Force {
            regime: Some(Regime::Streamed),
            read_mode: Some(ReadMode::Direct),
            threads: Some(threads(1)),
            ..Force::default()
        };
        let graph = Graph {
            stored: Some(planner::Stored::of(part)),
            ..s.graph()
        };
        let plan = planner::plan(&op, &graph, &machine(), &request(PLENTY, force)).unwrap();
        let (mode, why) = read_mode_of(&plan);
        assert_eq!(mode, expected);
        if mode == ReadMode::Buffered {
            assert_ne!(why, "forced");
        }
        let lists = Lists {
            stream: Some(part),
            ..s.lists(false)
        };
        let memory = Memory::unlimited();
        let table = execute(&plan, &lists, &memory, &mut Session::new(), &|_| {}, None).unwrap();
        assert_eq!(bits(&table), reference);
        assert_eq!(table.run.read_mode, Some(expected));
        read.push(table.run.bytes_read.unwrap());
    }
    if held.is_some() {
        std::fs::remove_file(&shm).unwrap();
        assert_eq!(read[0], read[1], "bytes read direct and buffered");
    }
    assert!(read[0] >= s.out.index.data_bytes());
}

/// A graph file opened as Python and the bench open it, its data part evicted first:
/// reading the index through the map leaves a few pages of the data part in the page
/// cache (the kernel's read-around), and they do not decide. With less memory free beside
/// the run than the data part, the plan reads direct; with enough, buffered; once the
/// whole data part is cached, buffered whatever is free.
#[cfg(target_os = "linux")]
#[test]
fn a_graph_opened_cold_streams_direct_when_the_page_cache_cannot_keep_it() {
    use everygraph_core::ReadModes as _;

    let s = directed(50_000, 1_000_000, 7);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cold-open");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("g-{}.eg", std::process::id()));
    std::fs::write(&path, s.file.source().as_slice().unwrap()).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    // Written pages are dropped only once they are on the disk.
    file.sync_all().unwrap();
    rustix::fs::fadvise(&file, 0, None, rustix::fs::Advice::DontNeed).unwrap();
    // The product's open: a probe of the header, a map of the committed part, the index
    // read through the map.
    let probe = everygraph_io::FileSource::from_file(file.try_clone().unwrap()).unwrap();
    let probe = Container::open(probe).unwrap();
    let map = MmapSource::from_file_range(&file, probe.stable_range()).unwrap();
    let container = probe.with_source(map).unwrap();
    let index = container.section("adjacency.out.index").unwrap();
    let index = AdjacencyIndex::parse(index.as_slice().unwrap()).unwrap();
    let data = container.section("adjacency.out.data").unwrap();
    let start = data.offset();
    let part = FileRange::new(&file, start..start + data.len()).unwrap();
    let bytes = index.data_bytes();
    let cold = planner::Stored::of(&part);
    // The read-around of the index brings in a few pages of the data part, never all
    // of it; how many depends on the kernel and the drive. With none, the case this test
    // is for (a rule that reads buffered once any byte is cached) does not arise.
    let cached = cold.cached.unwrap();
    assert!(cached < bytes / 4, "{cold:?} of {bytes} B");
    if cached == 0 {
        eprintln!("skipped: opening the graph read nothing of its data part ahead here");
        std::fs::remove_file(&path).unwrap();
        return;
    }
    let op = pagerank("full");
    let budget = 1 << 30;
    let plan = |stored, free| {
        let graph = Graph {
            stored: Some(stored),
            ..Graph::of(
                &index,
                &DegreeProfile::of(&index),
                Some(path.display().to_string()),
                0,
                index.entries(),
            )
        };
        let force = Force {
            regime: Some(Regime::Streamed),
            ..Force::default()
        };
        let peak = planner::plan(&op, &graph, &machine(), &request(budget, force))
            .unwrap()
            .peak_bytes();
        let machine = Machine {
            memory: Some(SystemMemory::new(1 << 40, peak + free, None, None)),
            ..machine()
        };
        read_mode_of(&planner::plan(&op, &graph, &machine, &request(budget, force)).unwrap()).0
    };
    assert_eq!(plan(cold, bytes / 2), ReadMode::Direct);
    assert_eq!(plan(cold, bytes), ReadMode::Buffered);
    let (stream, mode) = part.stream(ReadMode::Buffered);
    assert_eq!(mode, ReadMode::Buffered);
    let mut all = vec![0_u8; usize::try_from(bytes).unwrap()];
    stream.read_at(0, &mut all).unwrap();
    let warm = planner::Stored::of(&part);
    assert_eq!(warm.cached, Some(bytes));
    // Available memory counts the cached data part.
    assert_eq!(plan(warm, bytes), ReadMode::Buffered);
    drop((container, file));
    std::fs::remove_file(&path).unwrap();
}

// ---- Properties on synthetic counts ---------------------------------------------------

/// A graph of these counts, as a file's index gives them; nothing is read. Its data part
/// takes 2 bytes an entry and 1 a node, its index 1 byte a node.
fn counted_graph(
    nodes: u32,
    entries: u64,
    max_degree: u32,
    directed: bool,
    in_lists: bool,
) -> Graph {
    let n = u64::from(nodes);
    let data_bytes = entries.saturating_mul(2).saturating_add(n);
    let in_lists = (directed && in_lists).then_some(planner::InLists {
        data_bytes,
        max_degree,
    });
    Graph {
        path: Some("graphs/counts.eg".into()),
        bytes: data_bytes.saturating_mul(2).saturating_add(n),
        nodes,
        edges: entries,
        entries,
        data_bytes,
        max_degree,
        directed,
        repeats: false,
        kept: false,
        held: n * (1 + u64::from(in_lists.is_some())),
        opened: 0,
        inn: in_lists,
        in_size: None,
        hints: everygraph_engine::hints::Hints::default(),
        stored: None,
    }
}

/// Graphs of up to 2^32 − 1 nodes and 2^40 entries, with a longest list between the
/// average and every node, and a file that holds its in-lists or not.
fn counts() -> impl Strategy<Value = Graph> {
    let nodes = prop_oneof![1..200_u32, 1..=u32::MAX];
    (
        nodes,
        0..=1_u64 << 40,
        0..=1024_u64,
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(nodes, entries, longest, directed, in_lists, repeats)| {
            let n = u64::from(nodes);
            let entries = entries % (n.saturating_mul(n).min(1 << 40) + 1);
            let average = entries.div_ceil(n);
            let most = entries.min(n);
            let max_degree = average + (most - average) * longest / 1024;
            Graph {
                repeats,
                ..counted_graph(nodes, entries, max_degree as u32, directed, in_lists)
            }
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The plan is monotone at every budget: once it fits, it fits at every budget above,
    /// and every refusal below names the same smallest budget S, at which it fits and at
    /// S − 1 not. The holders of each stage add up to the stage, and the largest stage is
    /// the plan's peak at the least, as planned and at the most.
    #[test]
    fn plans_on_synthetic_counts_are_monotone_and_add_up(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        steps in prop::collection::vec(0..4096_u64, 1..12),
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let plan = |b| planner::plan(op, &g, &machine(), &request(b, Force::default())).unwrap();
        let named = match plan(1).refusal() {
            Some(Refusal { shortfall: Some(s), .. }) => s.smallest_budget_bytes,
            Some(_) => return Ok(()),
            None => Some(1),
        };
        if let Some(s) = named {
            prop_assert!(plan(s).fits(), "{} at its smallest budget {s}", op.name());
            if s > 1 {
                let below = plan(s - 1);
                let r = below.refusal().and_then(|r| r.shortfall.as_ref());
                prop_assert_eq!(r.map(|r| r.smallest_budget_bytes), Some(Some(s)));
            }
        }
        let scale = named.unwrap_or_else(|| plan(1).peak_bytes()).max(1);
        let mut budgets: Vec<u64> = steps.iter().map(|x| scale / 1024 * x + 1).collect();
        budgets.sort_unstable();
        let mut fitted = false;
        for b in budgets {
            let p = plan(b);
            prop_assert!(!fitted || p.fits(), "{} fits, then not at {b}", op.name());
            fitted = p.fits();
            prop_assert!(!fitted || p.peak_bytes() <= b);
            if let Some(r) = p.refusal().and_then(|r| r.shortfall.as_ref()) {
                prop_assert_eq!(r.smallest_budget_bytes, named);
            }
            for stage in p.stages() {
                let least: u64 = stage.holders.iter().map(|h| h.least).sum();
                let most: Option<u64> = stage.holders.iter().map(|h| h.most).sum();
                prop_assert_eq!((least, most), (stage.least(), stage.most()));
                prop_assert!(least <= stage.bytes && most.is_none_or(|m| stage.bytes <= m));
            }
            let stages = p.stages().iter();
            prop_assert_eq!(Some(p.least_bytes()), stages.clone().map(Stage::least).max());
            prop_assert_eq!(Some(p.peak_bytes()), stages.clone().map(|s| s.bytes).max());
            let high = stages.map(Stage::most).collect::<Option<Vec<u64>>>();
            prop_assert_eq!(p.high_bytes(), high.and_then(|h| h.into_iter().max()));
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The obvious choice (ADR 0031, step 2) on synthetic counts and machine figures. A
    /// plan that fits is in memory exactly when its holders fit and its data part S is in
    /// memory: a graph never written, or S ≤ M, where M = min(machine available, limit
    /// available) − the ledger's use elsewhere − the in-memory plan's peak; each figure
    /// counts the cached bytes once, so what the page cache holds does not decide alone. A streamed plan reads direct exactly when M of its own
    /// peak is less than S and the page cache does not hold S. The thread count of a plan
    /// that fits never falls as the budget rises, so the switch to in memory keeps it.
    #[test]
    fn the_obvious_choice_follows_the_page_cache_beside_the_run(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        steps in prop::collection::vec(0..4096_u64, 1..12),
        figures in (0..4096_u64, prop::option::of(0..4096_u64), 0..=1024_u64, 0..64_u64),
        written in any::<bool>(),
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let (available, left, share, elsewhere) = figures;
        let unknown = planner::plan(op, &g, &machine(), &request(1, Force::default())).unwrap();
        let scale = unknown.peak_bytes().max(1);
        let unit = scale.saturating_add(g.data_bytes) / 2048;
        let cached = g.data_bytes / 1024 * share;
        let g = Graph {
            stored: written.then_some(planner::Stored { cached: Some(cached), direct: Ok(()) }),
            ..g
        };
        let left = left.map(|l| unit * l);
        let memory = SystemMemory::new(u64::MAX, unit * available, left.map(|_| u64::MAX), left);
        let m = Machine { memory: Some(memory), ..machine() };
        let elsewhere = unit * elsewhere;
        let free = |peak: u64| {
            let room = left.map_or(memory.machine_available, |l| memory.machine_available.min(l));
            room.saturating_sub(elsewhere.saturating_add(peak))
        };
        let plan = |b, force| {
            let request = Request { elsewhere, ..request(b, force) };
            planner::plan(op, &g, &m, &request).unwrap()
        };
        let mut budgets: Vec<u64> = steps.iter().map(|x| scale / 1024 * x + 1).collect();
        budgets.sort_unstable();
        let mut threads = NonZeroUsize::MIN;
        for b in budgets {
            let p = plan(b, Force::default());
            if !p.fits() {
                continue;
            }
            prop_assert!(p.threads() >= threads, "{} at {b}: threads fell", op.name());
            threads = p.threads();
            if p.kept() || p.tier() != Tier::Compressed {
                continue;
            }
            prop_assert!(p.peak_bytes() <= b);
            let data = json(&p.to_json())["regime"]["working_bytes"].as_u64().unwrap();
            let held = Force {
                regime: Some(Regime::InMemory),
                threads: Some(p.threads()),
                ..Force::default()
            };
            let held = plan(b, held).peak_bytes();
            let resident = !written || data <= free(held);
            prop_assert_eq!(
                p.regime() == Regime::InMemory,
                resident && held <= b,
                "{} at {}: {}", op.name(), b, p
            );
            if p.regime() == Regime::Streamed {
                let direct = free(p.peak_bytes()) < data && cached < data;
                prop_assert_eq!(p.read_mode() == ReadMode::Direct, direct, "{}", p);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The default budget (P-11) on synthetic counts and machine figures. With figures it
    /// is the rule of `SystemMemory::default_budget` on the threads the plan would take
    /// with no limit. With none it is the smallest budget that fits on those threads: the
    /// plan fits wherever the plan with no limit does and keeps its threads, a byte less
    /// does not fit on them, a written graph with edges is never planned in memory, and
    /// a graph never written is.
    #[test]
    fn the_default_budget_follows_the_figures_or_is_the_smallest_that_fits(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        figures in (1..=u64::MAX, any::<u64>(), prop::option::of(any::<u64>()), any::<u64>()),
        commit in prop::option::of(any::<u64>()),
        written in any::<bool>(),
        elsewhere in 0..=1_u64 << 40,
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let g = Graph {
            stored: written.then_some(planner::Stored { cached: Some(0), direct: Ok(()) }),
            ..g
        };
        let plan = |m: &Machine, memory: Option<u64>, force| {
            let request = Request {
                memory: memory.map(|b| (b, Origin::Argument)),
                elsewhere,
                force,
                ..Request::default()
            };
            planner::plan(op, &g, m, &request).unwrap()
        };
        let unlimited = plan(&machine(), Some(u64::MAX), Force::default());
        let first = unlimited.threads();

        let (total, available, limit, left) = figures;
        let memory = SystemMemory::new(total, available % total, limit, limit.map(|l| left % l.max(1)));
        let memory = commit.map_or(memory, |c| memory.with_commit(c));
        let known = Machine { memory: Some(memory), ..machine() };
        let p = plan(&known, None, Force::default());
        prop_assert_eq!(p.budget(), memory.default_budget(first.get()), "{:?}", memory);
        prop_assert!(p.budget() <= memory.available());
        prop_assert!(p.threads() <= first);

        let p = plan(&machine(), None, Force::default());
        prop_assert_eq!(p.budget(), unlimited.peak_bytes());
        prop_assert_eq!(p.threads(), first, "{}", p);
        prop_assert_eq!(p.fits(), unlimited.fits(), "{}", p);
        if p.fits() {
            prop_assert!(p.peak_bytes() <= p.budget(), "{}", p);
            let fixed = Force { threads: Some(first), ..Force::default() };
            let below = plan(&machine(), Some(p.budget() - 1), fixed);
            prop_assert!(!below.fits(), "{} fits a byte below its default: {}", op.name(), below);
            let data = json(&p.to_json())["regime"]["working_bytes"].as_u64().unwrap();
            if !p.kept() && p.tier() == Tier::Compressed {
                prop_assert_eq!(p.regime() == Regime::InMemory, !written || data == 0, "{}", p);
            }
        }
    }
}

/// No figure saturates at 2^32 − 1 nodes and 2^40 entries: each plan's least, peak and
/// high are far below 2^64, and above those of a graph of half the counts.
#[test]
fn plans_do_not_saturate_at_the_largest_counts() {
    for directed in [false, true] {
        let large = counted_graph(u32::MAX, 1 << 40, u32::MAX, directed, true);
        let half = counted_graph(u32::MAX / 2, 1 << 39, u32::MAX / 2, directed, true);
        for op in operations(u32::MAX) {
            let plan = |g: &Graph| {
                planner::plan(&op, g, &machine(), &request(1, Force::default())).unwrap()
            };
            let (p, q) = (plan(&large), plan(&half));
            if p.refusal().is_some_and(|r| r.error == "Unsupported") {
                continue;
            }
            let what = format!("{} {:?} directed {directed}", op.name(), op.parameters());
            assert_eq!(p.bounded(), q.bounded(), "{what}");
            let highs = p.high_bytes().zip(q.high_bytes());
            let pairs = [
                (p.least_bytes(), q.least_bytes()),
                (p.peak_bytes(), q.peak_bytes()),
            ];
            for (a, b) in pairs.into_iter().chain(highs) {
                assert!(a < 1 << 60 && a > b, "{what}: {a} against {b}");
            }
        }
    }
}

// ---- Admission ------------------------------------------------------------------------

/// Two operations whose kernel counts first, declared as a crate of algorithms declares
/// one: it counts the entries it keeps (all, those of an even target, or those of target
/// 0), says so at its checkpoint (or, `unsaid`, keeps all and says nothing of them), and
/// only then holds 8 bytes for each and for each node.
/// `counting` bounds them by 8 bytes an entry and a node, which keeping all reaches, and
/// from below by 8 bytes a node; `gathering` declares no bound for them. After the
/// checkpoint the kernel also holds 64 bytes a node that it does not count there: an
/// upper bound to the end. On a directed graph both need the in-lists, and read the
/// out-lists.
mod counting {
    use everygraph_core::{Memory, NodeArray};
    use everygraph_kernels::edge_map::{Error, Source, all, one_segment_mut};
    use everygraph_kernels::operation::{
        Arg, Args, Bytes, Category, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, Kernel,
        Lanes, Needs, Output, Param, Pass, Rep, Returns, Schema, Times, Use, Work, kind,
    };

    static PARAMS: [Param; 1] = [Param::choice(
        "keep",
        &["all", "even", "first", "unsaid"],
        "all",
        "the entries it keeps, by their target",
    )];

    const KEEP: Arg<kind::Choice> = Arg::new(&PARAMS, "keep");

    /// The kept entries, 8 bytes each and 8 bytes a node: a name too long for its column.
    pub(super) const KEPT: &str = "kept entries, 8 bytes each and a node";

    static COLUMNS: [ColumnSpec; 1] =
        [ColumnSpec::new("kept", ColumnType::U64, "the entries kept")];

    /// The entry `name` whose work is `work`.
    const fn entry(name: &'static str, work: fn(&Args, &Counts) -> Work) -> Entry {
        Entry::new(
            name,
            Category::Structure,
            "the entries of each node that it keeps",
            Returns::Fixed(Schema::nodes(&COLUMNS)),
            work,
            &Counting,
        )
        .params(&PARAMS)
        .needs(|_, directed| {
            Ok(if directed {
                Needs::OUT.with(Rep::InLists, Use::Needs)
            } else {
                Needs::OUT
            })
        })
        .checkpoint("the entries it keeps")
    }

    /// The work of a run that holds `kept` for the entries it keeps.
    fn work(kept: Holder) -> Work {
        Work {
            step: "count and keep",
            holders: vec![
                Holder::exact("counts", Bytes::nodes(8), &["counts"]),
                kept,
                Holder::upper("spare", Bytes::nodes(64)),
            ],
            readers: 1,
            passes: vec![Pass::scan("entries", Times::exactly(1))],
        }
    }

    pub(super) static COUNTING: Entry = entry("counting", |_, _| {
        work(Holder::upper(KEPT, Bytes::nodes(8).and_entries(8)).at_least(Bytes::nodes(8)))
    });

    /// As [`COUNTING`], with a table of 16 MiB for each thread: its budget for all the
    /// threads is well above the one for one thread.
    pub(super) static TALLYING: Entry = entry("tallying", |_, _| {
        let kept = Holder::upper(KEPT, Bytes::nodes(8).and_entries(8)).at_least(Bytes::nodes(8));
        let mut work = work(kept);
        let tables = Holder::upper("tables", Bytes::ZERO.and_workers(1 << 24));
        work.holders.push(tables);
        work
    });

    pub(super) static GATHERING: Entry =
        entry("gathering", |_, _| work(Holder::unknown(KEPT, &[KEPT])));

    struct Counting;

    impl Kernel for Counting {
        fn run<S: Source>(
            &self,
            args: &Args,
            lanes: &Lanes<'_, '_, '_, S>,
            memory: &Memory,
        ) -> Result<Output, Error> {
            let n = lanes.out.nodes() as usize;
            let keep = args.get(KEEP);
            let mut counts = NodeArray::try_from_fn(memory, "counts", n, |_| 0_u64)?;
            lanes.out.scan(
                one_segment_mut(&mut counts)?,
                all,
                |(): &mut (), o, i, row, _| {
                    let kept = row.list.iter().filter(|v| match keep {
                        "all" | "unsaid" => true,
                        "even" => v.index() % 2 == 0,
                        _ => v.index() == 0,
                    });
                    o[i] = kept.count() as u64;
                },
            )?;
            let kept = counts.iter().sum::<u64>() as usize + n;
            let said = [(KEPT, 8 * kept as u64)];
            lanes
                .checkpoint
                .reached(if keep == "unsaid" { &[] } else { &said })
                .map_err(|e| Error::Memory(e.into()))?;
            let _entries = NodeArray::try_from_fn(memory, KEPT, kept, |i| i)?;
            let _spare = NodeArray::try_from_fn(memory, "spare", 8 * n, |i| i)?;
            Ok(Output::column("kept", Column::U64(counts)))
        }
    }
}

/// The text of a plan decided after counting (`design/preview/explain.md` § 5): two
/// `fits` lines, with what counting holds and what it counts, then the most after; the
/// holder counted first with its range, on a line of its own under a long name, and the
/// stage with the range of the two, aligned alike in ASCII; and at the checkpoint, the
/// refusal of what the run counted, with one budget on the threads it was forced to.
#[test]
fn a_plan_decided_after_counting_says_what_it_counts() {
    use counting::KEPT;

    let op = counting::COUNTING.call([]).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let g = counted_graph(1 << 20, 1 << 24, 1000, false, false);
    let plenty = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
    let budget = plenty.counting_bytes().midpoint(plenty.peak_bytes());
    let p = planner::plan(&op, &g, &machine(), &request(budget, one)).unwrap();
    assert_eq!(p.band(), planner::Band::Checkpoint);
    let text = p.shown(planner::Surface::Python).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[1..3],
        [
            "  fits     37.0 MB of 138 MB budget (memory=) to count the entries it keeps,",
            "           then up to 239 MB: decided once they are counted",
        ],
        "{text}"
    );
    let stages = text.split_once("  stages\n").unwrap().1;
    assert!(
        stages.starts_with(
            "    counting, at its peak                             37.0 MB … 239 MB
      graph indexes                                             1.0 MB
      counts                     1,048,576 × 8 bytes            8.4 MB
      kept entries, 8 bytes each and a node
                                 counted first         8.4 MB … 143 MB
      spare                      1,048,576 × 64 bytes        ≤ 67.1 MB
"
        ),
        "{text}"
    );
    // In ASCII, `<=` and `...` take the room of the padding: each figure ends where it
    // does in Unicode.
    let ascii = p.shown(planner::Surface::Python).ascii().to_string();
    assert_eq!(ascii.lines().count(), lines.len());
    for (a, u) in ascii.lines().zip(&lines) {
        let swapped = u.replace('≤', "<=").replace('…', "...");
        let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(a.chars().count(), u.chars().count(), "{a}");
        assert_eq!(words(a), words(&swapped), "{a}");
    }
    // The run counts more than the budget holds: refused there, with what it counted.
    let refused = p.counted(&[(KEPT, 8 << 24)]);
    let r = refused.refusal().unwrap();
    assert_eq!(r.message, "Not enough memory to go on.");
    assert_eq!(
        r.why,
        "counting needs 230 MB, now counted exactly. The budget is 138 MB."
    );
    let ways: Vec<(&str, &str)> = r
        .ways_forward
        .iter()
        .map(|w| (w.command.as_str(), w.note.as_str()))
        .collect();
    assert_eq!(
        ways,
        [(
            "--memory 300MB",
            "the smallest budget that works for this graph"
        )]
    );
}

/// A run admitted to its checkpoint on one thread, refused there: the sentence says what
/// it counted on its thread, and when the budget for all the threads the call takes
/// rounds above the smallest, the refusal offers both (P-14), as before any work.
#[test]
fn a_refusal_at_the_checkpoint_offers_the_budget_for_all_threads() {
    use counting::KEPT;

    let op = counting::TALLYING.call([]).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let g = counted_graph(1 << 20, 1 << 24, 1000, false, false);
    let alone = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
    let budget = alone.counting_bytes().midpoint(alone.peak_bytes());
    let p = planner::plan(&op, &g, &machine(), &request(budget, Force::default())).unwrap();
    assert_eq!(
        (p.band(), p.threads()),
        (planner::Band::Checkpoint, threads(1))
    );
    let refused = p.counted(&[(KEPT, 8 << 24)]);
    assert_eq!(refused.threads(), threads(1));
    let r = refused.refusal().unwrap();
    assert_eq!(
        r.why,
        "tallying needs 247 MB, now counted exactly. The budget is 146 MB."
    );
    let ways: Vec<(&str, &str)> = r
        .ways_forward
        .iter()
        .map(|w| (w.command.as_str(), w.note.as_str()))
        .collect();
    assert_eq!(
        ways,
        [
            (
                "--memory 300MB",
                "the smallest budget that works for this graph (1 thread)"
            ),
            ("--memory 600MB", "the budget for all 16 threads"),
        ]
    );
}

/// The ledger of a process that holds its own part of the reserve and `held` bytes for an
/// open graph, as Python's does.
fn process(limit: u64, held: u64) -> Arc<Budget> {
    let root = Arc::new(Budget::new(limit));
    for (purpose, bytes) in [("the process itself", PROCESS_RESERVE), ("a graph", held)] {
        root.try_reserve(purpose, MemoryKind::Anonymous, bytes)
            .unwrap();
    }
    root
}

/// The accountant of a run. When the run first reserves the entries it keeps, which is
/// after its checkpoint, it notes what the process's ledger holds, and another call
/// takes all that the ledger has left: from there on only the run's claim pays.
struct Watch {
    run: Arc<Budget>,
    root: Arc<Budget>,
    seen: Mutex<Option<(u64, everygraph_core::Reservation)>>,
}

impl MemoryAccountant for Watch {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        let mut seen = self.seen.lock().unwrap();
        if purpose == counting::KEPT && seen.is_none() {
            let (held, left) = (self.root.used(), self.root.limit() - self.root.used());
            let others = Memory::from(Arc::clone(&self.root));
            let other = others.reserve("a later call", MemoryKind::Anonymous, left);
            *seen = Some((held, other.unwrap()));
        }
        drop(seen);
        self.run.try_reserve(purpose, kind, bytes)
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        self.run.release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.run.available()
    }

    fn pages(&self) -> Pages {
        self.run.pages()
    }

    fn trim_claim(&self, bytes: u64) {
        self.run.trim_claim(bytes);
    }
}

/// What a call left: the result's bits or the error of its run, the estimate its run
/// recorded, the phases that began, what the process's ledger held for it when it was
/// admitted and when it reserved after its checkpoint, and what the ledger still held
/// for it once its grant was dropped, its session alive.
struct Admitted {
    plan: Plan,
    out: Result<Vec<u64>, RunError>,
    estimate: Option<u64>,
    began: usize,
    claimed: u64,
    counted: Option<u64>,
    left: u64,
}

/// Plans `op` on `s` under `budget` with `force` inside `root`, admits it and runs it in
/// its grant; the refusal of a plan that is not admitted. As its first phase begins,
/// another call takes all that the ledger has left, and a later call does so again once
/// the run has counted ([`Watch`]): an admitted call has its claim, and needs no more.
/// When the call is over, the ledger holds for it what its session keeps.
fn admitted(
    s: &Stored,
    op: &Call,
    (budget, force): (u64, Force),
    root: &Arc<Budget>,
) -> Result<Admitted, Box<Refusal>> {
    let mut session = Session::new();
    let ask = request(budget, force).within(root, s.graph().held);
    let plan = planner::plan(op, &s.graph(), &machine(), &ask).unwrap();
    let before = root.used();
    let grant = plan
        .admit(root, &mut session)
        .map_err(|refused| Box::new(refused.refusal().unwrap().clone()))?;
    let claimed = root.used() - before;
    let began = AtomicUsize::new(0);
    let lists = s.lists(grant.plan().regime() == Regime::Mapped);
    let (others, other) = (Memory::from(Arc::clone(root)), Mutex::new(None));
    let begin = |_: &planner::Phase| {
        if began.fetch_add(1, Ordering::Relaxed) == 0 {
            let left = root.limit() - root.used();
            *other.lock().unwrap() = Some(
                others
                    .reserve("another call", MemoryKind::Anonymous, left)
                    .unwrap(),
            );
        }
    };
    let watch = Arc::new(Watch {
        run: Arc::clone(grant.budget()),
        root: Arc::clone(root),
        seen: Mutex::new(None),
    });
    let memory = Memory::new(Arc::clone(&watch) as Arc<dyn MemoryAccountant>);
    let out = execute(grant.plan(), &lists, &memory, &mut session, &begin, None);
    let estimate = out.as_ref().ok().and_then(|o| o.run.estimate);
    let out = out.map(|o| bits(&o));
    assert!(grant.peak() <= grant.plan().budget(), "{}", op.name());
    let other = other.into_inner().unwrap().map_or(0, |held| held.bytes());
    let seen = watch.seen.lock().unwrap().take();
    let counted = seen.map(|(held, _)| held - before - other);
    let plan = grant.plan().clone();
    drop((memory, grant));
    let left = root.used() - before;
    assert_eq!(left, session.held_bytes(), "{}", op.name());
    Ok(Admitted {
        plan,
        out,
        estimate,
        began: began.into_inner(),
        claimed,
        counted,
        left,
    })
}

/// A directed graph whose file holds no in-lists: a run that needs them builds them.
fn one_way(n: u32, m: usize, seed: u64) -> Stored {
    Stored {
        inn: None,
        ..directed(n, m, seed)
    }
}

/// The raw tier, forced: the run decodes the copy first.
fn raw_tier() -> Force {
    Force {
        tier: Some(Tier::Raw),
        ..Force::default()
    }
}

/// Admission in three bands (ADR 0031, step 1; ux-contract P-22), for every entry that
/// declares a checkpoint and has a bound, the registry's and one made here, on several
/// graphs, also on a raw copy and on in-lists that the run builds first. With `high` the
/// plan's peak and `least` what it holds until its checkpoint: a budget of `high` runs;
/// one below `least` is refused before any work, naming `high`; one in between runs to
/// the checkpoint, and there continues, or is refused with `when: "checkpoint"` and the
/// exact smallest budget S: every budget below S is refused there naming S, and S runs,
/// with S as the estimate its result records. A grant holds the whole budget until the
/// run is decided; a run that counted holds the plan of what it counted, and the ledger
/// has the rest for other calls. A refusal at either point leaves the ledger at what it
/// held before the call, whatever the run built, and the graph file byte for byte,
/// which `verify --deep` accepts.
#[test]
fn a_call_with_a_checkpoint_is_admitted_in_three_bands_and_refused_without_a_trace() {
    use everygraph_format::verify::{Depth, verify};

    let mut entries = everygraph_engine::operations();
    entries.push(&counting::COUNTING);
    let mut decided = [0, 0];
    let graphs = [
        (small(), Force::default()),
        (star(300), Force::default()),
        (path(300), Force::default()),
        (band(2000), Force::default()),
        (path(3000), raw_tier()),
        (star(300), raw_tier()),
        (one_way(3000, 4000, 7), Force::default()),
    ];
    for (s, force) in graphs {
        let file = s.file.source().as_slice().unwrap().to_vec();
        let held = s.graph().held;
        let own = held + PROCESS_RESERVE;
        let calls = entries
            .iter()
            .filter(|e| e.checkpoint.is_some())
            .flat_map(|e| e.variants(s.nodes() / 2));
        for op in calls {
            let what = format!(
                "{} {:?} on {} nodes, {:?}",
                op.name(),
                op.parameters(),
                s.nodes(),
                force.tier
            );
            let root = process(PLENTY, held);
            let baseline = root.used();
            let unchanged = |what: &str| {
                assert_eq!(root.used(), baseline, "{what}");
                assert_eq!(s.file.source().as_slice().unwrap(), &file[..], "{what}");
                let source = MemorySource::new(file.clone());
                let report = verify(&source, Depth::Deep, &Memory::unlimited()).unwrap();
                assert!(report.is_intact(), "{what}");
            };
            let wide = admitted(&s, &op, (PLENTY, force), &root).unwrap();
            let expected = wide.out.unwrap();
            let (least, high) = (wide.plan.counting_bytes(), wide.plan.peak_bytes());
            assert!(least < high, "{what}: nothing to count");
            assert_eq!(wide.plan.band(), planner::Band::Run, "{what}");
            let phases = wide.plan.phases().len();
            let builds = force.tier.is_some() || s.directed;
            assert_eq!(phases, 1 + usize::from(builds), "{what}");
            assert_eq!(wide.left > 0, builds, "{what}");

            // Within the budget: it runs, on a claim of its peak, lowered to the plan of
            // what it counted once it has.
            let fits = admitted(&s, &op, (high, force), &root).unwrap();
            assert_eq!(fits.plan.band(), planner::Band::Run, "{what}");
            assert_eq!(fits.claimed, high - own, "{what}");
            assert_eq!(fits.counted, fits.estimate.map(|e| e - own), "{what}");
            assert_eq!(fits.out.unwrap(), expected, "{what}");

            // The least above the budget: refused before any work.
            let refused = admitted(&s, &op, (least - 1, force), &root).err().unwrap();
            assert_eq!(refused.when, planner::When::Before, "{what}");
            let named = refused.shortfall.as_ref().unwrap().smallest_budget_bytes;
            assert_eq!(named, Some(high), "{what}");
            assert!(!refused.to_json().contains("\"when\""), "{what}");
            unchanged(&what);

            // In between: decided at the checkpoint, with the exact smallest budget.
            let (mut exact, mut smallest) = (None, None);
            let step = ((high - least) / 16).max(1);
            let mut budgets: Vec<u64> = (least..high).step_by(step as usize).collect();
            budgets.push(high - 1);
            for b in budgets {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                assert_eq!(run.began, phases, "{what} at {b}");
                let doc = json(&run.plan.to_json());
                check_schema("plan:1", &doc);
                let peak = &doc["estimate"]["peak_memory_bytes"];
                assert_eq!(
                    (doc["fits"].as_bool(), peak["high"].as_u64()),
                    (Some(true), Some(b))
                );
                assert!(
                    run.plan
                        .to_string()
                        .contains("decided once they are counted")
                );
                match run.out {
                    Ok(bits) => {
                        assert_eq!(bits, expected, "{what} at {b}");
                        assert!(
                            exact.is_none_or(|s| s <= b),
                            "{what}: ran at {b} below {exact:?}"
                        );
                        exact = exact.or(Some(b));
                        // The estimate of a run that counted is the peak of what it
                        // counted, and so is what it holds of the ledger from there on.
                        let counted = run.estimate.unwrap();
                        assert!(counted <= b, "{what} at {b}: {counted}");
                        assert!(smallest.is_none_or(|s| s == counted), "{what} at {b}");
                        assert_eq!(run.counted, Some(counted - own), "{what} at {b}");
                        decided[0] += 1;
                    }
                    Err(RunError::Refused(r)) => {
                        assert_eq!(r.when, planner::When::Checkpoint, "{what} at {b}");
                        // The session keeps nothing the run built.
                        assert_eq!((run.left, run.counted), (0, None), "{what} at {b}");
                        let doc = json(&r.to_json());
                        check_schema("error:1", &doc);
                        assert_eq!(doc["when"], "checkpoint");
                        assert_eq!(doc["changed"], false);
                        let shortfall = r.shortfall.as_ref().unwrap();
                        assert_eq!(shortfall.budget_bytes, b);
                        let named = shortfall.smallest_budget_bytes.unwrap();
                        assert!(b < named && named <= high, "{what} at {b}: {named}");
                        assert!(smallest.is_none_or(|s| s == named), "{what} at {b}");
                        smallest = Some(named);
                        assert!(exact.is_none(), "{what}: refused at {b} above {exact:?}");
                        // The budget it names runs, and one byte less does not.
                        let at = admitted(&s, &op, (named, force), &root).unwrap();
                        assert_eq!(at.out.unwrap(), expected, "{what} at {named}");
                        let below = admitted(&s, &op, (named - 1, force), &root).unwrap();
                        let Err(RunError::Refused(again)) = below.out else {
                            panic!("{what}: ran below {named}");
                        };
                        let again = again.shortfall.as_ref().unwrap().smallest_budget_bytes;
                        assert_eq!(again, Some(named), "{what}");
                        decided[1] += 1;
                    }
                    Err(e) => panic!("{what} at {b}: {e}"),
                }
                unchanged(&what);
            }
        }
    }
    assert!(decided[0] > 0 && decided[1] > 0, "{decided:?}");
}

/// A call with a checkpoint ahead and a holder of no bound is decided at its checkpoint
/// at every budget, on a claim of its whole budget: its peak counts that holder at
/// nothing, so a claim of the peak would leave what the run counts to whichever call
/// takes it first. Once it has counted, it holds the plan of what it counted. Below
/// what it holds until its checkpoint it is refused before any work, with no smallest
/// budget; from there to the exact smallest budget S it is refused at the checkpoint
/// naming S, the ledger at what it held before; from S on it runs, though another call
/// holds all that the ledger has left. A run that says nothing of that holder at its
/// checkpoint still has no bound, and keeps its whole claim.
#[test]
fn a_call_without_a_bound_holds_its_whole_budget_until_it_has_counted() {
    for (s, force) in [
        (small(), Force::default()),
        (star(300), Force::default()),
        (path(3000), raw_tier()),
        (one_way(3000, 4000, 7), Force::default()),
    ] {
        let held = s.graph().held;
        let own = held + PROCESS_RESERVE;
        for op in counting::GATHERING.variants(0) {
            let what = format!("{:?} on {} nodes", op.parameters(), s.nodes());
            let root = process(PLENTY, held);
            let baseline = root.used();
            let wide = admitted(&s, &op, (PLENTY, force), &root).unwrap();
            assert!(!wide.plan.bounded(), "{what}");
            assert_eq!(wide.plan.band(), planner::Band::Checkpoint, "{what}");
            assert_eq!(wide.claimed, PLENTY - own, "{what}");
            if op.parameters().contains(&("keep", "unsaid".to_owned())) {
                // The plan of what it counted has no bound either: the claim stays.
                assert_eq!(wide.counted, Some(PLENTY - own), "{what}");
                assert_eq!(wide.estimate, Some(wide.plan.peak_bytes()), "{what}");
                assert!(wide.out.is_ok(), "{what}");
                continue;
            }
            let (least, exact) = (wide.plan.counting_bytes(), wide.estimate.unwrap());
            assert!(
                least <= wide.plan.peak_bytes() && wide.plan.peak_bytes() < exact,
                "{what}"
            );
            assert_eq!(wide.counted, Some(exact - own), "{what}");
            let expected = wide.out.unwrap();

            let refused = admitted(&s, &op, (least - 1, force), &root).err().unwrap();
            assert_eq!(refused.when, planner::When::Before, "{what}");
            assert_eq!(
                refused.shortfall.as_ref().unwrap().smallest_budget_bytes,
                None
            );
            for b in [least, least.midpoint(exact), exact - 1] {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                let Err(RunError::Refused(r)) = run.out else {
                    panic!("{what}: ran at {b}, below {exact}");
                };
                assert_eq!(r.when, planner::When::Checkpoint, "{what} at {b}");
                let named = r.shortfall.as_ref().unwrap().smallest_budget_bytes;
                assert_eq!(named, Some(exact), "{what} at {b}");
                assert_eq!((run.left, root.used()), (0, baseline), "{what} at {b}");
            }
            for b in [exact, exact + 1, 2 * exact] {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                assert_eq!(run.counted, Some(exact - own), "{what} at {b}");
                assert_eq!(run.estimate, Some(exact), "{what} at {b}");
                assert_eq!(run.out.unwrap(), expected, "{what} at {b}");
            }
            assert_eq!(root.used(), baseline, "{what}");
        }
    }
}

/// The plan of a run that counted is the plan of the run as it runs: on its threads, in
/// its regime, on its tier and with the read window of its stream, also where the same
/// call planned afresh with those counts would choose another regime, more threads or a
/// wider window. Here the page cache can keep the edges beside what the run counted, and
/// not beside its upper bound: the run streams, and its plan at the checkpoint counts
/// the stream. A count below a holder's least counts as its least, so the plan of what
/// a run counted is never below what the run holds until its checkpoint.
#[test]
fn the_plan_of_a_run_that_counted_keeps_its_threads_regime_tier_and_window() {
    use counting::KEPT;

    let op = counting::COUNTING.call([]).unwrap();
    let ask = request(PLENTY, Force::default());
    let same = |p: &Plan, counted: &Plan| {
        assert_eq!(
            (
                counted.threads(),
                counted.regime(),
                counted.tier(),
                counted.window()
            ),
            (p.threads(), p.regime(), p.tier(), p.window())
        );
        assert_eq!(counted.counting_bytes(), counted.peak_bytes());
    };
    for (nodes, entries) in [(1000, 50_000), (1 << 20, 1 << 26)] {
        let mut g = counted_graph(nodes, entries, 1000, false, false);
        g.stored = Some(planner::Stored {
            cached: Some(0),
            direct: Ok(()),
        });
        let in_memory = planner::plan(&op, &g, &machine(), &ask).unwrap();
        assert_eq!(in_memory.regime(), Regime::InMemory);
        let available = in_memory.peak_bytes() + g.data_bytes - 1;
        let m = Machine {
            memory: Some(SystemMemory::new(1 << 50, available, None, None)),
            ..machine()
        };
        let p = planner::plan(&op, &g, &m, &ask).unwrap();
        assert_eq!(p.regime(), Regime::Streamed, "{p}");
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits() && counted.peak_bytes() + 8 * entries <= p.peak_bytes());
        // A run admitted to its checkpoint took fewer threads to fit: it keeps them.
        let one = Force {
            threads: Some(threads(1)),
            ..Force::default()
        };
        let high = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
        let below = request(high.peak_bytes() - 1, Force::default());
        let p = planner::plan(&op, &g, &machine(), &below).unwrap();
        assert_eq!(
            (p.band(), p.threads().get()),
            (planner::Band::Checkpoint, 1)
        );
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits());
        // The least of the kept entries is 8 bytes a node: a smaller count counts as it.
        let kept = |p: &Plan| {
            let phase = p.stages().last().unwrap();
            *phase.holders.iter().find(|h| h.name == KEPT).unwrap()
        };
        let least = 8 * u64::from(nodes);
        assert_eq!(
            (kept(&counted).least, kept(&counted).most),
            (least, Some(least))
        );
        let nothing = p.counted(&[(KEPT, 0), ("spare", 0)]);
        assert_eq!(nothing.peak_bytes(), p.counting_bytes());
        // A stream admitted to its checkpoint reads through the smallest window, and
        // its readers keep it: the plan of what it counted counts no wider one, though
        // the budget then has room for it.
        let stream = Force {
            regime: Some(Regime::Streamed),
            ..one
        };
        let floor = planner::plan(&op, &g, &machine(), &request(1, stream)).unwrap();
        let below = request(floor.peak_bytes() - 1, stream);
        let p = planner::plan(&op, &g, &machine(), &below).unwrap();
        assert_eq!(
            (p.band(), p.regime()),
            (planner::Band::Checkpoint, Regime::Streamed)
        );
        let wider = planner::plan(&op, &g, &machine(), &request(PLENTY, stream)).unwrap();
        assert!(p.window() < wider.window());
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits());
    }
}

/// A call whose memory another call took between its plan and its admission is planned
/// again in exactly what the ledger has left: it is granted that plan, on fewer threads,
/// down to the smallest budget of the call, and one byte below it is refused before any
/// work, naming that budget and the budget it had.
#[test]
fn a_call_whose_memory_another_took_is_planned_again_in_what_is_left() {
    let g = counted_graph(1 << 20, 1 << 27, 1 << 10, false, false);
    let op = pagerank("full");
    let ask = |root: &Budget| Request::default().within(root, g.held);
    let plan = |request: &Request| planner::plan(&op, &g, &machine(), request).unwrap();
    let alone = plan(&ask(&process(u64::MAX, g.held)));
    let peak = alone.peak_bytes();
    let smallest = plan(&request(1, Force::default()))
        .refusal()
        .and_then(|r| r.shortfall.as_ref())
        .and_then(|s| s.smallest_budget_bytes)
        .unwrap();
    assert!(alone.threads().get() > 1 && smallest < peak);
    let own = g.held + PROCESS_RESERVE;
    for taken in [
        0,
        1,
        (peak - smallest) / 2,
        peak - smallest,
        peak - smallest + 1,
    ] {
        // The ledger has room for the call alone, on all its threads.
        let root = process(peak, g.held);
        let first = plan(&ask(&root));
        assert_eq!((first.budget(), first.threads()), (peak, alone.threads()));
        root.try_reserve("another call", MemoryKind::Anonymous, taken)
            .unwrap();
        let left = peak - taken;
        match first.admit(&root, &mut Session::new()) {
            Ok(grant) => {
                let p = grant.plan();
                assert!(left >= smallest, "granted with {left} left");
                assert_eq!(p.budget(), left);
                assert_eq!(p.threads() < first.threads(), taken > 0);
                assert_eq!(root.used(), own + taken + p.peak_bytes() - own);
                assert!(p.peak_bytes() <= left);
            }
            Err(refused) => {
                assert_eq!(left, smallest - 1, "refused with {left} left");
                let refusal = refused.refusal().unwrap();
                let shortfall = refusal.shortfall.as_ref().unwrap();
                assert_eq!(shortfall.budget_bytes, left);
                assert_eq!(shortfall.smallest_budget_bytes, Some(smallest));
                assert_eq!(refusal.when, planner::When::Before);
                assert_eq!(root.used(), own + taken);
            }
        }
    }
}

/// A plan that drops what its session keeps is admitted after the drop: the ledger gets
/// the copy back first, and then holds the whole plan in one claim, also when it had no
/// room for the claim beside the copy.
#[test]
fn what_a_plan_drops_is_given_back_before_its_claim() {
    let s = path(20_001);
    let held = s.graph().held;
    let own = held + PROCESS_RESERVE;
    let root = process(PLENTY, held);
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..one
    };
    let mut session = Session::new();
    let plan = |op: &Call, budget: u64, force: Force, session: &Session| {
        let ask = session.request(&s.lists(false), request(budget, force));
        let ask = ask.within(&root, held + session.held_bytes());
        planner::plan(op, &s.graph(), &machine(), &ask).unwrap()
    };
    let run = |grant: &planner::Grant, session: &mut Session| {
        let lists = s.lists(grant.plan().regime() == Regime::Mapped);
        bits(
            &execute(
                grant.plan(),
                &lists,
                &grant.memory(),
                session,
                &|_| {},
                None,
            )
            .unwrap(),
        )
    };
    let first = plan(&search(0, None, "out"), PLENTY, raw, &session);
    let grant = first.admit(&root, &mut session).unwrap();
    run(&grant, &mut session);
    drop(grant);
    let copy = session.raw_bytes().expect("the copy is built");
    assert_eq!(root.used(), own + copy);

    let core = kcore();
    let peak = plan(&core, PLENTY, one, &Session::new()).peak_bytes();
    // Other calls leave the ledger less than the plan claims, until the copy is dropped.
    let left = (peak - own).saturating_sub(copy);
    let others = PLENTY - root.used() - left;
    root.try_reserve("other calls", MemoryKind::Anonymous, others)
        .unwrap();
    let second = plan(&core, peak, one, &session);
    assert!(second.fits() && second.drops(Rep::Raw), "{second}");
    assert_eq!(second.budget(), peak);
    let grant = second.admit(&root, &mut session).unwrap();
    assert!(session.raw_bytes().is_none());
    assert_eq!(root.used(), others + peak);
    assert_eq!(
        run(&grant, &mut session),
        bits(&s.in_memory(&core).unwrap())
    );
}

/// A call planned again after its session dropped a copy is planned without the copy:
/// the plan that is granted neither drops it a second time nor counts it beside the run,
/// and its claim is what the plan counts.
#[test]
fn a_call_planned_again_does_not_count_what_its_session_dropped() {
    let g = counted_graph(1 << 20, 1 << 27, 1 << 10, false, false);
    let op = pagerank("full");
    let s = path(20_001);
    // A session keeps the raw copy of a small graph, built in `memory`.
    let build = |memory: &Memory, session: &mut Session| {
        let ask = request(PLENTY, raw_tier());
        let plan = planner::plan(&search(0, None, "out"), &s.graph(), &machine(), &ask).unwrap();
        execute(&plan, &s.lists(false), memory, session, &|_| {}, None).unwrap();
        session.raw_bytes().expect("the copy is built")
    };
    let copy = build(&Memory::unlimited(), &mut Session::new());
    let alone = planner::plan(&op, &g, &machine(), &Request::default()).unwrap();
    let (peak, own) = (alone.peak_bytes(), g.held + PROCESS_RESERVE);
    assert!(alone.threads().get() > 1);
    // The ledger has room for the call on all its threads, and not for the copy too.
    let root = process(peak + copy / 2, g.held);
    let mut session = Session::new();
    let inside = Arc::new(Budget::within(&root, u64::MAX, 0).unwrap());
    assert_eq!(build(&Memory::from(inside), &mut session), copy);
    assert_eq!(root.used(), own + copy);
    let ask = Request {
        held: vec![planner::Held {
            rep: Rep::Raw,
            bytes: copy,
            usable: true,
        }],
        ..Request::default()
    }
    .within(&root, g.held + copy);
    let first = planner::plan(&op, &g, &machine(), &ask).unwrap();
    assert!(first.fits() && first.drops(Rep::Raw), "{first}");
    assert_eq!(
        (first.threads(), first.peak_bytes()),
        (alone.threads(), peak)
    );
    // Another call takes what the copy gives back, and more.
    root.try_reserve("another call", MemoryKind::Anonymous, copy)
        .unwrap();
    let grant = first.admit(&root, &mut session).unwrap();
    let p = grant.plan();
    assert!(session.raw_bytes().is_none());
    assert!(p.threads() < first.threads() && !p.drops(Rep::Raw), "{p}");
    assert_eq!(beside(p), Vec::<&str>::new(), "{p}");
    assert_eq!(root.used(), copy + p.peak_bytes());
}

/// The representations a session keeps that `plan` counts beside its run.
fn beside(plan: &Plan) -> Vec<&'static str> {
    let kept = |h: &&planner::Holder| h.reclaimable && !h.elastic;
    let phase = plan.stages().last().into_iter();
    phase
        .flat_map(|s| s.holders.iter().filter(kept).map(|h| h.name))
        .collect()
}

/// What a kernel says it counted for a holder: nothing, little, or any count.
fn count() -> impl Strategy<Value = Option<u64>> {
    prop_oneof![
        Just(None),
        (0..4096_u64).prop_map(Some),
        (0..1_u64 << 44).prop_map(Some)
    ]
}

/// What a thread found of its call: its number, what went wrong, and for a call that was
/// refused the smallest budget its refusal names.
type Outcome = (usize, Result<(), String>, Option<Option<u64>>);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Calls admitted at once from several threads into one ledger (ADR 0031, "Promise
    /// 2"), on synthetic counts: each plans in what the ledger has left, at its default
    /// or at a budget it asks for, and is granted or refused before any work. The grants
    /// together stay within the ledger: every call that was granted then reserves all
    /// that its plan counts, at the same time as the others, and none is refused. A call
    /// that was refused names a smallest budget, at which it is admitted once the others
    /// have given their grants back. At the end the ledger holds what it held before.
    #[test]
    fn calls_admitted_at_once_are_never_granted_what_only_one_can_have(
        g in counts(),
        calls in prop::collection::vec((any::<prop::sample::Index>(), 0..5_u64), 2..7),
        share in 1..40_u64,
    ) {
        let ops = operations(g.nodes);
        let ask = |budget: Option<u64>, root: &Budget| Request {
            memory: budget.map(|b| (b, Origin::Argument)),
            ..Request::default()
        }
        .within(root, g.held);
        let plan = |op: &Call, request: &Request| planner::plan(op, &g, &machine(), request).unwrap();
        let unlimited = process(u64::MAX, g.held);
        let peaks: Vec<u64> = calls
            .iter()
            .map(|(pick, _)| plan(&ops[pick.index(ops.len())], &ask(None, &unlimited)).peak_bytes())
            .collect();
        // A ledger that holds from a tenth of the largest call to all of them.
        let all: u64 = peaks.iter().sum();
        let limit = (all / 10 * share / 4).max(PROCESS_RESERVE + g.held + 1);
        let root = process(limit, g.held);
        let baseline = root.used();
        let (start, hold) = (std::sync::Barrier::new(calls.len()), std::sync::Barrier::new(calls.len()));
        // A thread that panics between the barriers leaves the others waiting: each
        // returns what it found instead.
        let outcomes: Vec<Outcome> =
            std::thread::scope(|scope| {
                let threads: Vec<_> = calls
                    .iter()
                    .enumerate()
                    .map(|(i, (pick, part))| {
                        let (root, ops, peaks, start, hold) = (&root, &ops, &peaks, &start, &hold);
                        let (ask, plan) = (&ask, &plan);
                        scope.spawn(move || {
                            let op = &ops[pick.index(ops.len())];
                            // Its default, or a part of what it needs with all its threads.
                            let budget = (*part > 0).then(|| (peaks[i] / 4 * part).min(limit));
                            start.wait();
                            let admitted =
                                plan(op, &ask(budget, root)).admit(root, &mut Session::new());
                            let used = admitted.as_ref().map(|grant| {
                                let p = grant.plan();
                                let ledger = (p.peak_bytes() - p.reserve()).saturating_sub(g.held);
                                let run = grant.memory().reserve("its run", MemoryKind::Anonymous, ledger);
                                (p.fits() && p.peak_bytes() <= p.budget(), run)
                            });
                            hold.wait();
                            let found = match &used {
                                Ok((false, _)) => Err(format!("{}: granted a plan that does not fit", op.name())),
                                Ok((_, Err(e))) => Err(format!("{} was granted, then: {e}", op.name())),
                                _ if root.used() > root.limit() => Err("the ledger is past its limit".to_owned()),
                                _ => Ok(()),
                            };
                            drop(used);
                            let named = admitted
                                .err()
                                .map(|p| p.refusal().and_then(|r| r.shortfall.as_ref()?.smallest_budget_bytes));
                            (i, found, named)
                        })
                    })
                    .collect();
                threads.into_iter().map(|t| t.join().unwrap()).collect()
            });
        for (_, found, _) in &outcomes {
            prop_assert_eq!(found, &Ok(()));
        }
        let refused = outcomes.into_iter().filter_map(|(i, _, named)| Some((i, named?)));
        prop_assert_eq!(root.used(), baseline);
        for (i, named) in refused {
            let op = &ops[calls[i].0.index(ops.len())];
            // No budget is named for an operation that cannot run, or has no bound.
            let Some(smallest) = named else { continue };
            let grant = plan(op, &ask(Some(smallest), &root)).admit(&root, &mut Session::new());
            prop_assert!(grant.is_ok(), "{} at its smallest budget {smallest}", op.name());
            drop(grant);
            prop_assert_eq!(root.used(), baseline);
        }
    }

    /// The plan of a run with what it counted at its checkpoint, on synthetic counts,
    /// for the two operations made here, at budgets from below what the run holds until
    /// its checkpoint to above its peak, with a representation the session may keep, and
    /// whatever the kernel says it counted. It is the plan of the run as it runs. It is
    /// no less than what the run holds until its checkpoint, so no run is refused before
    /// any work that would have fitted. It counts nothing that the session dropped when
    /// the run was admitted, and drops nothing more. A plan goes to its checkpoint
    /// exactly when it is admitted with its peak above the budget or without a bound, and
    /// one without a bound keeps nothing beside the run. With counts within the entry's
    /// bounds, the plan of what the run counted is within the plan.
    #[test]
    fn the_plan_of_what_a_run_counted_is_between_what_it_held_and_its_plan(
        g in counts(),
        pick in 0..8_usize,
        part in 0..48_u64,
        (kept, spare) in (count(), count()),
        held in prop::option::of((0..3_usize, 1..1_u64 << 30, any::<bool>())),
    ) {
        use counting::{COUNTING, GATHERING, KEPT};

        let mut ops = COUNTING.variants(0);
        ops.extend(GATHERING.variants(0));
        let (op, bound) = (&ops[pick], pick < 4);
        let held: Vec<planner::Held> = held
            .into_iter()
            .map(|(rep, bytes, usable)| planner::Held { rep: Rep::ALL[rep], bytes, usable })
            .collect();
        let ask = |budget: u64| Request { held: held.clone(), ..request(budget, Force::default()) };
        let wide = planner::plan(op, &g, &machine(), &ask(u64::MAX)).unwrap();
        let (low, high) = (wide.counting_bytes() / 2, wide.peak_bytes());
        let budget = low.saturating_add((high - low).saturating_mul(part) / 32);
        let p = planner::plan(op, &g, &machine(), &ask(budget)).unwrap();
        let ahead = p.fits() && (p.peak_bytes() > p.budget() || !p.bounded());
        prop_assert_eq!(p.band() == planner::Band::Checkpoint, ahead, "{}", p);
        prop_assert_eq!(p.bounded(), bound);
        prop_assert!(bound || beside(&p).is_empty(), "{}", p);

        let said: Vec<(&str, u64)> = [(KEPT, kept), ("spare", spare)]
            .into_iter()
            .filter_map(|(name, bytes)| Some((name, bytes?)))
            .collect();
        let c = p.counted(&said);
        prop_assert_eq!(
            (c.threads(), c.regime(), c.tier(), c.window()),
            (p.threads(), p.regime(), p.tier(), p.window())
        );
        prop_assert_eq!(c.counting_bytes(), c.peak_bytes());
        prop_assert_eq!(c.bounded(), bound || kept.is_some());
        // A run under way drops nothing, and holds what it held when it was admitted.
        prop_assert_eq!(beside(&c), beside(&p), "{}\n{}", p, c);
        prop_assert!(Rep::ALL.iter().all(|&rep| !c.drops(rep)), "{}", c);
        prop_assert!(c.peak_bytes() >= p.counting_bytes(), "{}\n{}", p, c);
        // Within the bounds the entry declares.
        let (n, m) = (u64::from(g.nodes), g.entries);
        let within = kept.is_none_or(|k| k <= 8 * (n + m)) && spare.is_none_or(|s| s <= 64 * n);
        if bound && within {
            prop_assert!(c.peak_bytes() <= p.peak_bytes(), "{}\n{}", p, c);
        }
    }

    /// A call inside a ledger plans in the smaller of its budget and what the ledger
    /// leaves it; its default is the default of the system's figures now, so a later
    /// call is bounded by what is available when it starts, not when the process took its
    /// budget.
    #[test]
    fn a_call_inside_a_ledger_plans_in_what_the_ledger_and_the_system_leave(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        (limit, elsewhere, available) in (0..1_u64 << 40, 0..1_u64 << 40, 0..1_u64 << 40),
        asked in prop::option::of(0..1_u64 << 40),
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let total = 1 << 41;
        let figures = SystemMemory::new(total, available, None, None);
        let m = Machine { memory: Some(figures), ..machine() };
        let limit = limit.max(PROCESS_RESERVE + g.held + elsewhere);
        let root = process(limit, g.held);
        root.try_reserve("other calls", MemoryKind::Anonymous, elsewhere).unwrap();
        let request = Request {
            memory: asked.map(|b| (b, Origin::Argument)),
            ..Request::default()
        }
        .within(&root, g.held);
        prop_assert_eq!(request.elsewhere, elsewhere);
        let p = planner::plan(op, &g, &m, &request).unwrap();
        let room = limit.max(asked.unwrap_or(0)) - elsewhere;
        // Alone, its default is the system's.
        let alone = planner::plan(op, &g, &m, &Request::default()).unwrap();
        let budget = asked.unwrap_or_else(|| alone.budget());
        prop_assert_eq!(p.budget(), budget.min(room));
    }
}

// ---- Builds -------------------------------------------------------------------------

/// The input of a build of `rows` random rows of `nodes` identifiers, read in blocks of
/// `block` bytes, and its text.
fn build_input(rows: u64, nodes: u64, block: usize, directed: bool) -> (Vec<u8>, BuildInput) {
    build_keys(rows, nodes, block, directed, "")
}

/// [`build_input`] with each identifier after `prefix`: text identifiers when it is not
/// empty.
fn build_keys(
    rows: u64,
    nodes: u64,
    block: usize,
    directed: bool,
    prefix: &str,
) -> (Vec<u8>, BuildInput) {
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Sample};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::KeyKind;
    use everygraph_ingest::text::TextOptions;
    let mut state = rows ^ nodes;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % nodes
    };
    let text: Vec<u8> = (0..rows)
        .flat_map(|_| format!("{prefix}{} {prefix}{}\n", next(), next()).into_bytes())
        .collect();
    let reader =
        open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), block).unwrap();
    let sample = Sample::of(&reader).unwrap().unwrap();
    let graph = GraphOptions {
        directed,
        ..GraphOptions::default()
    };
    let mut options = BuildOptions::new(graph, threads(1));
    if !prefix.is_empty() {
        options.ids = options.ids.with_kind(KeyKind::Bytes);
    }
    let input = BuildInput {
        sample,
        options,
        python: "eg.read(\"e.txt\", ".to_owned(),
    };
    (text, input)
}

/// How a build ends, run as the command line runs it: planned, admitted into a process
/// ledger of its budget, and decided at its cut.
#[derive(Debug, PartialEq, Eq)]
enum Built {
    /// It completed, with the graph's bytes.
    Done(Vec<u8>),
    /// Refused before any work.
    Before,
    /// Refused at its cut.
    AtCut(Named),
    /// A reservation was refused before the cut, or after it before the transposition.
    Failed(String),
    /// A reservation was refused once the transposition had begun.
    Transposing(String),
}

/// What a refusal at the cut names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Named {
    /// The budget it names on the build's threads.
    needs: u64,
    /// Whether that budget is the exact smallest (`smallest_budget_bytes`).
    exact: bool,
    /// The budget it names on one thread, when it names one apart.
    one: Option<u64>,
}

/// The claim of a build, which notes when the transposition begins: it reserves the
/// out-adjacency it reads.
struct Noted {
    claim: Arc<Budget>,
    transposing: AtomicBool,
}

impl MemoryAccountant for Noted {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        if purpose == "out-adjacency" {
            self.transposing.store(true, Ordering::Relaxed);
        }
        self.claim.try_reserve(purpose, kind, bytes)
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        self.claim.release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.claim.available()
    }

    fn pages(&self) -> Pages {
        self.claim.pages()
    }

    fn trim_claim(&self, bytes: u64) {
        self.claim.trim_claim(bytes);
    }
}

/// The progress of a build that, once the build's claim is lowered at its cut, gives
/// all the process's ledger has left to another call: the build then has only the plan
/// of what it counted. At the cut it also calls `at_cut` with what was counted.
struct Rival<'a> {
    checkpoint: &'a planner::Checkpoint<'a>,
    root: &'a Arc<Budget>,
    at_cut: &'a (dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
    other: OnceLock<Budget>,
}

impl everygraph_ingest::build::Progress for Rival<'_> {
    fn checkpoint(
        &self,
        cut: &everygraph_ingest::build::Cut<'_>,
    ) -> Result<everygraph_ingest::build::MappedRows, InsufficientBudget> {
        (self.at_cut)(cut);
        let rows = self.checkpoint.checkpoint(cut)?;
        let left = self.root.available();
        let other = Budget::within(self.root, left, left).expect("what the ledger has left");
        assert!(self.other.set(other).is_ok(), "one cut");
        Ok(rows)
    }
}

/// The build of `text`, read in blocks of `block` bytes, as `input` on `cores` threads
/// within `budget` ([`Built`]).
fn gated(text: &[u8], block: usize, input: &BuildInput, cores: usize, budget: u64) -> Built {
    gated_with(text, block, input, cores, budget, &|_| {})
}

/// [`gated`], calling `at_cut` at the cut ([`Rival`]).
fn gated_with(
    text: &[u8],
    block: usize,
    input: &BuildInput,
    cores: usize,
    budget: u64,
    at_cut: &(dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
) -> Built {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::TextOptions;
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let plan = planner::build(input, &m, &request(budget, Force::default())).unwrap();
    if !plan.fits() {
        return Built::Before;
    }
    let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
    let (plan, claim) = plan.admit(&root).unwrap();
    let noted = Arc::new(Noted {
        claim,
        transposing: AtomicBool::new(false),
    });
    let memory = Memory::new(noted.clone());
    let reader = open_with_chunk(MemorySource::new(text), &TextOptions::default(), block);
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
    let rival = Rival {
        checkpoint: &checkpoint,
        root: &root,
        at_cut,
        other: OnceLock::new(),
    };
    let built = par::with_threads(threads(cores), || {
        let sink = MemorySource::new(Vec::new());
        build(
            &reader.unwrap(),
            plan.options(),
            &memory,
            &MemoryScratch,
            sink,
            &rival,
        )
        .and_then(|unfinished| unfinished.commit(Provenance::default()))
        .map(|(sink, _)| sink.into_inner())
    })
    .unwrap();
    match (built, checkpoint.refusal()) {
        (Ok(bytes), None) => Built::Done(bytes),
        (Err(_), Some(refusal)) => {
            let doc = json(&refusal.to_json());
            check_schema("error:1", &doc);
            assert_eq!(doc["when"], "checkpoint");
            let needs = doc["needs_bytes"].as_u64().unwrap();
            let exact = !doc["smallest_budget_bytes"].is_null();
            if exact {
                assert_eq!(doc["smallest_budget_bytes"], needs);
            }
            let ways = &refusal.ways_forward;
            let one = (ways.len() == 2).then(|| ways[0].needs_bytes.unwrap());
            Built::AtCut(Named { needs, exact, one })
        }
        (Err(e), None) if noted.transposing.load(Ordering::Relaxed) => {
            Built::Transposing(e.to_string())
        }
        (Err(e), None) => Built::Failed(e.to_string()),
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    }
}

/// Cases of the build properties: a few on every pull request, more where
/// `PROPTEST_CASES` says.
fn build_cases(default: u32) -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// A build is planned through the holders its own rules declare, stage by stage, each
    /// with the reserve of the build's threads, on the threads asked, and with the rows
    /// it maps only where it fits with them; it is refused, before any work, exactly when
    /// a stage at its least, with no rows mapped, does not fit. The refusal names
    /// the least of the whole build on one
    /// thread, with `--threads 1` where the build would take more, and the least on all
    /// its threads when the two round apart (P-14); the plan of each way fits. The holders
    /// of no bound give the plan none, so the refusal names no smallest budget.
    #[test]
    fn a_build_is_planned_through_its_own_holders(
        rows in 1_u64..20_000,
        nodes in 1_u64..50_000,
        block in 4_096_usize..65_536,
        directed: bool,
        cores in 1_usize..17,
        budget in 0_u64..(256 << 20),
    ) {
        use everygraph_ingest::build::needs;
        let (_, input) = build_input(rows, nodes, block, directed);
        let m = Machine { cores: threads(cores), ..machine() };
        let plan = planner::build(&input, &m, &request(budget, Force::default())).unwrap();
        prop_assert_eq!(plan.threads().get(), cores);
        // A stage's bytes: its holders, each at its least (the test's machine rounds no
        // pages), and the reserve of the threads beside them.
        let peak = |declared: &everygraph_ingest::build::BuildNeeds| {
            declared.stages.iter().map(|s| {
                let held: u64 = s.needs.iter().map(|n| n.least).sum();
                held + reserve(cores, 0, held)
            }).max().unwrap()
        };
        let kept = needs(&input.sample, plan.options(), everygraph_core::ledger_within(budget, cores, 0));
        let given_back = needs(&input.sample, plan.options(), 0);
        prop_assert_eq!(plan.fits(), peak(&given_back) <= budget);
        let declared = if peak(&kept) <= budget { kept } else { given_back };
        let names: Vec<&str> = plan.stages().iter().map(|s| s.name).collect();
        prop_assert_eq!(names, vec!["identifiers", "counting", "filling", "writing"]);
        for (stage, need) in plan.stages().iter().zip(&declared.stages) {
            let (outside, ledger) = stage.holders.split_last().unwrap();
            prop_assert_eq!(outside.name, "memory outside the ledger");
            let kept: Vec<_> = need.needs.iter().filter(|n| n.most != Some(0)).collect();
            prop_assert_eq!(ledger.len(), kept.len());
            for (h, n) in ledger.iter().zip(kept) {
                prop_assert_eq!((h.name, h.least, h.most, h.elastic), (n.name, n.least, n.most, n.elastic));
            }
            let planned: u64 = ledger.iter().map(planner::Holder::planned).sum();
            prop_assert_eq!(stage.bytes, planned + reserve(cores, 0, planned));
        }
        prop_assert!(!plan.bounded());
        let least = plan.peak_bytes();
        if !plan.fits() {
            let refusal = plan.refusal().unwrap();
            let doc = json(&refusal.to_json());
            check_schema("error:1", &doc);
            prop_assert_eq!(&doc["smallest_budget_bytes"], &Value::Null);
            // The least at its own budget, where the rows it maps once may be kept.
            let all = doc["needs_bytes"].as_u64().unwrap();
            prop_assert!(all >= least);
            let alone = Machine { cores: threads(1), ..m };
            let one = planner::build(&input, &alone, &request(0, Force::default())).unwrap();
            let one = json(&one.refusal().unwrap().to_json())["needs_bytes"].as_u64().unwrap();
            let ways = &refusal.ways_forward;
            let apart = cores > 1 && (one <= budget || planner::typed(one) != planner::typed(all));
            prop_assert_eq!(ways.len(), if apart { 2 } else { 1 }, "{:?}", ways);
            let on = |w: &planner::Way, cores| {
                let budget = w.needs_bytes.unwrap().max(budget);
                let m = Machine { cores: threads(cores), ..m };
                planner::build(&input, &m, &request(budget, Force::default())).unwrap()
            };
            if apart {
                let way = &ways[0];
                prop_assert_eq!(way.needs_bytes, Some(one));
                prop_assert!(way.command.ends_with("--threads 1"), "{}", way.command);
                prop_assert!(way.python.ends_with("threads=1)"), "{}", way.python);
                prop_assert!(on(way, 1).fits());
            }
            let way = ways.last().unwrap();
            prop_assert_eq!(way.needs_bytes, Some(all));
            prop_assert!(way.python.starts_with("eg.read(\"e.txt\", memory="), "{}", way.python);
            prop_assert!(on(way, cores).fits());
        }
    }
}

/// D27, refined: a build whose stages after its cut do not fit at the least its sample
/// allows is refused before any work, also where what it holds until its cut fits, since
/// its cut would refuse it with all its input read. From that least on it is admitted, and
/// holds its budget until its cut decides it: the budget is its peak's value and high
/// end (P-7, as a call admitted to its checkpoint).
#[test]
fn a_build_its_cut_would_refuse_is_refused_before_any_work() {
    // One block, whose index and spill buffers after the cut pass what the counting
    // holds before it.
    let (_, input) = build_input(100_000, 300_000, 4 << 20, false);
    let least = admitted_least(&input, 1);
    let m = Machine {
        cores: threads(1),
        ..machine()
    };
    let at = |budget| planner::build(&input, &m, &request(budget, Force::default())).unwrap();
    let below = at(least - 1);
    let to_cut = below.stages()[..2].iter().map(|s| s.bytes).max().unwrap();
    assert!(
        to_cut < least - 1,
        "what it holds until its cut fits: {to_cut} of {least}"
    );
    let refusal = json(&below.refusal().unwrap().to_json());
    assert!(refusal.get("when").is_none(), "{refusal}");
    assert_eq!(refusal["needs_bytes"], least);
    let plan = at(least);
    assert!(plan.fits());
    let [peak, ..] = plan.estimates();
    assert_eq!((peak.value, peak.high), (least, least));
    assert!(peak.low <= least);
}

/// The smallest budget a build of `input` on `cores` threads is admitted in.
fn admitted_least(input: &BuildInput, cores: usize) -> u64 {
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let admits = |b| {
        planner::build(input, &m, &request(b, Force::default()))
            .unwrap()
            .fits()
    };
    let mut admitted = 0_u64;
    let mut step = 1 << 32;
    while step > 0 {
        if !admits(admitted + step - 1) {
            admitted += step;
        }
        step /= 2;
    }
    admitted
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(build_cases(24)))]

    /// A build admitted before any work is decided at its cut (P-22): there it completes,
    /// or it is refused with `when: "checkpoint"` and a smallest budget S, the same at every
    /// budget below S that reaches the cut. At S and at any larger budget it completes,
    /// with the bytes of a build with no limit, in the plan of what it counted once another
    /// call holds the rest of the process's ledger; the least it names on one thread
    /// completes on one thread. At the cut, the plan of what was counted fits exactly the
    /// budgets from S on: none below, every one above, also where the rows the counting
    /// pass keeps mapped are kept at one budget and not at a smaller one (the larger
    /// inputs). Below the smallest budget that reaches the cut it is refused before any
    /// work, but where the sample has fewer identifiers than the input (several blocks, or
    /// text identifiers whose dictionary the sample gives at its least), or in the
    /// dictionary, a reservation before the cut may still be refused. With an
    /// in-adjacency to follow, whose transposition makes a cut of its own, the refusal
    /// names the least the out-adjacency needs and does not call it exact; at that least
    /// the build gets past the first cut, and may fail only once the transposition has
    /// begun.
    #[test]
    fn a_build_is_decided_at_its_cut_with_the_exact_smallest_budget(
        rows in prop_oneof![3 => 1_u64..20_000, 1 => 40_000_u64..300_000],
        nodes in 1_u64..300_000,
        block in prop_oneof![3 => 4_096_usize..65_536, 1 => 65_536_usize..(4 << 20)],
        (directed, in_adjacency) in (any::<bool>(), any::<bool>()),
        text_keys: bool,
        cores in 1_usize..9,
        (between, above) in (0_u64..1_000, 0_u64..(4 << 20)),
    ) {
        use everygraph_ingest::build::{Silent, build};
        use everygraph_ingest::hooks::open_with_chunk;
        use everygraph_ingest::ids::MemoryScratch;
        use everygraph_ingest::text::TextOptions;
        let (text, mut input) = build_keys(rows, nodes, block, directed, if text_keys { "n" } else { "" });
        input.options.in_adjacency = in_adjacency;
        let follows = directed && in_adjacency;
        let m = Machine { cores: threads(cores), ..machine() };
        let admitted = admitted_least(&input, cores);
        prop_assert_eq!(gated(&text, block, &input, cores, admitted - 1), Built::Before);
        let undercounted = input.sample.blocks > 1 || text_keys;
        let mut reach = admitted;
        // What the plan of what was counted says at the cut, budget by budget.
        let swept: Mutex<Vec<(u64, bool)>> = Mutex::new(Vec::new());
        let named = loop {
            let sweep = |cut: &everygraph_ingest::build::Cut<'_>| {
                let plan = planner::build(&input, &m, &request(reach, Force::default())).unwrap();
                let at = |b: u64| {
                    let plan = planner::build(&input, &m, &request(b, Force::default())).unwrap();
                    plan.counted(cut).fits()
                };
                let s = plan.counted(cut).refusal().map_or(reach, |r| {
                    r.shortfall.as_ref().unwrap().needs_bytes
                });
                let mut points: Vec<u64> = (0..=128).map(|i| reach + (s + (4 << 20) - reach) * i / 128).collect();
                points.extend([s - 1, s, s + 1]);
                points.retain(|&b| b >= reach);
                *swept.lock().unwrap() = points.into_iter().map(|b| (b, at(b))).collect();
            };
            match gated_with(&text, block, &input, cores, reach, &sweep) {
                Built::AtCut(named) => break Some(named),
                Built::Done(..) => break None,
                // Past the first cut, in the transposition, whose own cut is not planned.
                Built::Transposing(..) if follows => break None,
                Built::Transposing(e) => prop_assert!(false, "transposed without an in-adjacency: {}", e),
                Built::Failed(e) => {
                    let dictionary = e.contains("id dictionary");
                    prop_assert!(undercounted || dictionary, "refused before the cut at {}: {}", reach, e);
                    reach += 1 << 16;
                }
                Built::Before => prop_assert!(false, "{} admitted, then not", reach),
            }
        };
        let least = named.map_or(reach, |n| n.needs);
        // The plan of what was counted fits from S on, and nowhere below that the build
        // reaches its cut.
        for &(b, fits) in swept.lock().unwrap().iter() {
            prop_assert_eq!(fits, b >= least, "at {} the counted plan fits: {}; S = {}", b, fits, least);
        }
        if follows {
            // The out-adjacency's least, not called exact; the transposition's own cut is
            // not planned yet, and may still be refused once it has begun.
            prop_assert!(named.is_none_or(|n| !n.exact), "{:?}", named);
            let at = gated(&text, block, &input, cores, least);
            prop_assert!(matches!(at, Built::Done(..) | Built::Transposing(..)), "at {}: {:?}", least, at);
            return Ok(());
        }
        prop_assert!(named.is_none_or(|n| n.exact), "{:?}", named);
        let bytes = match gated(&text, block, &input, cores, least) {
            Built::Done(bytes) => bytes,
            other => return Err(TestCaseError::fail(format!("at {least}: {other:?}"))),
        };
        let reader = open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), block);
        let options = *planner::build(&input, &m, &request(least, Force::default())).unwrap().options();
        let unlimited = par::with_threads(threads(cores), || {
            build(&reader.unwrap(), &options, &Memory::unlimited(), &MemoryScratch, MemorySource::new(Vec::new()), &Silent)
                .and_then(|u| u.commit(Provenance::default()))
                .map(|(sink, _)| sink.into_inner())
        }).unwrap().unwrap();
        prop_assert!(bytes == unlimited, "the graph differs from the one built with no limit");
        let larger = gated(&text, block, &input, cores, least + above);
        prop_assert!(matches!(larger, Built::Done(..)), "at {} + {}: {:?}", least, above, larger);
        if let Some(named) = named {
            // The same S; the least on one thread rests on the dictionary's working set,
            // which follows the budget.
            for b in [least - 1, reach + (least - reach) * between / 1_000] {
                let at = gated(&text, block, &input, cores, b);
                prop_assert!(matches!(at, Built::AtCut(n) if n.needs == least && n.exact), "at {}: {:?}", b, at);
            }
            if let Some(one) = named.one {
                let alone = gated(&text, block, &input, 1, one);
                prop_assert!(matches!(alone, Built::Done(..)), "1 thread at {}: {:?}", one, alone);
            }
        }
    }
}

/// A budget above the machine is a usage error (P-16); where the system reports no
/// memory figure the default is the least the build needs.
#[test]
fn a_build_takes_the_budget_the_machine_allows() {
    let (_, input) = build_input(1_000, 100, 4_096, false);
    let mut m = machine();
    let default = planner::build(&input, &m, &Request::default()).unwrap();
    assert!(default.fits());
    assert_eq!(default.budget(), default.peak_bytes());
    m.memory = Some(SystemMemory::new(1 << 30, 1 << 29, None, None));
    let refused = planner::build(&input, &m, &request(2 << 30, Force::default())).unwrap_err();
    assert_eq!(refused.error, "UsageError");
    check_schema("error:1", &json(&refused.to_json()));
    let default = planner::build(&input, &m, &Request::default()).unwrap();
    assert_eq!(default.budget(), m.memory.unwrap().default_budget(16));
}

/// A build is admitted by one reservation of its budget, less the process's part of the
/// reserve, from the process's ledger; another build that the ledger cannot hold is
/// planned again in what is left, and runs on that plan or is refused before any work.
/// At its cut the claim is lowered to the plan of what the build counted, and the
/// ledger has the rest for other calls. A build that ran gives the ledger back all it
/// held, and makes the graph it makes with no limit.
#[test]
fn a_build_is_admitted_in_one_reservation_and_gives_it_back() {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::{TextOptions, TextReader};
    let (text, mut input) = build_input(20_000, 5_000, 16_384, true);
    // Without the in-adjacency, whose transposition takes what the budget leaves.
    input.options.in_adjacency = false;
    let m = machine();
    let root = planner::process_ledger(512 << 20, Pages::HEAP).unwrap();
    let plan = planner::build(&input, &m, &request(384 << 20, Force::default())).unwrap();
    let (admitted, budget) = plan.admit(&root).unwrap();
    assert_eq!(root.used(), 384 << 20);
    // Another build: what is left is less than its budget.
    let (second, small) = plan.admit(&root).unwrap();
    assert!(second.budget() < plan.budget() && second.fits());
    assert_eq!(root.used(), (384 << 20) + second.budget() - PROCESS_RESERVE);
    drop(small);
    let tight = planner::process_ledger(48 << 20, Pages::HEAP).unwrap();
    let busy = Budget::within(&tight, 1 << 30, (47 << 20) - PROCESS_RESERVE).unwrap();
    let within = planner::build(&input, &m, &request(48 << 20, Force::default())).unwrap();
    assert!(within.admit(&tight).unwrap_err().refusal().is_some());
    drop(busy);
    let made = |memory: &Memory, progress: &dyn everygraph_ingest::build::Progress| {
        let reader = TextReader::open(MemorySource::new(&text[..]), &TextOptions::default());
        let sink = MemorySource::new(Vec::new());
        let unfinished = build(
            &reader.unwrap(),
            admitted.options(),
            memory,
            &MemoryScratch,
            sink,
            progress,
        )
        .unwrap();
        unfinished
            .commit(Provenance::default())
            .unwrap()
            .0
            .into_inner()
    };
    let memory = Memory::from(Arc::clone(&budget));
    let within = {
        let checkpoint = planner::Checkpoint::new(&admitted, &memory, &Silent);
        let within = made(&memory, &checkpoint);
        let counted = checkpoint.counted().expect("the build reached its cut");
        assert!(counted.fits() && counted.ahead_bytes() < admitted.budget());
        assert_eq!(root.used(), counted.ahead_bytes());
        within
    };
    drop((memory, budget));
    assert_eq!(root.used(), PROCESS_RESERVE);
    assert_eq!(within, made(&Memory::unlimited(), &Silent));
}

/// A build of one block, whose sample is its whole input, completes in a budget of
/// exactly the least its cut names, on one thread and on several, and is refused one byte
/// below it (P-22): the plan of what it counted holds the spill buffers the cut reserves.
/// Where that least is the cut's own, the build fails one byte below it without its
/// checkpoint too. The first input is the reviewer's of #689: 250,000 rows
/// `i i+1000000`, 500,000 nodes.
#[test]
fn a_single_block_build_completes_at_its_least_and_no_lower() {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    let wide: Vec<u8> = (0..250_000_u64)
        .flat_map(|i| format!("{i} {}\n", i + 1_000_000).into_bytes())
        .collect();
    let block = 1 << 22;
    let (random, directed) = build_input(20_000, 5_000, block, true);
    let cases = [(wide, false), (random, directed.options.graph.directed)];
    for (text, directed) in cases {
        let reader = everygraph_ingest::hooks::open_with_chunk(
            MemorySource::new(&text[..]),
            &everygraph_ingest::text::TextOptions::default(),
            block,
        )
        .unwrap();
        let sample = everygraph_ingest::build::Sample::of(&reader)
            .unwrap()
            .unwrap();
        assert_eq!(sample.blocks, 1);
        let graph = everygraph_ingest::build::GraphOptions {
            directed,
            ..everygraph_ingest::build::GraphOptions::default()
        };
        for cores in [1, 8] {
            let mut options = everygraph_ingest::build::BuildOptions::new(graph, threads(cores));
            options.in_adjacency = false;
            let input = BuildInput {
                sample,
                options,
                python: String::new(),
            };
            let m = Machine {
                cores: threads(cores),
                ..machine()
            };
            let admits = |b| planner::build(&input, &m, &request(b, Force::default())).unwrap();
            let mut reach = 0_u64;
            let mut step = 1 << 32;
            while step > 0 {
                if !admits(reach + step - 1).fits() {
                    reach += step;
                }
                step /= 2;
            }
            let named = match gated(&text, block, &input, cores, reach) {
                Built::AtCut(named) => Some(named),
                Built::Done(..) => None,
                other => panic!("{cores} threads at {reach}: {other:?}"),
            };
            let least = match named {
                Some(named) => named.needs,
                None => reach,
            };
            let at = gated(&text, block, &input, cores, least);
            assert!(
                matches!(at, Built::Done(..)),
                "{cores} threads: {least}: {at:?}"
            );
            let below = gated(&text, block, &input, cores, least - 1);
            if least > reach {
                assert!(
                    matches!(below, Built::AtCut(n) if n.needs == least && n.exact),
                    "{cores} threads: {below:?}"
                );
                let ledger = everygraph_core::ledger_within(least - 1, cores, 0);
                let memory = Memory::from(Arc::new(Budget::new(ledger)));
                let sink = MemorySource::new(Vec::new());
                let options = *admits(least).options();
                let plain = par::with_threads(threads(cores), || {
                    build(&reader, &options, &memory, &MemoryScratch, sink, &Silent).map(|_| ())
                })
                .unwrap();
                assert!(plain.is_err(), "{cores} threads, {directed}: {}", least - 1);
            } else {
                assert_eq!(below, Built::Before, "{cores} threads");
            }
        }
    }
}

/// A build of `input` on `cores` threads, from the smallest budget it is admitted in up
/// to the first that reaches its cut: what its refusal there names, and that budget.
fn first_cut(text: &[u8], block: usize, input: &BuildInput, cores: usize) -> (Option<Named>, u64) {
    let mut reach = admitted_least(input, cores);
    loop {
        match gated(text, block, input, cores, reach) {
            Built::AtCut(named) => return (Some(named), reach),
            Built::Done(..) | Built::Transposing(..) => return (None, reach),
            Built::Failed(..) => reach += 1 << 16,
            Built::Before => panic!("{reach} admitted, then not"),
        }
    }
}

/// Builds complete at every budget from their smallest, where a rule of the cut binds:
/// - a larger budget never refuses what a smaller one completes: the rows the counting
///   pass keeps mapped are kept past the cut only where the plan fits with them (text
///   identifiers, directed, 4 threads, from 35,806,374 up; integers on 8 threads, from
///   the least they reach their cut in up to past `--memory 51MB`);
/// - the budget named on one thread completes on one thread: the dictionary's working
///   set at the cut is the room it was built in (text identifiers on 4 threads);
/// - past its cut a build has room for the largest round it loads from its spill files,
///   while another call holds what the cut gave back (200,000 rows on one thread, from
///   its smallest budget to 32 MiB above it).
#[test]
fn builds_complete_at_every_budget_from_their_least() {
    let done = |text: &[u8], block, input: &BuildInput, cores, budget| {
        let at = gated(text, block, input, cores, budget);
        assert!(
            matches!(at, Built::Done(..)),
            "{cores} threads at {budget}: {at:?}"
        );
    };
    let block = 2_860_849;
    let (text, mut input) = build_keys(165_279, 263_232, block, true, "n");
    input.options.in_adjacency = false;
    for budget in [35_806_374, 35_830_000, 36_500_000, 37_131_188, 37_131_189] {
        done(&text, block, &input, 4, budget);
    }
    let block = 1 << 20;
    let (text, input) = build_keys(270_000, 540_000, block, false, "");
    let (named, reach) = first_cut(&text, block, &input, 8);
    let least = named.map_or(reach, |n| n.needs);
    for budget in [
        least,
        least + 1,
        51_000_000,
        51_500_000,
        52_905_148,
        53_000_000,
    ] {
        if budget >= least {
            done(&text, block, &input, 8, budget);
        }
    }

    let block = 4096;
    let (text, input) = build_keys(40_000, 16_133, block, false, "n");
    let (named, _) = first_cut(&text, block, &input, 4);
    let one = named.and_then(|n| n.one).expect("a least on one thread");
    done(&text, block, &input, 1, one);

    // Text identifiers on one thread (a seed of the first round of #704).
    let block = 4096;
    let (text, input) = build_keys(12_538, 23_449, block, false, "n");
    let (named, reach) = first_cut(&text, block, &input, 1);
    done(&text, block, &input, 1, named.map_or(reach, |n| n.needs));

    let block = 1 << 20;
    let (text, input) = build_keys(200_000, 50_000, block, false, "");
    let (named, reach) = first_cut(&text, block, &input, 1);
    let least = named.map_or(reach, |n| n.needs);
    for mib in [0, 2, 4, 6, 8, 10, 12, 16, 24, 32] {
        done(&text, block, &input, 1, least + (mib << 20));
    }
}

/// A directed build with its in-adjacency, the default, refused at its out-adjacency's
/// cut names the least that the out-adjacency needs and does not call it the smallest
/// budget: the transposition makes a cut of its own once the out-adjacency is written,
/// and may fail at that budget in its spill buffers. At that least the build gets past
/// the first cut. Its input, text identifiers in several blocks, is one whose cut
/// refuses what was admitted.
#[test]
fn a_build_with_its_in_adjacency_names_no_exact_smallest_budget_at_its_first_cut() {
    let block = 4096;
    let (text, input) = build_keys(2000, 8000, block, true, "n");
    assert!(input.options.in_adjacency);
    let (named, _) = first_cut(&text, block, &input, 4);
    let named = named.expect("refused at its cut");
    assert!(!named.exact, "{named:?}");
    let at = gated(&text, block, &input, 4, named.needs);
    assert!(
        matches!(at, Built::Done(..) | Built::Transposing(..)),
        "at {}: {at:?}",
        named.needs
    );
}
