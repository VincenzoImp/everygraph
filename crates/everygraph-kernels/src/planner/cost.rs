// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The cost model: the memory each operation of [`crate::run`] reserves.
//!
//! **Memory** is an upper bound of what the run reserves against its budget, read from
//! the code of each kernel and of `run::run`, term by term (below), and of what the open
//! graph file holds beside it ([`Graph::held`](super::Graph::held)). `run`'s operations
//! read no events column, so `everygraph_ingest::graph::Graph::events` (twice its
//! section) is not in the bound. Every per-node
//! array is exact. A frontier is bounded by the nodes it can hold, with the moment its
//! buffer moves (`SegVec`'s growth keeps the old buffer and the new one). The readers'
//! buffers are the edge-map framework's decode batches, one per worker. The bound is
//! checked against `Budget::peak` on the oracle corpus (`tests/planner.rs`). On lj and
//! orkut at 16 threads the runs reserve 0.86–0.99 of it for `PageRank`, BFS and degrees,
//! 0.65–0.66 for components, whose bound holds a root for every node, and 0.59–0.67 for
//! k-core, whose buckets and frontiers are bounded by every node at once.

use std::num::NonZeroUsize;
use std::ops::Range;

use everygraph_core::{AccessHint, MAX_ALLOCATION_BYTES, SystemMemory};
use everygraph_format::adjacency::{Batch, index_bytes_bound};

use super::{Graph, InLists, Regime, Tier};
use crate::edge_map::{
    CompressedStream, Error, FRONTIER_GRAIN, PART_ENTRIES, RUN_ENTRIES, RawCopy, Settings, WAVE,
    Work,
};
use crate::run::{self, Operation, Precision, Weight};

/// The default budget where free memory is not known (placeholder, as the CLI's).
const UNKNOWN_FREE_BUDGET: u64 = 8_000_000_000;
/// The raw copy is built only if it and the state take at most this share of the
/// budget, so that the rest of the session keeps room: a margin chosen, not measured.
const RAW_SHARE: (u64, u64) = (9, 10);
/// The most a node list of a small graph holds beyond its bound in nodes: its first
/// buffer of 4 ids (`SegVec`'s `MIN_GROWTH`), beside the next while that one is made.
const SMALLEST_LIST: u64 = 2 * 4 * 4;
/// A degree at which k-core samples its hubs and holds two more arrays (`kcore.rs`,
/// `Sampler::min_degree`).
const KCORE_SAMPLED_DEGREE: u32 = 20_000;
/// Nodes per task of a merge and of the union degrees (`adjacency/merge.rs`, `GRAIN`).
const MERGE_GRAIN: u64 = 1 << 12;

// ---- Memory -------------------------------------------------------------------------

/// How a kernel reads its lists (ADR 0029).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Access {
    /// Whole passes in node order.
    Scan,
    /// Frontiers by random access, and scans.
    Mixed,
}

/// The memory of one operation on one graph, its phase and how it reads.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cost {
    /// The phase's name.
    pub phase: &'static str,
    /// How it reads.
    pub access: Access,
    /// Nodes.
    pub nodes: u64,
    /// Bytes per node of the per-node arrays and their bounded frontiers.
    pub per_node: u64,
    /// Bytes besides, that grow with the nodes: node sets, a few constants.
    pub sets: u64,
    /// The readers' buffers (P-14's fixed buffers).
    pub buffers: u64,
    /// The readers at once that `buffers` holds.
    pub readers: u64,
    /// The raw copy of the adjacency, decoded into the budget.
    pub raw: u64,
    /// Bytes of the result kept in the graph file.
    pub output: u64,
    /// The undirected projection merged in memory, held beside the kernel's state.
    pub projection: u64,
    /// The most the merge of the projection holds, before the kernel starts.
    pub merging: u64,
    /// Bytes of the compressed data parts the run reads from the file.
    pub data: u64,
    /// Whether [`peak`](Self::peak) bounds what the run reserves.
    pub bounded: bool,
}

