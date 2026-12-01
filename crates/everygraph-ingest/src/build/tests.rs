// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The build against the oracle's projection, on every graph of the CI corpus under
//! every option, with integer and text identifiers; the same bytes at any thread count
//! and any budget, in memory and with spills; an input that changes between passes,
//! refusals and write failures that leave no graph behind.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use everygraph_core::{
    Budget, ByteSink, ByteSource, Memory, MemoryKind, MemorySource, NodeId, ReadError, Reservation,
    WriteError,
};
use everygraph_format::adjacency::{Adjacency, AdjacencyEvents, AdjacencyIndex};
use everygraph_format::container::{
    Container, GraphIdentity, Provenance, ResultKey, Writer, compact,
};
use everygraph_format::verify::{Depth, verify};
use everygraph_oracle::corpus::{Tier, specs};
use everygraph_oracle::generators::generate;
use everygraph_oracle::graph::{self as oracle_graph, Graph};
use everygraph_oracle::projection::Projection;

use super::*;
use crate::ids::{KeyKind, MemoryScratch, OwnedKey};
use crate::text::{Delimiter, Header, IdType, TextOptions};

pub(super) const SMALL: Tuning = Tuning {
    segment_bits: 12,
    bucket_nodes: 5,
    spill_batch: 7,
    resident_items: u64::MAX,
    cache_rows: false,
    transpose_block: 16,
};

/// [`SMALL`], holding at most 40 items in memory: every graph with more spills.
pub(super) const SPILLING: Tuning = Tuning {
    resident_items: 40,
    ..SMALL
};

fn text_of(g: &Graph) -> Vec<u8> {
    let mut text = Vec::new();
    for (u, v) in g.src.iter().zip(&g.dst) {
        text.extend_from_slice(format!("{u}\t{v}\n").as_bytes());
    }
    text
}

/// How one test build runs.
#[derive(Clone, Copy)]
struct Run<'t> {
    graph: GraphOptions,
    ids: IdType,
    budget: u64,
    chunk: usize,
    tuning: &'t Tuning,
    threads: usize,
    in_adjacency: bool,
}

impl Run<'static> {
    fn new(graph: GraphOptions) -> Self {
        Self {
            graph,
            ids: IdType::Integer,
            budget: 1 << 30,
            chunk: 64,
            tuning: &TUNING,
            threads: 8,
            in_adjacency: true,
        }
    }
}

impl Run<'_> {
    fn text_options(&self) -> TextOptions {
        TextOptions {
            delimiter: Delimiter::Byte(b'\t'),
            header: Header::Absent,
            ids: self.ids,
            ..TextOptions::default()
        }
    }

    /// Builds from `source` into `sink`, and commits.
    fn build_into<S: ByteSource + Sync, K: ByteSink + Sync>(
        &self,
        source: S,
        sink: K,
        progress: &dyn Progress,
    ) -> Result<(K, Report), BuildError> {
        let reader = TextReader::open_with_chunk(source, &self.text_options(), self.chunk).unwrap();
        let memory = Memory::from(Arc::new(Budget::new(self.budget)));
        let mut options = BuildOptions::new(self.graph, NonZeroUsize::new(self.threads).unwrap());
        options.in_adjacency = self.in_adjacency;
        if self.ids == IdType::String {
            // Text that looks like integers is kept as text, as `--ids string` does.
            options.ids = options.ids.with_kind(KeyKind::Bytes);
        }
        let unfinished = build_tuned(
            &reader,
            &options,
            &memory,
            &MemoryScratch,
            sink,
            progress,
            self.tuning,
        )?;
        unfinished.commit(Provenance {
            engine: "everygraph test".into(),
            ..Provenance::default()
        })
    }

    /// The bytes of the graph built from `text`, and its report.
    fn bytes(&self, text: &[u8]) -> Result<(Vec<u8>, Report), BuildError> {
        let (sink, report) = self.build_into(
            MemorySource::new(text),
            MemorySource::new(Vec::new()),
            &Silent,
        )?;
        Ok((sink.into_inner(), report))
    }
}

/// A graph read back: each node's key as text, and its list of (neighbour, stored
/// events) in the out-adjacency and, when the file holds one, in the in-adjacency.
pub(super) struct Stored {
    pub(super) keys: Vec<String>,
    pub(super) lists: Vec<Vec<(u32, u64)>>,
    pub(super) in_lists: Option<Vec<Vec<(u32, u64)>>>,
    events_section: bool,
    pub(super) parameters: BTreeMap<String, String>,
}

/// The lists of adjacency `names`, with each entry's stored events; `None` when the
/// file does not hold it.
fn lists_of(file: &Container<MemorySource<&[u8]>>, names: Names) -> Option<Vec<Vec<(u32, u64)>>> {
    let section = |name: &str| file.section(name).unwrap().as_slice().unwrap().to_vec();
    file.get(names.index)?;
    let index = AdjacencyIndex::parse(&section(names.index)).unwrap();
    let data = section(names.data);
    let adjacency = Adjacency::new(&index, &data).unwrap();
    let events = index.has_events().then(|| section(names.events));
    assert_eq!(events.is_some(), file.get(names.events).is_some());
    let multiplicities: Vec<u64> = match &events {
        Some(bytes) => AdjacencyEvents::parse(bytes, &index)
            .unwrap()
            .multiplicities()
            .unwrap()
            .collect(),
        None => vec![1; usize::try_from(index.entries()).unwrap()],
    };
    let (mut buf, mut held) = (
        Vec::new(),
        Reservation::empty(&Memory::unlimited(), "list", MemoryKind::Anonymous),
    );
    let mut entries = multiplicities.into_iter();
    let lists = (0..index.nodes())
        .map(|v| {
            let list = adjacency
                .neighbors(NodeId::new(v), &mut buf, &mut held)
                .unwrap();
            list.iter().map(|&t| (t, entries.next().unwrap())).collect()
        })
        .collect();
    Some(lists)
}

