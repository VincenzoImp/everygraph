// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The cost model: the memory a call reserves, from its entry's counted work
//! (`everygraph_kernels::operation::Work`), the builders of the representations it needs
//! (`crate::represent`), and what the framework holds for any kernel: the readers'
//! buffers and the drivers' partial values.
//!
//! **Memory** is an upper bound of what the run reserves against its budget, and of what
//! the open graph file holds beside it ([`Graph::held`](super::Graph::held)), when every
//! holder of the entry has a bound (`Bound::Exact`, `Bound::Upper`, or the least of
//! `Bound::Spillable`, which takes more only when the budget has room). A frontier is
//! bounded by the nodes it can hold, with the moment its buffer moves (`SegVec`'s growth
//! keeps the old buffer and the new one). The readers' buffers are the edge-map
//! framework's decode batches, one per worker. The bound is checked against
//! `Budget::peak` on the oracle corpus for every entry (`tests/planner.rs`).
//!
//! The memory is a list of holders ([`Holder`]), each with its bytes and the kind of
//! its bound: the peak is their sum ([`Cost::at_peak`]).

use std::num::NonZeroUsize;
use std::ops::Range;

use everygraph_core::{AccessHint, MAX_SEGMENT_BYTES, Rounding, SystemMemory};
use everygraph_format::adjacency::Batch;
use everygraph_kernels::edge_map::{
    Compressed, Error, FRONTIER_GRAIN, PART_ENTRIES, RUN_ENTRIES, Raw, Settings, Work as Done,
};
use everygraph_kernels::operation::{Access, Bound, Call, Counts, Needs, Rep, Shape, Times};

use super::{Graph, Holder, InLists, Kind, Regime, Supply, Tier};
use crate::represent::{self, Built};

/// The default budget where free memory is not known (placeholder, as the CLI's).
const UNKNOWN_FREE_BUDGET: u64 = 8_000_000_000;
/// The raw copy is built only if it and the state take at most this share of the
/// budget, so that the rest of the session keeps room: a margin chosen, not measured.
const RAW_SHARE: (u64, u64) = (9, 10);

// ---- Memory -------------------------------------------------------------------------

/// The memory of one call on one graph, its phase and how it reads.
#[derive(Clone, Debug)]
pub(super) struct Cost {
    /// The phase's name: the operation's.
    pub phase: &'static str,
    /// What the kernel does, for `explain`.
    pub step: &'static str,
    /// How it reads.
    pub access: Access,
    /// Nodes.
    pub nodes: u64,
    /// The kernel's holders, as its entry declares them, and the drivers' partial
    /// values.
    pub kernel: Vec<Holder>,
    /// The readers' buffers (P-14's fixed buffers), and the buffers of a build inside the
    /// kernel's phase.
    pub buffers: u64,
    /// The readers at once that `buffers` holds.
    pub readers: u64,
    /// The raw copy of the adjacency, decoded into the budget.
    pub raw: Holder,
    /// In-lists built from the out-lists, held beside the kernel's state.
    pub inn: Holder,
    /// The undirected projection merged in memory, held beside the kernel's state.
    pub projection: Holder,
    /// The most the builds hold before the kernel starts.
    pub building: Holder,
    /// Bytes of the result kept in the graph file.
    pub output: u64,
    /// The most the page backend adds to the arrays above by rounding their blocks to
    /// whole pages (`Rounding::most`), as the ledger counts them.
    pub pages: u64,
    /// Bytes of the compressed data parts the run reads from the file.
    pub data: u64,
    /// The kernel's passes over the lists.
    pub passes: Times,
    /// The first holder without a bound, and the purposes its reservations are made
    /// under; `None` when [`peak`](Self::peak) bounds what the run reserves.
    pub unknown: Option<(&'static str, &'static [&'static str])>,
    /// The most the spillable holders write to scratch.
    pub scratch: u64,
    /// The representations the run may build first, with their counted work: the raw
    /// copy of the raw tier (built unless the session holds it), in-lists, the
    /// projection.
    pub builds: Vec<(Rep, Built)>,
}

/// Where a plan takes the in-lists and the projection from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Supplies {
    /// The in-lists of a directed graph, when the run reads them.
    pub inn: Option<Supply>,
    /// The undirected projection of a directed graph, when the run reads it.
    pub projection: Option<Supply>,
}

impl Cost {
    /// The cost of `call`, which `needs` what it says, on `graph` on `threads` threads,
    /// reading `tier`, with the in-lists and the projection of `supplies`.
    pub fn of(
        call: &Call,
        needs: &Needs,
        graph: &Graph,
        threads: NonZeroUsize,
        tier: Tier,
        supplies: Supplies,
        pages: Rounding,
    ) -> Self {
        let t = threads.get();
        let in_counts = graph
            .inn
            .unwrap_or_else(|| represent::in_lists_bound(graph));
        let built = |rep: Rep| (represent::built(rep).work)(graph, t, in_counts);
        let inn_held = match supplies.inn {
            Some(Supply::Build | Supply::Held) => Holder::held(Rep::InLists, &built(Rep::InLists)),
            _ => Holder::none(Rep::InLists),
        };
        let mut builds = Vec::new();
        if supplies.inn == Some(Supply::Build) {
            builds.push((Rep::InLists, built(Rep::InLists)));
        }
        // The in-lists are built in three arrays: offsets, targets and a block's lists
        // (`represent::transpose`).
        let transposing = builds.first().map_or(0, |(_, b)| b.peak + pages.most(3));
        let file_inn = graph.inn.filter(|_| supplies.inn == Some(Supply::File));
        let mut cost = if let Some(supply) = supplies.projection {
            let both = represent::projection_graph(graph, in_counts);
            let kernel = Self::lists(call, needs, &both, threads, Tier::Compressed, None, pages);
            let merge = built(Rep::Projection);
            let mut merging = 0;
            if supply == Supply::Build {
                merging = inn_held.bytes + merge.peak;
                builds.push((Rep::Projection, merge));
            }
            Self {
                inn: inn_held,
                projection: Holder::held(Rep::Projection, &merge),
                building: Holder::building(transposing.max(merging), &builds),
                data: graph.data_bytes + file_inn.map_or(0, |i| i.data_bytes),
                ..kernel
            }
        } else {
            let read = tier == Tier::Compressed && supplies.inn.is_some();
            let inn = read.then(|| file_inn.unwrap_or(in_counts));
            let mut cost = Self::lists(call, needs, graph, threads, tier, inn, pages);
            if read {
                cost.inn = inn_held;
                cost.building = Holder::building(transposing, &builds);
                cost.data += file_inn.map_or(0, |i| i.data_bytes);
                if needs.reads(Rep::Degrees) {
                    cost.buffers += represent::projection_degrees_buffers(graph, t, in_counts);
                    // The degrees in the projection: one array.
                    cost.pages += pages.most(1);
                }
            }
            cost
        };
        cost.builds.extend(builds);
        // A build without a bound leaves the plan without one.
        let build = cost
            .builds
            .iter()
            .find(|(_, b)| b.bound == Bound::Unknown)
            .map(|(rep, _)| (represent::built(*rep).step, &[][..]));
        cost.unknown = cost.unknown.or(build);
        cost
    }