impl Cost {
    /// The cost of `op` on `graph` on `threads` threads, reading `tier`.
    pub fn of(op: &Operation<'_>, graph: &Graph, threads: NonZeroUsize, tier: Tier) -> Self {
        if let Some(inn) = graph.inn.filter(|_| graph.directed && run::projects(op)) {
            return Self::projected(op, graph, inn, threads);
        }
        let n = u64::from(graph.nodes);
        // On the compressed lists, everything but weak components reads the in-lists
        // of a directed graph that has them: a search steps bottom-up along them.
        let inn = graph.inn.filter(|_| {
            graph.directed
                && tier == Tier::Compressed
                && !matches!(op, Operation::Components { strong: false })
        });
        let set = node_set_bytes(graph.nodes);
        // A reader per task running at once: the tasks of a scan hold `chunk_entries`
        // entries each but the last, and a frontier runs in runs of `RUN_ENTRIES`
        // entries or fewer (`runs` below).
        let tasks = graph.entries / Settings::default().chunk_entries.max(1) + 1;
        let groups = n.div_ceil(FRONTIER_GRAIN as u64) + 1;
        // A long list of `push_with` is a run of its own, so it adds a run before and
        // after it: at most two per `PART_ENTRIES` entries.
        let runs = 2 * (graph.entries + n) / RUN_ENTRIES as u64
            + 2 * graph.entries / PART_ENTRIES as u64
            + groups;
        let pieces = match op {
            Operation::Bfs { .. } | Operation::KCore | Operation::Components { strong: true } => {
                runs
            }
            _ => 0,
        };
        let workers = (threads.get() as u64).min(tasks.max(pieces).max(1));
        // A plan of the out-lists and one of the in-lists each keep their readers.
        let reader = match tier {
            Tier::Compressed => {
                reader_bytes(graph, graph.max_degree)
                    + inn.map_or(0, |i| reader_bytes(graph, i.max_degree))
            }
            Tier::Raw => 0,
        };
        let mut bounded = true;
        let mut buffers = 0;
        let raw = match tier {
            Tier::Compressed => 0,
            Tier::Raw => 8 * (n + 1) + 4 * graph.entries,
        };
        let (phase, access, per_node, sets, readers, output) = match *op {
            // Strengths (f64), the set of nodes with a kept loop, and three rank arrays
            // (`pagerank::pagerank`); the result is one of them. Counted edges are one
            // f64 per entry of each list it reads.
            Operation::PageRank {
                precision, weight, ..
            } => {
                let f = match precision {
                    Precision::Full => 8,
                    Precision::Low => 4,
                };
                let weights = match weight {
                    Weight::Edges => 8 * graph.entries * (1 + u64::from(inn.is_some())),
                    Weight::Pairs => 0,
                };
                ("pagerank", Access::Scan, 8 + 3 * f, set + weights, 1, f * n)
            }
            // At numbering, the labels, the sizes by node and the numbers (4 bytes each),
            // and per component a root (8), a size (4) and a count by size (4, up to the
            // largest): `12 c + 4 (largest + 2)`, at most `12 n + 12` since a graph of
            // `c` components has one of at most `n + 1 - c` nodes; and the roots' offsets,
            // two words per range of 2^14 nodes and one more (`components::number`).
            // The parts (8), the parent cells (4) and the batch of each node (1), the two
            // searches of the first round at once (as BFS below, 2 × 32), and four node
            // sets, beside the set of pairs found, which this model does not bound.
            Operation::Components { strong: true } => {
                bounded = false;
                ("components", Access::Mixed, 77, 4 * set, 1, 4 * n)
            }
            Operation::Components { strong: false } => {
                let ranges = n.div_ceil(1 << 14);
                (
                    "components",
                    Access::Scan,
                    24,
                    12 + (2 * ranges + 1) * 8,
                    1,
                    4 * n,
                )
            }
            // Degrees and core numbers, the sample counters when a list is long enough
            // to sample, and four node sets (`kcore::peel`, `Buckets`). The buckets hold
            // each node once, in vectors that double (2 n ids), while one more list moves
            // (n), with the list of moved nodes (n) and its distribution's scratch
            // (2 n); the frontier, its next list, and their move (3 n). 9 n ids, and
            // for a small graph the least of each of the 33 buckets and 7 lists.
            Operation::KCore => {
                let sampled = if graph.max_degree >= KCORE_SAMPLED_DEGREE {
                    8
                } else {
                    0
                };
                let lists = 40 * SMALLEST_LIST;
                (
                    "kcore",
                    Access::Mixed,
                    8 + sampled + 36,
                    4 * set + lists + long_lists(graph),
                    2,
                    4 * n,
                )
            }
            // One column; a directed graph's out- and in-degrees come from the indexes
            // alone, and its degrees from the union of each node's two lists, which a
            // task at a time holds on each thread (`union_degrees`).
            Operation::Degrees if graph.directed => match inn {
                Some(i) => {
                    let tasks = n.div_ceil(MERGE_GRAIN).max(1);
                    buffers = (threads.get() as u64).min(tasks) * union_lists(graph, i);
                    ("degrees", Access::Scan, 12, 0, 0, 12 * n)
                }
                None => ("degrees", Access::Scan, 4, 0, 0, 4 * n),
            },
            Operation::Degrees => ("degrees", Access::Scan, 4, 0, 1, 4 * n),
            // Distances and parents (8), the next and the bottom-up set; the frontier of
            // the largest level `m` with its move (8 m) and the counts of `l` levels with
            // their move (24 l, a vector that doubles): `m + l <= n + 1`, so 24 (n + 1)
            // at most, with the least of a list on a small graph. The two result columns
            // (8) come beside the state when the frontiers are gone. A bottom-up step's
            // later pieces of a list are read by a second reader (`Plan::scan_until`).
            Operation::Bfs { .. } => {
                let bottom_up = !graph.directed || inn.is_some();
                let sets = if bottom_up { 2 * set } else { set } + 24 + SMALLEST_LIST;
                (
                    "bfs",
                    Access::Mixed,
                    32,
                    sets,
                    if bottom_up { 2 } else { 1 },
                    0,
                )
            }
        };
        // Each driver call holds one partial value per reduction block, a count at most.
        // `PageRank` keeps its exact sums per worker (`Plan::scan_keep`).
        let mut partials = n.div_ceil(u64::from(block_nodes(graph.nodes))) * 8;
        // A frontier driver holds, per group, its result, and for a group that waits for
        // the waves its index, its count of runs and where its runs start; per run, its
        // range, its end while it is cut and the index of a long list (`Plan::drive`,
        // `Plan::cut`). The `2 * result` per run is the slack for two results per run: in
        // the first wave of `push_with`, a run's result beside the one the wave's map
        // returns. A frontier holds at most every node: two consecutive runs of a group
        // hold more than `RUN_ENTRIES` entries and nodes, so a frontier of `m` entries is
        // cut into at most `2 (m + n) / RUN_ENTRIES` runs, two more per long list and one
        // more per group (`runs` above).
        if access == Access::Mixed {
            let result = size_of::<Option<(u64, Work)>>()
                .max(size_of::<Option<Result<(u64, Work), Error>>>());
            let run = 2 * result + size_of::<Range<usize>>() + 4 + 8;
            let group = result + 3 * size_of::<usize>();
            partials += runs * run as u64 + groups * group as u64;
        }
        Self {
            phase,
            access,
            nodes: n,
            per_node,
            sets: sets + partials,
            buffers: buffers + readers * workers * reader,
            readers: readers * workers * (1 + u64::from(inn.is_some())),
            raw,
            output,
            projection: 0,
            merging: 0,
            data: graph.data_bytes + inn.map_or(0, |i| i.data_bytes),
            bounded,
        }
    }