pub(super) fn read_back(bytes: &[u8]) -> Stored {
    let checked = check(MemorySource::new(bytes), &Memory::unlimited(), &Silent).unwrap();
    let file = Container::open(MemorySource::new(bytes)).unwrap();
    let lists = lists_of(&file, OUT).unwrap();
    let in_lists = lists_of(&file, transpose::IN);
    let events_section = file.get(OUT_EVENTS).is_some();
    assert_eq!(checked.events.is_some(), events_section);
    assert_eq!(checked.in_adjacency, in_lists.is_some());
    let budget = Budget::unlimited();
    let dictionary = Dictionary::open(&budget, |name| file.section(name).ok()).unwrap();
    let keys = (0..checked.nodes)
        .map(|v| match dictionary.key(NodeId::new(v)).unwrap() {
            OwnedKey::UInt(k) => k.to_string(),
            OwnedKey::Text(k) => k,
            other => panic!("keys come back as {other:?}"),
        })
        .collect();
    let parameters = file.provenance(OUT_DATA).unwrap().unwrap().parameters;
    Stored {
        keys,
        lists,
        in_lists,
        events_section,
        parameters,
    }
}

/// The transpose of `lists`: entry `(v, m)` of the list of `u` becomes `(u, m)` in the
/// list of `v`.
pub(super) fn transposed(lists: &[Vec<(u32, u64)>]) -> Vec<Vec<(u32, u64)>> {
    let mut out = vec![Vec::new(); lists.len()];
    for (u, list) in lists.iter().enumerate() {
        for &(v, m) in list {
            out[usize::try_from(v).unwrap()].push((u32::try_from(u).unwrap(), m));
        }
    }
    out
}

fn oracle_semantics(graph: GraphOptions) -> oracle_graph::Semantics {
    oracle_graph::Semantics {
        self_loops: match graph.self_loops {
            SelfLoops::Drop => oracle_graph::SelfLoops::Drop,
            SelfLoops::Keep => oracle_graph::SelfLoops::Keep,
        },
        duplicates: match graph.duplicates {
            Duplicates::Events => oracle_graph::Duplicates::Events,
            Duplicates::Collapse => oracle_graph::Duplicates::Collapse,
            Duplicates::Sum => oracle_graph::Duplicates::Sum,
        },
    }
}

/// Graph order: sorted integers, or text in the order the rows first name it.
fn graph_order(g: &Graph, ids: IdType) -> Vec<String> {
    let mut seen = Vec::new();
    for (&u, &v) in g.src.iter().zip(&g.dst) {
        seen.extend([u, v]);
    }
    if ids == IdType::String {
        let mut known = std::collections::HashSet::new();
        seen.retain(|v| known.insert(*v));
    } else {
        seen.sort_unstable();
        seen.dedup();
    }
    seen.iter().map(u32::to_string).collect()
}

/// Builds `g` and compares the stored graph and the report with the oracle's
/// projection of the same rows.
fn compare_with_oracle(g: &Graph, run: &Run<'_>) {
    let graph = run.graph;
    let mut g = g.clone();
    g.semantics = oracle_semantics(graph);
    let projection = Projection::new(&g);
    let (bytes, report) = run
        .bytes(&text_of(&g))
        .unwrap_or_else(|e| panic!("{}: {e}", g.name));
    // The file passes the deep check of `everygraph verify`.
    let verified = everygraph_format::verify::verify(
        &MemorySource::new(&bytes[..]),
        everygraph_format::verify::Depth::Deep,
        &Memory::unlimited(),
    )
    .unwrap();
    assert!(
        verified.problems.is_empty(),
        "{}: {:?}",
        g.name,
        verified.problems
    );
    let stored = read_back(&bytes);
    assert_eq!(stored.keys, graph_order(&g, run.ids), "{}", g.name);

    let events = graph.duplicates == Duplicates::Events;
    let id_of: BTreeMap<&str, u32> = (0..).zip(&stored.keys).map(|(i, k)| (&**k, i)).collect();
    let mut oracle_lists = Vec::with_capacity(stored.keys.len());
    for (id, key) in stored.keys.iter().enumerate() {
        let v: usize = key.parse().unwrap();
        let mut expected: Vec<(String, u64)> = projection
            .out
            .range(v)
            .map(|e| {
                let m = if events {
                    projection.out.multiplicity[e]
                } else {
                    1
                };
                (projection.out.targets[e].to_string(), m)
            })
            .collect();
        if graph.self_loops == SelfLoops::Keep && projection.loops[v] > 0 {
            let m = if events { projection.loops[v] } else { 1 };
            expected.push((key.clone(), m));
        }
        expected.sort_unstable();
        let mut got: Vec<(String, u64)> = stored.lists[id]
            .iter()
            .map(|&(t, m)| (stored.keys[usize::try_from(t).unwrap()].clone(), m))
            .collect();
        // Lists are in increasing internal id; compare them as sets of keys.
        assert!(stored.lists[id].windows(2).all(|w| w[0].0 < w[1].0));
        got.sort_unstable();
        assert_eq!(got, expected, "{}: node {key}", g.name);
        let mut list: Vec<(u32, u64)> = expected.iter().map(|(k, m)| (id_of[&**k], *m)).collect();
        list.sort_unstable();
        oracle_lists.push(list);
    }
    // The graph identity is the oracle's: spec § 6 over the projection's lists, in the
    // order of the ids the build gave.
    let identity =
        everygraph_oracle::identity::graph_identity(graph.directed, &oracle_lists, |b| {
            *blake3::hash(b).as_bytes()
        });
    assert_eq!(
        stored.parameters["graph"],
        GraphIdentity::from_bytes(identity).to_string(),
        "{}",
        g.name
    );

    // The report: the oracle's, but for nodes that appear in no row.
    let absent = u64::from(projection.n) - u64::try_from(stored.keys.len()).unwrap();
    let mut oracle = projection.report();
    *oracle.get_mut("counts.nodes").unwrap() -= absent;
    *oracle.get_mut("counts.isolates").unwrap() -= absent;
    let ours: BTreeMap<String, u64> = report
        .counts()
        .iter()
        .map(|&(k, v)| (k.to_owned(), v))
        .collect();
    assert_eq!(ours, oracle, "{}", g.name);
    assert_eq!(
        report.rows,
        report.rejected
            + report.dropped_self_loops
            + report.dropped_duplicates
            + report.merged
            + report.edges
    );
    assert_eq!(report.edges, report.pairs + report.repeated);
    for (key, value) in report.counts() {
        assert_eq!(stored.parameters[key], value.to_string());
    }

    // A directed graph holds its in-adjacency: the transpose of the out-adjacency,
    // multiplicities included.
    assert_eq!(report.in_adjacency, g.directed, "{}", g.name);
    if g.directed {
        let inn = stored.in_lists.as_ref().expect("an in-adjacency");
        assert!(
            *inn == transposed(&stored.lists),
            "{}: not the transpose",
            g.name
        );
    } else {
        assert!(stored.in_lists.is_none(), "{}", g.name);
    }
    let deep = verify(
        &MemorySource::new(&bytes[..]),
        Depth::Deep,
        &Memory::unlimited(),
    )
    .unwrap();
    assert!(deep.is_intact(), "{}: {:?}", g.name, deep.problems);
    assert_eq!(deep.adjacencies.len(), 1 + usize::from(g.directed));
    // Each adjacency has its statistics, which the deep check counted again.
    assert!(section_of(&bytes, OUT_STATS).is_some(), "{}", g.name);
    assert_eq!(
        section_of(&bytes, IN_STATS).is_some(),
        g.directed,
        "{}",
        g.name
    );

    // A .events section exactly when a stored pair has more than one event, and then
    // its multiplicities add up to the events of the adjacency.
    let repeats = stored.lists.iter().flatten().any(|&(_, m)| m > 1);
    assert_eq!(stored.events_section, repeats, "{}", g.name);
    assert!(!repeats || events);
    let stored_events: u64 = stored.lists.iter().flatten().map(|&(_, m)| m).sum();
    if events {
        let loops = report.self_loops;
        let expected = if g.directed {
            report.edges
        } else {
            2 * report.edges - loops
        };
        assert_eq!(stored_events, expected, "{}", g.name);
    }
}