    /// The cost of `call` on the out-lists of `graph`, and on the in-lists `inn` when it
    /// reads them.
    fn lists(
        call: &Call,
        needs: &Needs,
        graph: &Graph,
        threads: NonZeroUsize,
        tier: Tier,
        inn: Option<InLists>,
        pages: Rounding,
    ) -> Self {
        let n = u64::from(graph.nodes);
        let counts = Counts {
            nodes: graph.nodes,
            entries: graph.entries,
            max_degree: graph.max_degree,
            directed: graph.directed,
            in_lists: inn.is_some(),
            repeats: graph.repeats && needs.reads(Rep::Events),
            workers: threads.get() as u64,
        };
        let work = call.work(&counts);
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
        let access = work.access();
        let pieces = if access == Access::Mixed { runs } else { 0 };
        let workers = (threads.get() as u64).min(tasks.max(pieces).max(1));
        // A plan of the out-lists and one of the in-lists each keep their readers.
        let reader = match tier {
            Tier::Compressed => {
                reader_bytes(graph, graph.max_degree)
                    + inn.map_or(0, |i| reader_bytes(graph, i.max_degree))
            }
            Tier::Raw => 0,
        };
        let mut builds = Vec::new();
        if tier == Tier::Raw {
            let none = InLists {
                data_bytes: 0,
                max_degree: 0,
            };
            builds.push((
                Rep::Raw,
                (represent::built(Rep::Raw).work)(graph, threads.get(), none),
            ));
        }
        let raw = builds.first().map_or_else(
            || Holder::none(Rep::Raw),
            |(_, b)| Holder::held(Rep::Raw, b),
        );
        // The raw copy's offsets and parts (`Raw::decode`).
        let raw_blocks = if raw.bytes > 0 {
            1 + graph.entries.div_ceil(Raw::PART_ENTRIES)
        } else {
            0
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
            let result = size_of::<Option<(u64, Done)>>()
                .max(size_of::<Option<Result<(u64, Done), Error>>>());
            let run = 2 * result + size_of::<Range<usize>>() + 4 + 8;
            let group = result + 3 * size_of::<usize>();
            partials += runs * run as u64 + groups * group as u64;
        }
        let output = call.result(Shape {
            directed: graph.directed,
            in_lists: inn.is_some(),
        });
        let mut kernel: Vec<Holder> = work
            .holders
            .iter()
            .map(|h| Holder::of(h, &counts))
            .collect();
        kernel.push(Holder::new("partial values", partials, Kind::Upper));
        Self {
            phase: call.name(),
            access,
            nodes: n,
            kernel,
            buffers: work.readers * workers * reader,
            readers: work.readers * workers * (1 + u64::from(inn.is_some())),
            raw,
            inn: Holder::none(Rep::InLists),
            projection: Holder::none(Rep::Projection),
            building: Holder::building(0, &[]),
            // A kept column, and the validity of a nullable one, is read into an array.
            output: output.bytes(graph.nodes) + pages.most(2 * output.columns.len() as u64),
            pages: pages.most(work.blocks(&counts, pages.from) + raw_blocks),
            data: graph.data_bytes,
            passes: work.times(),
            unknown: work
                .holders
                .iter()
                .find(|h| h.bound == Bound::Unknown)
                .map(|h| (h.name, h.purposes)),
            scratch: work
                .holders
                .iter()
                .map(|h| h.scratch(&counts))
                .fold(0, u64::saturating_add),
            builds,
            step: work.step,
        }
    }