    /// The cost of `op` on the undirected projection of the directed `graph`, whose
    /// in-adjacency is `inn`: the merge (`adjacency::merge`), then the kernel on what it
    /// made. A list of the projection holds at most the entries of the node's two
    /// lists, so at most their entries and their longest lists together. A record codes
    /// its first entry from the node and each other entry as a gap from the one before
    /// it (`docs/spec/eg-adjacency.md` § 1). In the union every entry keeps a gap no
    /// longer than in its own list, but one: the first entry of the list that starts
    /// later becomes a gap from an entry of the other list, at most 4 bytes where it
    /// took at least 1. So the projection's data is at most both data parts and 3 bytes
    /// a node.
    fn projected(op: &Operation<'_>, graph: &Graph, inn: InLists, threads: NonZeroUsize) -> Self {
        let n = u64::from(graph.nodes);
        let both = Graph {
            entries: 2 * graph.entries,
            data_bytes: graph.data_bytes + inn.data_bytes + 3 * n,
            max_degree: graph.max_degree.saturating_add(inn.max_degree),
            directed: false,
            kept: false,
            held: 0,
            opened: 0,
            inn: None,
            ..graph.clone()
        };
        let undirected = op.undirected();
        let kernel = Self::of(&undirected, &both, threads, Tier::Compressed);
        let index = index_bytes_bound(n, both.entries, both.data_bytes).unwrap_or(u64::MAX);
        let tasks = n.div_ceil(MERGE_GRAIN).max(1);
        // The entry and byte offsets (16 per node), the data, the index while it is
        // built, and a task's three lists on each thread; then the data, the index, and
        // its parse beside it (`run::project`).
        let merging = 16 * (n + 1)
            + both.data_bytes
            + index
            + (threads.get() as u64).min(tasks) * union_lists(graph, inn);
        Self {
            projection: both.data_bytes.saturating_add(index.saturating_mul(3)),
            merging,
            data: graph.data_bytes + inn.data_bytes,
            ..kernel
        }
    }