pub(super) fn all_options(directed: bool) -> Vec<GraphOptions> {
    let mut out = Vec::new();
    for self_loops in [SelfLoops::Drop, SelfLoops::Keep] {
        for duplicates in [Duplicates::Events, Duplicates::Collapse, Duplicates::Sum] {
            out.push(GraphOptions {
                directed,
                self_loops,
                duplicates,
            });
        }
    }
    out
}

/// Every graph of the CI corpus, under every `self_loops` × `duplicates` option, in
/// memory: the stored lists and multiplicities and the report are the oracle's.
#[test]
fn the_ci_corpus_is_stored_as_the_oracle_projects_it() {
    for spec in specs(Tier::Ci) {
        let g = generate(&spec);
        for graph in all_options(g.directed) {
            compare_with_oracle(&g, &Run::new(graph));
        }
    }
}

/// The same with text identifiers: graph order by first appearance, look-ups through
/// the hash function.
#[test]
fn the_ci_corpus_is_stored_the_same_with_text_identifiers() {
    for spec in specs(Tier::Ci).into_iter().step_by(2) {
        let g = generate(&spec);
        for graph in all_options(g.directed) {
            let run = Run {
                ids: IdType::String,
                ..Run::new(graph)
            };
            compare_with_oracle(&g, &run);
        }
    }
}

/// The same with tiny buckets, segments and budget: many rounds, ranges across
/// segment ends, and spills.
#[test]
fn the_ci_corpus_is_stored_the_same_with_spills() {
    let mut spilled = 0;
    for (i, spec) in specs(Tier::Ci).into_iter().step_by(3).enumerate() {
        let g = generate(&spec);
        for graph in all_options(g.directed) {
            let run = Run {
                budget: 3 << 20,
                tuning: &SPILLING,
                ids: if i % 2 == 0 {
                    IdType::Integer
                } else {
                    IdType::String
                },
                ..Run::new(graph)
            };
            compare_with_oracle(&g, &run);
            let (_, report) = run.bytes(&text_of(&g)).unwrap();
            spilled += u64::from(report.regime == Regime::OnDisk);
        }
    }
    assert!(spilled > 0, "no graph spilled");
}

/// A graph with loops, repeated pairs in both directions, and a few hubs; every id
/// has five digits, so that `shift` changes the ids and not the length.
fn mixed_text(rows: u64, shift: u64) -> Vec<u8> {
    let mut text = Vec::new();
    let mut x = 0x2545_F491_4F6C_DD1D_u64;
    for i in 0..rows {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let u = if i % 7 == 0 { x % 5 } else { x % 3000 };
        let v = (x >> 20) % 3000;
        let (u, v) = if i % 11 == 0 { (v, u) } else { (u, v) };
        let line = format!("{}\t{}\n", 10_000 + shift + u * 3, 10_000 + shift + v * 3);
        text.extend_from_slice(line.as_bytes());
        if i % 13 == 0 {
            text.extend_from_slice(line.as_bytes());
        }
    }
    text
}