    /// Whether [`peak`](Self::peak) bounds what the run reserves.
    pub fn bounded(&self) -> bool {
        self.unknown.is_none()
    }

    /// The kernel's holders, their least bytes.
    pub fn kernel_bytes(&self) -> u64 {
        self.kernel.iter().map(|h| h.bytes).sum()
    }

    /// What the spillable holders take beyond their least when the budget has room.
    pub fn more(&self) -> u64 {
        self.kernel
            .iter()
            .map(|h| match h.kind {
                Kind::Spillable(most) => most - h.bytes,
                _ => 0,
            })
            .sum()
    }

    /// The state: the kernel's, the raw copy and the representations built, with the
    /// pages their arrays are rounded to.
    pub fn state(&self) -> u64 {
        self.kernel_bytes() + self.raw.bytes + self.inn.bytes + self.projection.bytes + self.pages
    }

    /// The most the run reserves: the smallest budget that fits (P-14).
    pub fn peak(&self) -> u64 {
        self.at_peak().iter().map(|h| h.bytes).sum()
    }

    /// What the run holds at its peak: the builds before the kernel starts, when they
    /// hold more than the kernel's phase; else the kernel's holders, the readers'
    /// buffers, the representations it reads, and the pages their arrays are rounded to.
    /// A holder without a bound is always in it.
    pub fn at_peak(&self) -> Vec<Holder> {
        if self.building.bytes > self.state() + self.buffers {
            // A kernel's holder without a bound holds nothing yet, and may hold anything
            // later.
            let unbounded = self.kernel.iter().filter(|h| h.kind == Kind::Unbounded);
            return std::iter::once(self.building)
                .chain(unbounded.map(|h| Holder { bytes: 0, ..*h }))
                .collect();
        }
        let mut holders = self.kernel.clone();
        holders.extend(
            [
                Holder::new("read buffers", self.buffers, Kind::Upper),
                self.raw,
                self.inn,
                self.projection,
                Holder::new("page rounding", self.pages, Kind::Upper),
            ]
            .into_iter()
            .filter(|h| h.bytes > 0),
        );
        holders
    }
}

/// `cost` with the readers of a stream (`Compressed::streamed`, the streamed regime) in place
/// of decode readers, and their window: half of what `budget` leaves beside the open
/// file, the state and the readers' smallest size, shared among them.
pub(super) fn streamed(mut cost: Cost, graph: &Graph, budget: u64) -> (Cost, usize) {
    let batch = Settings::default().batch_entries;
    let each = |window| {
        Compressed::reader_bytes(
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
    let window = Compressed::window_for(left, readers);
    cost.buffers = cost.readers.saturating_mul(each(window));
    (cost, window)
}

/// The most one decode reader of the framework holds (`compressed.rs`, `DecodeReader`) on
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

/// Nodes per reduction block, as the framework cuts them (`edge_map::block_nodes`).
fn block_nodes(n: u32) -> u32 {
    n.div_ceil(4096).next_power_of_two().clamp(64, 4096)
}

/// Whether the raw copy and the state fit `budget` with the margin of [`RAW_SHARE`].
pub(super) fn fits_with_margin(peak: u64, budget: u64) -> bool {
    u128::from(peak) * u128::from(RAW_SHARE.1) <= u128::from(budget) * u128::from(RAW_SHARE.0)
}

/// Whether the state a call that `needs` what it says holds on `graph` is in one
/// segment: one value per node, and one weight per entry when it reads them. Only
/// wasm32 limits it (ADR 0002).
pub(super) fn one_segment(graph: &Graph, needs: &Needs) -> bool {
    let weighted = needs.reads(Rep::Events) || needs.reads(Rep::Property);
    8 * (u64::from(graph.nodes) + 1) <= MAX_SEGMENT_BYTES
        && (!weighted || graph.entries.saturating_mul(8) <= MAX_SEGMENT_BYTES)
}

/// Whether `graph` has a raw copy: its offsets in one segment, and every list within
/// one part of the targets (`Raw`). Only wasm32 limits either (ADR 0002).
pub(super) fn raw_fits(graph: &Graph) -> bool {
    8 * (u64::from(graph.nodes) + 1) <= MAX_SEGMENT_BYTES
        && u64::from(graph.max_degree) <= Raw::PART_ENTRIES
}

/// Half of the memory free now (P-11).
pub fn default_budget(memory: Option<SystemMemory>) -> u64 {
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
        // The stream advises its own reads, by phase (`Compressed::streamed`).
        Regime::Streamed => AccessHint::Sequential,
        _ if random && working_set > room => AccessHint::Random,
        _ => AccessHint::Normal,
    }
}