    /// The state: the per-node arrays, the sets, the raw copy and the projection.
    pub fn state(&self) -> u64 {
        self.nodes * self.per_node + self.sets + self.raw + self.projection
    }

    /// The most the run reserves: the smallest budget that fits (P-14).
    pub fn peak(&self) -> u64 {
        (self.state() + self.buffers).max(self.merging)
    }
}

/// The most one task of a merge holds for a node: both its lists and their union, with
/// the decoders' slack (`adjacency/merge.rs`, `unions`).
fn union_lists(graph: &Graph, inn: InLists) -> u64 {
    (u64::from(graph.max_degree) + u64::from(inn.max_degree)) * 8 + 32
}

/// `cost` with the readers of a stream (`CompressedStream`, the streamed regime) in place
/// of decode readers, and their window: half of what `budget` leaves beside the open
/// file, the state and the readers' smallest size, shared among them.
pub(super) fn streamed(mut cost: Cost, graph: &Graph, budget: u64) -> (Cost, usize) {
    let batch = Settings::default().batch_entries;
    let each = |window| {
        CompressedStream::reader_bytes(
            graph.nodes,
            graph.entries,
            graph.data_bytes,
            graph.max_degree,
            window,
            batch,
        )
    };
    // What the readers hold besides their windows comes first.
    let fixed = cost.readers.saturating_mul(each(0));
    let left = budget
        .saturating_sub(graph.held.saturating_add(cost.state()))
        .saturating_sub(fixed);
    let readers = usize::try_from(cost.readers).unwrap_or(usize::MAX);
    let window = CompressedStream::window_for(left, readers);
    cost.buffers = cost.readers.saturating_mul(each(window));
    (cost, window)
}

/// Bytes of a `NodeSet` of `n` nodes: a word per 64 nodes, and a summary word per 64
/// words (`edge_map::node`).
fn node_set_bytes(n: u32) -> u64 {
    let words = u64::from(n).div_ceil(64);
    (words + words.div_ceil(64)) * 8
}