/// A digest of builds of [`mixed_text`] under every option, with integer and text
/// identifiers, each in memory at a large budget and with spills at a small one, the
/// build's thread option set to the pool size. Printed for
/// [`output_does_not_depend_on_threads_or_budget`], which runs it in child processes
/// with different thread counts.
#[test]
#[ignore = "run by output_does_not_depend_on_threads_or_budget in a child process"]
fn digest_probe() {
    let threads = std::env::var("RAYON_NUM_THREADS").unwrap_or_default();
    let text = mixed_text(20_000, 0);
    let mut digest = 0_u64;
    for ids in [IdType::Integer, IdType::String] {
        for directed in [false, true] {
            for graph in all_options(directed) {
                let large = Run {
                    ids,
                    chunk: 4096,
                    threads: threads.parse().unwrap(),
                    ..Run::new(graph)
                };
                let (in_memory, report) = large.bytes(&text).unwrap();
                assert_eq!(report.regime, Regime::InMemory);
                assert_eq!(report.spilled_bytes, 0);
                // Per option: under "sum" the in-adjacency carries the `edges` column,
                // so its items are larger.
                let budget = spilling_budget(&large, &text);
                let run = Run {
                    budget,
                    tuning: &SMALL,
                    ..large
                };
                let (spilled, report) = run.bytes(&text).unwrap();
                assert_eq!(report.regime, Regime::OnDisk, "{graph:?}");
                assert!(report.spilled_bytes > 0);
                assert!(
                    in_memory == spilled,
                    "{graph:?}: the budget changed the bytes"
                );
                digest = (digest ^ xxhash_rust::xxh3::xxh3_64(&in_memory))
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
        }
    }
    #[expect(
        clippy::print_stdout,
        reason = "the parent test reads the digest from the output"
    )]
    {
        println!("digest threads={threads} value={digest:016x}");
    }
}

/// The largest budget, in steps of 128 KiB down from 4 MiB, at which `large` spills
/// with [`SMALL`].
fn spilling_budget(large: &Run<'_>, text: &[u8]) -> u64 {
    for budget in (1..=32).rev().map(|k| k << 17) {
        let small = Run {
            budget,
            tuning: &SMALL,
            ..*large
        };
        match small.bytes(text) {
            Ok((_, report)) if report.regime == Regime::OnDisk => return budget,
            Ok(_) => {}
            Err(e) => panic!("no budget spills before a refusal ({budget}: {e})"),
        }
    }
    panic!("no budget spills");
}

/// The output is byte-identical at 1, 3 and 8 threads (the pool and the build's own
/// thread option, which sizes its buffers) and at two budgets, one of which spills.
#[test]
fn output_does_not_depend_on_threads_or_budget() {
    let exe = std::env::current_exe().unwrap();
    let mut digests = Vec::new();
    for threads in ["1", "3", "8"] {
        let out = std::process::Command::new(&exe)
            .args([
                "--exact",
                "build::tests::digest_probe",
                "--ignored",
                "--nocapture",
                "--test-threads",
                "1",
            ])
            .env("RAYON_NUM_THREADS", threads)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let line = stdout
            .lines()
            .find_map(|l| l.find("digest threads=").map(|at| l[at..].to_owned()))
            .unwrap_or_else(|| panic!("no digest in {stdout}"));
        digests.push(line.rsplit('=').next().unwrap().to_owned());
    }
    assert!(digests.windows(2).all(|w| w[0] == w[1]), "{digests:?}");
}

/// What the build reserves after the lists are cut (`Layout::new`), which checks first
/// that the budget holds each of them.
const AFTER_THE_CUT: [&str; 7] = [
    "out-lists in flight",
    "buckets being finished",
    "spilled targets",
    "spilled sources",
    "spill reader",
    "events section",
    "graph digest",
];

/// Every budget either gives the same bytes or is refused with `Budget`, never a panic
/// or another error; a refused build leaves no commit in its sink. A refusal comes no
/// later than the cut of the lists, at any number of threads. Integer keys at budgets
/// below their dictionary's bitmap are refused, never given the hashed form.
#[test]
fn every_budget_gives_the_same_bytes_or_a_refusal() {
    // And a hub, whose bucket is the largest step after the reads at some budgets; its
    // items stay within a segment of `SMALL`.
    let mut text = mixed_text(3_000, 0);
    for v in 1..3_000 {
        text.extend_from_slice(format!("10000\t{}\n", 10_000 + v * 3).as_bytes());
    }
    for (ids, directed, threads) in [
        (IdType::Integer, false, 4),
        (IdType::String, false, 1),
        (IdType::String, false, 16),
        (IdType::Integer, true, 16),
    ] {
        let graph = GraphOptions {
            directed,
            ..GraphOptions::default()
        };
        let large = Run {
            ids,
            chunk: 1024,
            threads,
            ..Run::new(graph)
        };
        let (reference, _) = large.bytes(&text).unwrap();
        let (mut refused, mut spilled) = (0, 0);
        for i in 0..44_u64 {
            let budget = 60_000 * (1 << (i / 4)) / 4 * (4 + i % 4) / 4;
            let run = Run {
                budget,
                tuning: &SMALL,
                ..large
            };
            let mut sink = MemorySource::new(Vec::new());
            match run.build_into(MemorySource::new(&text[..]), &mut sink, &Silent) {
                Ok((_, report)) => {
                    spilled += u64::from(report.regime == Regime::OnDisk);
                    assert!(sink.into_inner() == reference, "{ids:?}, budget {budget}");
                }
                Err(BuildError::Budget(refusal)) => {
                    refused += 1;
                    assert!(Container::open(sink).is_err(), "budget {budget}");
                    assert!(
                        !AFTER_THE_CUT.contains(&refusal.purpose),
                        "{ids:?}, {threads} threads, budget {budget}: {refusal:?}"
                    );
                    // A refused bitmap names its whole bound, so that the budget it
                    // suggests is enough: at least its table, never one segment.
                    if refusal.purpose == "id dictionary dense bitmap" {
                        assert!(refusal.needed > 1 << 20, "{refusal:?}");
                    }
                }
                Err(e) => panic!("{ids:?}, budget {budget}: {e}"),
            }
        }
        assert!(refused > 0, "{ids:?}: nothing refused");
        if ids == IdType::String {
            assert!(spilled > 0, "{ids:?}: nothing spilled");
        }
    }
}

/// Records what the budget holds of the blocks read when the lists are built.
struct AtTheLists {
    budget: Arc<Budget>,
    held: std::sync::Mutex<Option<(u64, u64)>>,
}

impl Progress for AtTheLists {
    fn end(&self, phase: Phase, _: u64) {
        if phase == Phase::Building {
            let report = self.budget.report();
            let now = |purpose: &str| {
                let found = report.purposes.iter().find(|p| p.purpose == purpose);
                found.map_or(0, |p| p.current)
            };
            let held = (now("text blocks in flight"), now(KEPT));
            *self.held.lock().unwrap() = Some(held);
        }
    }
}

/// What the blocks in flight took from the heap stays counted after the reads, through
/// the in-adjacency, until the commit: no later step plans with memory that the heap
/// may still hold. It is the columns of a piece's rows, for each block read at once.
#[test]
fn the_heap_part_of_the_blocks_read_is_held_until_the_commit() {
    let text = mixed_text(20_000, 0);
    for (directed, threads) in [(false, 3), (true, 3), (true, 16)] {
        let options = TextOptions {
            delimiter: Delimiter::Byte(b'\t'),
            header: Header::Absent,
            ids: IdType::String,
            ..TextOptions::default()
        };
        let reader =
            TextReader::open_with_chunk(MemorySource::new(&text[..]), &options, 4096).unwrap();
        let blocks = reader.blocks().unwrap().unwrap();
        assert!(blocks > 16);
        let budget = Arc::new(Budget::new(1 << 30));
        let memory = Memory::from(Arc::clone(&budget));
        let graph = GraphOptions {
            directed,
            ..GraphOptions::default()
        };
        let mut build = BuildOptions::new(graph, NonZeroUsize::new(threads).unwrap());
        build.ids = build.ids.with_kind(KeyKind::Bytes);
        let progress = AtTheLists {
            budget: Arc::clone(&budget),
            held: std::sync::Mutex::new(None),
        };
        let sink = MemorySource::new(Vec::new());
        let unfinished = build_tuned(
            &reader,
            &build,
            &memory,
            &MemoryScratch,
            sink,
            &progress,
            &TUNING,
        )
        .unwrap();
        let heap = reader.block_memory() - widen(reader.text_bytes());
        let held = progress.held.lock().unwrap().unwrap();
        assert_eq!(held, (0, widen(threads) * heap), "{threads} threads");
        assert!(heap > 0);
        unfinished.commit(Provenance::default()).unwrap();
        assert_eq!(budget.used(), 0);
    }
}

/// A source that gives other bytes once `switched` is set: a file overwritten in
/// place, or cut short (reads past its new end fail as a truncated file's do).
struct Changing {
    before: Vec<u8>,
    after: Vec<u8>,
    switched: AtomicBool,
}

impl ByteSource for Changing {
    fn len(&self) -> u64 {
        u64::try_from(self.before.len()).unwrap()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        let bytes = if self.switched.load(Ordering::Relaxed) {
            &self.after
        } else {
            &self.before
        };
        let start = usize::try_from(offset).unwrap();
        match bytes.get(start..start + buf.len()) {
            Some(src) => {
                buf.copy_from_slice(src);
                Ok(())
            }
            None => Err(ReadError::Backend(Box::new(std::io::Error::from(
                std::io::ErrorKind::UnexpectedEof,
            )))),
        }
    }
}

/// Switches the source when `phase` begins, or at the first block read.
struct SwitchAt<'s> {
    source: &'s Changing,
    phase: Phase,
}

impl Progress for SwitchAt<'_> {
    fn begin(&self, phase: Phase, _total: Option<u64>) {
        if phase == self.phase && phase != Phase::Reading {
            self.source.switched.store(true, Ordering::Relaxed);
        }
    }

    fn advance(&self, phase: Phase, _done: u64) {
        if phase == self.phase {
            self.source.switched.store(true, Ordering::Relaxed);
        }
    }
}

/// An input overwritten or cut short between passes is refused with `InputChanged`,
/// with integer and text identifiers, in memory and with spills, whether it changes
/// while the dictionary reads it or after; nothing is committed.
#[test]
fn an_input_that_changes_while_it_is_read_is_refused() {
    let before = mixed_text(4_000, 0);
    let shifted = mixed_text(4_000, 1);
    assert_eq!(before.len(), shifted.len());
    let cut = before[..before.len() / 2].to_vec();
    for after in [&shifted, &cut] {
        for ids in [IdType::Integer, IdType::String] {
            for phase in [Phase::Reading, Phase::Identifiers] {
                for tuning in [&TUNING, &SMALL] {
                    let source = Changing {
                        before: before.clone(),
                        after: after.clone(),
                        switched: AtomicBool::new(false),
                    };
                    let run = Run {
                        ids,
                        chunk: 4096,
                        budget: 3 << 20,
                        tuning,
                        ..Run::new(GraphOptions::default())
                    };
                    let progress = SwitchAt {
                        source: &source,
                        phase,
                    };
                    let mut sink = MemorySource::new(Vec::new());
                    let result = run.build_into(&source, &mut sink, &progress);
                    let case = format!(
                        "{ids:?}, switched at {phase:?}, cut {}",
                        after.len() < before.len()
                    );
                    assert!(
                        matches!(result, Err(BuildError::InputChanged)),
                        "{case}: {result:?}"
                    );
                    assert!(Container::open(sink).is_err(), "{case}");
                }
            }
        }
    }
}

/// A sink that fails every write after the first `ok` bytes.
#[derive(Debug)]
pub(super) struct FailingSink {
    pub(super) inner: MemorySource<Vec<u8>>,
    pub(super) ok: u64,
    pub(super) written: u64,
}

impl ByteSource for FailingSink {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        self.inner.read_at(offset, buf)
    }
}

impl ByteSink for FailingSink {
    fn write_at(&mut self, offset: u64, data: &[u8]) -> Result<(), WriteError> {
        self.written += u64::try_from(data.len()).unwrap();
        if self.written > self.ok {
            return Err(WriteError::Backend("injected failure".into()));
        }
        self.inner.write_at(offset, data)
    }

    fn set_len(&mut self, len: u64) -> Result<(), WriteError> {
        self.inner.set_len(len)
    }

    fn sync(&mut self) -> Result<(), WriteError> {
        self.inner.sync()
    }
}