/// The most one decode reader of the framework holds (`source.rs`, `DecodeReader`) on
/// lists of `graph` whose longest has `max_degree` entries: its usual batch and, while
/// it grows for a long list, the new buffer beside the old, each with the ends of up to
/// a block's lists.
fn reader_bytes(graph: &Graph, max_degree: u32) -> u64 {
    // The decoders' slack (`decode.rs`, `SLACK`).
    const SLACK: usize = 3;
    // A batch holds no more entries than the graph has.
    let entries = usize::try_from(graph.entries).unwrap_or(usize::MAX);
    let usual = Settings::default().batch_entries.min(entries) + SLACK;
    let longest = usual.max((max_degree as usize).min(entries) + SLACK);
    let lists = (block_nodes(graph.nodes) as usize).max(FRONTIER_GRAIN);
    (Batch::bytes_for(usual, lists) + Batch::bytes_for(longest, lists)) as u64
}

/// What `Plan::push_with` holds for the long lists of one wave: their copy (no more
/// entries than the longest list, or `WAVE`), and a range and a result per part.
fn long_lists(graph: &Graph) -> u64 {
    let entries = u64::from(graph.max_degree).max(WAVE as u64);
    let parts = 2 * entries / PART_ENTRIES as u64 + 1;
    let part = size_of::<(usize, Range<usize>)>() + size_of::<Option<(u64, Work)>>();
    4 * entries + parts * part as u64
}

/// Nodes per reduction block, as the framework cuts them (`edge_map::block_nodes`).
fn block_nodes(n: u32) -> u32 {
    n.div_ceil(4096).next_power_of_two().clamp(64, 4096)
}

/// Whether the raw copy and the state fit `budget` with the margin of [`RAW_SHARE`].
pub(super) fn fits_with_margin(peak: u64, budget: u64) -> bool {
    u128::from(peak) * u128::from(RAW_SHARE.1) <= u128::from(budget) * u128::from(RAW_SHARE.0)
}

/// Whether `graph` has a raw copy: its offsets in one segment, and every list within
/// one part of the targets (`RawCopy`).
pub(super) fn raw_fits(graph: &Graph) -> bool {
    8 * (u64::from(graph.nodes) + 1) <= MAX_ALLOCATION_BYTES
        && u64::from(graph.max_degree) <= RawCopy::PART_ENTRIES
}

/// Half of the memory free now (P-11).
pub(super) fn default_budget(memory: Option<SystemMemory>) -> u64 {
    memory.map_or(UNKNOWN_FREE_BUDGET, |m| m.available() / 2)
}

/// Threads for `graph`, at most `cap`: one per task of the framework's partition
/// (`Settings::chunk_entries`), so that no thread starts without work.
pub(super) fn threads(graph: &Graph, cap: NonZeroUsize) -> NonZeroUsize {
    let tasks = graph
        .entries
        .div_ceil(Settings::default().chunk_entries)
        .max(1);
    NonZeroUsize::new(cap.get().min(usize::try_from(tasks).unwrap_or(usize::MAX)))
        .unwrap_or(NonZeroUsize::MIN)
}

/// The advice for a phase in `regime` (ADR 0029): a graph that fits is warmed; a phase
/// of random access only (`random`) whose working set exceeds what the budget leaves
/// (`room`) gets `MADV_RANDOM`; a stream's phase is shown as read in order, the advice its
/// source gives itself before scans; a phase that scans, alone or between frontiers, keeps
/// the kernel's read-ahead; a stream reads in order. Every kernel of this crate scans,
/// so only the first, the second and the last case occur for them.
pub fn advice(random: bool, regime: Regime, working_set: u64, room: u64) -> AccessHint {
    match regime {
        Regime::InMemory => AccessHint::WillNeed,
        // The stream advises its own reads, by phase (`CompressedStream`).
        Regime::Streamed => AccessHint::Sequential,
        _ if random && working_set > room => AccessHint::Random,
        _ => AccessHint::Normal,
    }
}