/// A write that fails at any point of the output ends the build with an error and
/// leaves no graph in the sink.
#[test]
fn a_failed_write_leaves_no_graph() {
    let text = mixed_text(2_000, 0);
    let run = Run {
        chunk: 1024,
        threads: 4,
        ..Run::new(GraphOptions::default())
    };
    let build_into = |sink: &mut FailingSink| {
        run.build_into(MemorySource::new(&text[..]), sink, &Silent)
            .map(|(_, report)| report)
    };
    let mut counting = FailingSink {
        inner: MemorySource::new(Vec::new()),
        ok: u64::MAX,
        written: 0,
    };
    build_into(&mut counting).unwrap();
    let total = counting.written;
    for ok in (0..total).step_by(usize::try_from(total / 37).unwrap()) {
        let mut sink = FailingSink {
            inner: MemorySource::new(Vec::new()),
            ok,
            written: 0,
        };
        let result = build_into(&mut sink);
        assert!(
            matches!(result, Err(BuildError::Container(_))),
            "failing after {ok} bytes: {result:?}"
        );
        assert!(
            Container::open(sink.inner).is_err(),
            "failing after {ok} bytes"
        );
    }
}

/// A node with more items than a segment of the bucket columns holds cannot be lent as
/// one slice: the build refuses it before any work, instead of aborting.
#[test]
fn a_list_longer_than_a_segment_is_refused_before_any_work() {
    let mut text = Vec::new();
    for v in 1..=80 {
        text.extend_from_slice(format!("0\t{v}\n").as_bytes());
    }
    let tuning = Tuning {
        segment_bits: 4,
        bucket_nodes: 1,
        ..SMALL
    };
    let graph = GraphOptions {
        directed: true,
        ..GraphOptions::default()
    };
    let run = Run {
        tuning: &tuning,
        ..Run::new(graph)
    };
    let mut sink = MemorySource::new(Vec::new());
    let result = run.build_into(MemorySource::new(&text[..]), &mut sink, &Silent);
    assert!(
        matches!(
            result,
            Err(BuildError::Memory(MemoryError::AllocationFailed { .. }))
        ),
        "{result:?}"
    );
    assert_eq!(sink.len(), 0, "the output was touched");
    // With segments of 2^7 rows it fits.
    let tuning = Tuning {
        segment_bits: 7,
        ..tuning
    };
    let run = Run {
        tuning: &tuning,
        ..run
    };
    assert!(run.bytes(&text).is_ok());
}

/// Invalid rows and identifiers that do not fit their kind are refused before anything
/// is written.
#[test]
fn invalid_input_is_refused() {
    let run = Run::new(GraphOptions::default());
    let mut sink = MemorySource::new(Vec::new());
    let result = run.build_into(MemorySource::new(&b"1\t2\nx\t3\n"[..]), &mut sink, &Silent);
    assert!(
        matches!(result, Err(BuildError::Text(TextError::InvalidRows(_)))),
        "{result:?}"
    );
    assert_eq!(sink.len(), 0);
}

/// An empty input is a graph with no nodes.
#[test]
fn an_empty_input_is_an_empty_graph() {
    let (bytes, report) = Run::new(GraphOptions::default()).bytes(b"").unwrap();
    assert_eq!((report.nodes, report.edges, report.rows), (0, 0, 0));
    let stored = read_back(&bytes);
    assert!(stored.keys.is_empty());
}

/// Direction from the column names, else undirected.
#[test]
fn direction_is_inferred_from_the_column_names() {
    let layout = |header: &str| {
        let text = format!("{header}\n1,2\n");
        TextReader::open(
            MemorySource::new(text.into_bytes()),
            &TextOptions::default(),
        )
        .unwrap()
        .layout()
        .clone()
    };
    assert_eq!(
        infer_direction(&layout("From,To"), None),
        (true, DirectedFrom::ColumnNames)
    );
    assert_eq!(
        infer_direction(&layout("source,target"), None),
        (true, DirectedFrom::ColumnNames)
    );
    assert_eq!(
        infer_direction(&layout("a,b"), None),
        (false, DirectedFrom::Default)
    );
    assert_eq!(
        infer_direction(&layout("from,to"), Some(false)),
        (false, DirectedFrom::Caller)
    );
}

/// The plan's estimate follows the build's rules: more threads need a larger smallest
/// budget, and a budget at which the estimate spills half the items does spill, no less
/// than it says, undirected and directed, with events and with pairs collapsed. The
/// in-adjacency doubles the output, and only when it is written.
#[test]
fn the_estimate_spills_no_sooner_than_the_build() {
    let block = 1 << 16;
    // A directed graph has one item per row: it takes twice the rows to spill as much.
    let input = |n: u64| {
        let text = mixed_text(n, 0);
        let rows = n + n.div_ceil(13);
        let blocks = u64::try_from(text.len().div_ceil(block)).unwrap();
        let options = Run::new(GraphOptions::default()).text_options();
        let reader = TextReader::open_with_chunk(MemorySource::new(&text[..]), &options, block);
        let sample = Sample::new(&reader.unwrap(), rows, blocks);
        (text, sample)
    };
    let (text, sample) = input(400_000);
    let options = |graph, n| BuildOptions::new(graph, NonZeroUsize::new(n).unwrap());
    let undirected = GraphOptions::default();
    let one = estimate(&sample, &options(undirected, 1), 1 << 30);
    let eight = estimate(&sample, &options(undirected, 8), 1 << 30);
    assert!(eight.smallest_budget > one.smallest_budget);
    assert_eq!(one.regime, Regime::InMemory);
    assert_eq!(one.scratch_bytes, 0);
    let directed = |duplicates| GraphOptions {
        directed: true,
        duplicates,
        ..GraphOptions::default()
    };
    let mut without = options(directed(Duplicates::Events), 1);
    without.in_adjacency = false;
    let with = estimate(&sample, &options(directed(Duplicates::Events), 1), 1 << 30);
    assert_eq!(
        with.output_bytes,
        2 * estimate(&sample, &without, 1 << 30).output_bytes
    );
    let twice = input(800_000);
    for graph in [
        undirected,
        directed(Duplicates::Events),
        directed(Duplicates::Collapse),
    ] {
        let (text, sample) = if graph.directed {
            (&twice.0, &twice.1)
        } else {
            (&text, &sample)
        };
        let mut checked = 0;
        for budget in (12..128).map(|k| k << 18) {
            let planned = estimate(sample, &options(graph, 1), budget);
            let clear = planned.scratch_bytes * 2 >= planned.working_bytes;
            if !clear || budget < planned.smallest_budget {
                continue;
            }
            let run = Run {
                budget,
                chunk: block,
                threads: 1,
                tuning: &TUNING,
                ..Run::new(graph)
            };
            match run.bytes(text) {
                Ok((_, report)) => {
                    assert_eq!(report.regime, Regime::OnDisk, "{graph:?}, budget {budget}");
                    assert!(
                        report.spilled_bytes >= planned.scratch_bytes,
                        "{graph:?}, budget {budget}: {} < {}",
                        report.spilled_bytes,
                        planned.scratch_bytes
                    );
                    checked += 1;
                }
                Err(BuildError::Budget(_)) => {}
                Err(e) => panic!("{graph:?}, budget {budget}: {e}"),
            }
        }
        assert!(checked > 0, "{graph:?}");
    }
}

/// Integer keys spread over `0..2^32` take the hashed form at a small budget, with the
/// bytes of a large one: the bitmap stops at the first key that no dense dictionary of
/// this input could hold, instead of growing to 512 MiB and being refused.
#[test]
fn sparse_integer_keys_take_the_hashed_form_at_any_budget() {
    let mut text = Vec::new();
    let mut x = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..20_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let (u, v) = (x >> 32, x & u64::from(u32::MAX));
        text.extend_from_slice(format!("{u}\t{v}\n").as_bytes());
    }
    let large = Run {
        budget: 8 << 30,
        chunk: 4096,
        ..Run::new(GraphOptions::default())
    };
    let small = Run {
        budget: 8 << 20,
        ..large
    };
    let (expected, _) = large.bytes(&text).unwrap();
    let (got, _) = small.bytes(&text).unwrap();
    assert!(got == expected, "the budget changed the bytes");
    let file = Container::open(MemorySource::new(&got[..])).unwrap();
    assert!(file.get("ids.parts").is_some(), "not the hashed form");
    assert!(file.get("ids.dense").is_none());
}

/// The bytes of section `name` of the graph file `bytes`, if it holds one.
fn section_of(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let file = Container::open(MemorySource::new(bytes)).unwrap();
    let section = file.section(name).ok()?;
    Some(section.as_slice().unwrap().to_vec())
}

/// The graph identity (`docs/spec/eg-container.md` § 6) is a digest of the graph, not
/// of its sections: the same graph built in memory and with spills, at one thread and
/// many, with and without its in-adjacency, and copied to new offsets by `compact`, has
/// one identity, which `verify --deep` computes again.
#[test]
fn one_graph_has_one_identity_however_it_is_stored() {
    let graph = GraphOptions {
        directed: true,
        self_loops: SelfLoops::Keep,
        duplicates: Duplicates::Events,
    };
    let text = mixed_text(5_000, 0);
    let large = Run::new(graph);
    let budget = spilling_budget(&large, &text);
    let runs = [
        large,
        Run {
            in_adjacency: false,
            ..large
        },
        Run {
            budget,
            tuning: &SMALL,
            threads: 1,
            ..large
        },
    ];
    let mut identities = Vec::new();
    for run in runs {
        let (bytes, _) = run.bytes(&text).unwrap();
        let file = Container::open(MemorySource::new(&bytes[..])).unwrap();
        let copy = compact(&file, MemorySource::new(Vec::new())).unwrap();
        for file in [
            file,
            Container::open(MemorySource::new(&copy.into_inner()[..])).unwrap(),
        ] {
            let deep = verify(file.source(), Depth::Deep, &Memory::unlimited()).unwrap();
            assert!(deep.problems.is_empty(), "{:?}", deep.problems);
            identities.push(file.graph_identity().unwrap());
        }
    }
    assert!(
        identities.windows(2).all(|w| w[0] == w[1]),
        "{identities:?}"
    );
}

/// A directed graph with repeated pairs and loops, with and without the in-adjacency.
fn with_and_without(duplicates: Duplicates) -> (Vec<u8>, Vec<u8>) {
    let graph = GraphOptions {
        directed: true,
        self_loops: SelfLoops::Keep,
        duplicates,
    };
    let text = mixed_text(5_000, 0);
    let with = Run::new(graph);
    let (reference, report) = with.bytes(&text).unwrap();
    assert!(report.in_adjacency);
    let without = Run {
        in_adjacency: false,
        ..with
    };
    let (bytes, report) = without.bytes(&text).unwrap();
    assert!(!report.in_adjacency && section_of(&bytes, IN_INDEX).is_none());
    (reference, bytes)
}

/// The in-adjacency added to a file built without it has the bytes the build writes,
/// in memory and with spills, so the graph keeps its identity; a second call adds
/// nothing; an undirected graph is refused.
#[test]
fn the_in_adjacency_added_later_is_the_one_the_build_writes() {
    for duplicates in [Duplicates::Events, Duplicates::Collapse] {
        let (reference, without) = with_and_without(duplicates);
        let events = duplicates == Duplicates::Events;
        assert_eq!(section_of(&reference, IN_EVENTS).is_some(), events);
        let identity = |bytes: &[u8]| {
            Container::open(MemorySource::new(bytes))
                .unwrap()
                .graph_identity()
                .unwrap()
        };
        // One identity with or without the in-adjacency, and a result stored before it
        // is added is served after.
        assert_eq!(identity(&without), identity(&reference));
        let key = ResultKey::new(identity(&without), "pagerank", 1, true).unwrap();
        let mut writer = Writer::update(MemorySource::new(without.clone())).unwrap();
        writer
            .add_result(&key, &Provenance::default(), &[0.25_f64, 0.75])
            .unwrap();
        writer.commit().unwrap();
        let with_result = writer.into_sink().into_inner();
        for (budget, tuning) in [(1 << 30, &TUNING), (3 << 20, &SPILLING)] {
            let memory = Memory::from(Arc::new(Budget::new(budget)));
            let threads = NonZeroUsize::new(4).unwrap();
            let sink = MemorySource::new(with_result.clone());
            let (sink, added) =
                transpose::add_tuned(sink, &memory, &MemoryScratch, threads, &Silent, tuning)
                    .unwrap();
            assert!(added);
            let bytes = sink.into_inner();
            for name in [IN_DATA, IN_INDEX, IN_EVENTS, IN_STATS] {
                assert!(
                    section_of(&bytes, name) == section_of(&reference, name),
                    "{name}"
                );
            }
            assert_eq!(identity(&bytes), identity(&reference));
            let kept = Container::open(MemorySource::new(&bytes[..])).unwrap();
            let served = kept
                .find_result(&key)
                .unwrap()
                .expect("the result stored before");
            let mut values = [0.0_f64; 2];
            served.read(0, &mut values).unwrap();
            assert_eq!(values, [0.25, 0.75]);
            let checked =
                check(MemorySource::new(&bytes[..]), &Memory::unlimited(), &Silent).unwrap();
            assert!(checked.in_adjacency);
            let file = Container::open(MemorySource::new(&bytes[..])).unwrap();
            let provenance = file.get(IN_INDEX).unwrap().provenance.as_deref();
            assert_eq!(provenance, Some(PROVENANCE));
            let again = add_in_adjacency(
                MemorySource::new(bytes.clone()),
                &memory,
                &MemoryScratch,
                threads,
                &Silent,
            )
            .unwrap();
            assert!(!again.1 && again.0.into_inner() == bytes);
        }
    }
    let (undirected, _) = Run::new(GraphOptions::default())
        .bytes(&mixed_text(500, 0))
        .unwrap();
    let refused = add_in_adjacency(
        MemorySource::new(undirected),
        &Memory::unlimited(),
        &MemoryScratch,
        ONE,
        &Silent,
    );
    assert!(
        matches!(refused, Err(BuildError::Undirected)),
        "{refused:?}"
    );
}

/// A transposition that reads many blocks of out-lists, with events, every bucket
/// spilled: the in-lists are the transpose, multiplicities included, the file is sound,
/// and the bytes are those of a build with the default sizes.
#[test]
fn a_transposition_over_many_blocks_is_the_transpose() {
    let graph = GraphOptions {
        directed: true,
        self_loops: SelfLoops::Keep,
        duplicates: Duplicates::Events,
    };
    let text = mixed_text(300_000, 0);
    let tuning = Tuning {
        transpose_block: 16,
        resident_items: 40,
        ..TUNING
    };
    let small = Run {
        tuning: &tuning,
        ..Run::new(graph)
    };
    let (bytes, report) = small.bytes(&text).unwrap();
    assert_eq!(report.regime, Regime::OnDisk);
    let out = AdjacencyIndex::parse(&section_of(&bytes, OUT_INDEX).unwrap()).unwrap();
    assert!(out.blocks() >= 5, "{} blocks", out.blocks());
    let blocks = transpose::block_runs(&out, tuning.transpose_block).len() - 1;
    assert_eq!(blocks, out.blocks());
    let stored = read_back(&bytes);
    assert!(stored.events_section);
    let inn = stored.in_lists.as_ref().expect("an in-adjacency");
    assert!(*inn == transposed(&stored.lists), "not the transpose");
    let deep = verify(
        &MemorySource::new(&bytes[..]),
        Depth::Deep,
        &Memory::unlimited(),
    )
    .unwrap();
    assert!(deep.is_intact(), "{:?}", deep.problems);
    assert_eq!(deep.adjacencies.len(), 2);
    let (default, _) = Run::new(graph).bytes(&text).unwrap();
    assert!(bytes == default, "the block size changed the bytes");
}

/// Adding the in-adjacency is an update by the container's commit protocol: a refusal
/// for the budget, or a write that fails at any point, leaves the file as it was.
#[test]
fn a_failed_addition_leaves_the_graph_as_it_was() {
    let (_, without) = with_and_without(Duplicates::Events);
    let add = |sink: &mut FailingSink, budget: u64| {
        let memory = Memory::from(Arc::new(Budget::new(budget)));
        add_in_adjacency(sink, &memory, &MemoryScratch, ONE, &Silent).map(|(_, added)| added)
    };
    let unchanged = |sink: &FailingSink| {
        let bytes: &[u8] = sink.inner.as_slice().unwrap();
        let file = Container::open(MemorySource::new(bytes)).unwrap();
        assert_eq!(file.generation(), 1);
        assert!(file.get(IN_INDEX).is_none());
        let checked = check(MemorySource::new(bytes), &Memory::unlimited(), &Silent).unwrap();
        assert!(!checked.in_adjacency);
    };
    let fresh = |ok| FailingSink {
        inner: MemorySource::new(without.clone()),
        ok,
        written: 0,
    };
    let mut counting = fresh(u64::MAX);
    assert!(add(&mut counting, 1 << 30).unwrap());
    let total = counting.written;
    for ok in (0..total).step_by(usize::try_from(total / 23).unwrap()) {
        let mut sink = fresh(ok);
        let result = add(&mut sink, 1 << 30);
        assert!(
            matches!(result, Err(BuildError::Container(_))),
            "failing after {ok} bytes: {result:?}"
        );
        unchanged(&sink);
    }
    let mut sink = fresh(u64::MAX);
    let refused = add(&mut sink, 64 << 10);
    assert!(matches!(refused, Err(BuildError::Budget(_))), "{refused:?}");
    unchanged(&sink);
}
