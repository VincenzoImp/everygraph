// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The edge-map framework (DESIGN D12, ADR 0012). A kernel body is written once, as a
//! closure over one node and its list. It runs over every [`Source`]: raw arrays, the
//! compressed format in the heap, memory-mapped or streamed, and filtered views of
//! either. It runs in many short calls.
//!
//! # Drivers
//!
//! A [`EdgeMap`] binds a source to the work partition and to a pool of per-worker readers.
//! Its drivers call the body:
//!
//! - [`EdgeMap::scan`] calls it for every node that passes a filter, with the node's list
//!   (pull, scan-shaped). Lists are decoded or read in batches of about
//!   [`Settings::batch_entries`] entries before the body runs on them. A compressed
//!   source decodes only the records of the nodes that pass.
//! - [`EdgeMap::vertices`] calls it for every node, with its degree, without its list.
//! - [`EdgeMap::scan_until`] is a scan whose body reads each list from its start, in
//!   pieces, and may stop early (bottom-up BFS stops at the first parent). A compressed
//!   source then decodes a prefix of each list, and the rest only when the body asks.
//! - [`EdgeMap::frontier`] calls it for the nodes of a frontier, with their lists, by random
//!   access (push, traversal-shaped). Consecutive nodes are decoded together. If
//!   [`Settings::prefetch`] is set, the frontier's byte ranges are advised first.
//!   [`EdgeMap::frontier_serial_with`] runs on the calling thread. `EdgeMap::frontier_set`
//!   reads the frontier straight from a [`NodeSet`], in tasks cut by its marked words;
//!   `EdgeMap::push_set` may also cut a long list into parts that run in parallel, for
//!   bodies whose updates commute.
//!
//! The body of a scan receives a [`Row`]: the node, its list, and the list's first entry,
//! which indexes per-entry columns (weights) with [`Row::entries`]. It receives a
//! [`Worker`] too: the kernel's per-worker scratch ([`EdgeMap::scan_with`]), and random
//! access to the list of another node ([`ListAccess::get`]).
//!
//! The body writes per-node outputs through `out`, any [`Split`]: a `&mut [T]` of one
//! value per node, or a tuple of them. Each task gets the part of `out` for its own
//! nodes, indexed from 0, so the writes need no atomics. A body returns `()`, or
//! [`ControlFlow<Error>`] if it can fail ([`Flow`]): an error stops the pass, and the
//! driver returns it.
//!
//! # Frontiers and buckets
//!
//! Above the drivers, the frontier layer holds the loops of the frontier kernels:
//!
//! - a [`Frontier`] holds the nodes of a round in a node set and collects those of the
//!   next in another; [`Frontier::rounds`] runs a round and swaps the two, while the
//!   rounds have nodes;
//! - a [`Traversal`] takes steps that push along out-lists or pull along in-lists, as
//!   the frontier's size favours, for kernels whose answer is the same either way;
//! - [`Buckets`] order nodes by an integer key that goes down (peeling, bucketed
//!   shortest paths), and [`Buckets::pop`] makes the nodes of the smallest key a
//!   frontier.
//!
//! [`NodeCells::unite`] is the union-find of the kernels that join components.
//!
//! # Nodes
//!
//! A plan exists only inside [`EdgeMap::with`]. Its node ids are [`Node`]s of its own
//! brand. Every list is checked to be in range when it is decoded or read. Per-node state
//! made from the plan ([`PerNode`], [`NodeCells`], [`NodeSet`]) is indexed by these nodes
//! without bounds checks. Module `node` gives the proof.
//!
//! # Determinism
//!
//! Every driver returns a reduction: a [`Reduce`] value that the body adds to through
//! `&mut A`. The result does not depend on the thread count, the chunk size, the batch
//! size or the source (DESIGN D14):
//!
//! - **Reduction blocks.** The nodes are cut into fixed blocks of at most
//!   [`EdgeMap::block_nodes`] nodes, which end early past the entries of four times that
//!   many nodes of average degree: a function of the graph's offsets alone, the same for every source.
//!   One worker adds the values of one block in node order, from [`Reduce::ZERO`]. The
//!   calling thread then adds the blocks' values in block order. A parallel task holds
//!   whole blocks (about [`Settings::chunk_entries`] entries). So no reduction follows a
//!   task, a batch or a thread, and a block of hubs is no longer than its share of the
//!   entries and one list (GBBS and Ligra cut their tasks by edges too).
//! - **Frontiers.** [`EdgeMap::frontier`] cuts the frontier into groups of
//!   [`FRONTIER_GRAIN`] nodes, and each group into runs of about [`RUN_ENTRIES`] entries
//!   by the degrees of its nodes. `EdgeMap::frontier_set` cuts a set into tasks of
//!   `TASK_WORDS` marked words, each a frontier of its own. `EdgeMap::push_set` also makes
//!   a list of more than [`PART_ENTRIES`] entries a run of its own, read after the
//!   tasks, cut into parts at multiples of [`PART_ENTRIES`]. The cuts depend on the
//!   frontier and the degrees alone; the values of parts, runs, groups and tasks add in
//!   frontier order, the long lists of `EdgeMap::push_set` last.
//! - **Outputs.** The one task that owns a node writes its outputs.
//! - **Lists are whole**, except in the parts of `EdgeMap::push_set` and the pieces of
//!   [`EdgeMap::scan_until`]. A batch, a read buffer or a task never cuts a list. So a
//!   node's own sum over its list runs in one call of the body.
//! - **Floats.** A body's own sums start from `+0.0`; `Iterator::sum` starts from
//!   `-0.0`. A body with several lanes (the four of the `PageRank` gather)
//!   fixes their number in its code, not by target feature. No result goes through
//!   `f64::max`, which may return either zero. A pull and a push form of one kernel add
//!   in different orders, so they are not interchangeable.
//! - **Global scalars** (a dangling mass, a residual, a total) reduce into
//!   [`ExactSum`]: its value does not depend on how the values are grouped, so it does
//!   not rely on the reduction blocks either (`docs/research/sota-numerics.md`, R6).
//!   No float reduces through the blocks: there is no [`Reduce`] for `f32` or `f64`.
//!   The blocks are a choice of this version, cut by node count; integers and
//!   [`ExactSum`] give the same value however they are cut (DESIGN D14).
//! - **Views.** A [`View`] hands out the same lists, in the same ids, as a mask and
//!   materialized, so the two forms share their blocks too.
//!
//! Shared state that bodies change (atomics, [`NodeCells`]) is the kernel's affair. The
//! kernels of [`crate::proof`] give results that do not depend on the order in which racing
//! updates land.
//!
//! # Work counters
//!
//! [`EdgeMap::work`] counts the lists and entries that the drivers and [`ListAccess::get`]
//! handed to bodies. The counts depend only on the graph, the kernel and its filters,
//! if the filters read only state that is fixed during the step (BFS: a node's own
//! depth). A filter that reads state other tasks change (Afforest's giant component)
//! makes the counts vary, as the work does.
//!
//! # Memory
//!
//! The readers' buffers, the blocks' partial values, a frontier's runs and results, and
//! the copies and parts of its long lists are reserved against the plan's [`Memory`], and
//! a reader frees a buffer that a long list grew when it goes back to the pool. Some
//! small allocations are not counted: the task list (`O(n / block)`) and the pool
//! itself (one entry per worker). The no-OOM suite (`everygraph-memtest`) checks that
//! what is not counted does not grow with the graph.
//!
//! # `unsafe`
//!
//! This is the crate's `unsafe` module (CONTRIBUTING.md, "`unsafe`"). The brand and the
//! unchecked indexing are in `node.rs`. The drivers here turn the lists that a [`Source`]
//! guarantees into nodes. The sources state the guarantee in their `unsafe impl`: `Raw`
//! hands out slices of the arrays it checked once, borrowed or owned; `Compressed` the
//! lists of its decode batch, checked after each decode; a `View` each filtered list
//! from its reader's buffer, checked after it is written, or its `Raw` copy.
//!
//! Why safe code is not enough: kernels index per-node state with the targets of lists
//! many times per entry, and the compiler cannot see that they are in range. Each
//! source checks its lists once, in the memory it hands them out from, and a `Node<'g>`
//! carries the proof (a generative lifetime brand, as in `GhostCell`). The bounds checks
//! cost up to a third of the time of WCC on orkut at one thread (interleaved A/B against
//! `79446ebc88b2:lab/b1-core`, PR #202). `Raw` over a memory map relies also on the
//! invariant of `everygraph-io`'s `src/sys.rs`: no writer changes a mapped file.
//!
//! Miri test: `MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-ignore-leaks" cargo +nightly miri
//! test -p everygraph-kernels --lib edge_map::`, and `everygraph-memtest`'s `--test
//! readers` (the readers' heap against their reservations, on threads). The unit tests
//! drive `scan`, `scan_until`, `frontier`, `frontier_set`, `push_set`, `vertices` and
//! random access over `Raw` (borrowed, and owned in parts), `Compressed` (in memory,
//! and streamed in windows) and `View` (as a mask, and materialized) built in memory,
//! with a corrupt list. The brand's `compile_fail` doc tests run on nightly (`cargo +nightly test -p
//! everygraph-kernels --doc`), which checks their error code.

#![allow(unsafe_code)]

mod buckets;
mod compressed;
mod frontier;
mod node;
mod source;
mod view;

use std::error::Error as StdError;
use std::fmt;
use std::num::NonZeroUsize;
use std::ops::{ControlFlow, Range};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use everygraph_core::{
    ExactSum, InsufficientBudget, Memory, MemoryError, MemoryKind, NodeArray, ReadError,
    Reservation, SegVec, par,
};
use everygraph_format::adjacency::{DecodeError, FormatError};

pub use buckets::Buckets;
pub use compressed::{Compressed, CompressedReader};
pub(crate) use frontier::traversal_tasks;
pub use frontier::{Frontier, Traversal};
pub use node::{Node, NodeCells, NodeList, NodeSet, PerNode, ids};
pub use source::{Raw, Source};
pub use view::{View, ViewReader};

use node::{Brand, Taker, as_nodes};

/// Nodes of a frontier per group of [`EdgeMap::frontier`]: a group is cut into runs by
/// entries, and the frontier's partial reductions are taken over its runs.
pub const FRONTIER_GRAIN: usize = GRAIN.get();
const GRAIN: NonZeroUsize = NonZeroUsize::new(256).expect("non-zero");

/// The most that the tasks of the passes over `sets` node sets of the `nodes` nodes of a
/// graph hold, under "node set tasks": the list of tasks each set keeps (a start and a
/// sum per `TASK_WORDS` words of the set, and one more), and the values of the tasks of
/// one call of `EdgeMap::frontier_set` or `EdgeMap::push_set` with a sum of type `A`.
#[must_use]
pub fn set_tasks_bytes<A>(nodes: u32, sets: u64) -> u64 {
    sets * NodeSet::task_list_bytes(nodes)
        + NodeSet::task_bytes(nodes, size_of::<(Result<A, Error>, u64)>())
}

/// The group of [`EdgeMap::frontier_set`] over a set of at most this many nodes: no larger,
/// so that a level of a few nodes fills a buffer of a few nodes.
const SMALL_GROUP: usize = 16;

/// Which nodes a task over a node set reads, and takes out of the set.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Take {
    /// Reads every node, and takes it.
    All,
    /// Reads the nodes of at most [`PART_ENTRIES`] entries, and takes them; leaves the
    /// others ([`EdgeMap::push_set`]).
    Short,
    /// Reads every node, and takes none.
    Nothing,
}

/// Entries of a frontier run, about: a run of [`EdgeMap::frontier`] ends before the node
/// that would take it past this many entries (a node counts its degree plus one). A run
/// is one task, so a body that does little per entry keeps the work per task of a group
/// of [`FRONTIER_GRAIN`] nodes of degree up to 127: a fork costs more than such a body
/// (`frontier` on orkut, 300 nodes per call: PR #291).
pub const RUN_ENTRIES: usize = 1 << 15;

/// Entries of a part of a long list: `EdgeMap::push_set` cuts a list of more entries into
/// parts at multiples of it. `PASGAL` cuts lists at 1,024 entries, Parallel-KCore at 128
/// (`docs/research/sota-review-2026-11.md`, S3). Under Miri 64, so that a test graph
/// small enough to interpret still has lists of several parts.
pub const PART_ENTRIES: usize = PART.get();
const PART: NonZeroUsize = NonZeroUsize::new(if cfg!(miri) { 64 } else { 1024 }).expect("non-zero");

/// Groups of a frontier with long lists up to which their runs are cut on the calling
/// thread.
const CUT_ALONE: usize = 16;

/// Entries of the first piece of a list in [`EdgeMap::scan_until`], or all of them if the
/// list is shorter. A multiple of four, the codec's group of words.
pub const PREFIX: usize = 16;

/// How much longer each piece of [`EdgeMap::scan_until`] after the first ends than the one
/// before: a piece decoded past the entry a body stops at is at most this many times
/// what it read.
const GROWTH: usize = 4;

/// Fewest nodes in a full reduction block.
const MIN_BLOCK: u32 = 64;
/// Most nodes in a reduction block.
const MAX_BLOCK: u32 = 4096;
/// About this many full blocks per graph, between the two bounds.
const BLOCKS: u32 = 4096;
/// A reduction block ends early past the entries of this many full blocks of nodes of
/// average degree. Higher ends fewer blocks early: each block costs its start, a seek of
/// the source and a partial value. 4 keeps a block of hubs short on the graphs
/// measured (#531).
const HUB_BLOCKS: u32 = 4;

/// Entries of the long lists that `EdgeMap::push_set` holds copied out at a time, if the
/// longest list of the frontier is shorter: 256 KiB of nodes.
pub const WAVE: usize = 1 << 16;

/// The runs of a frontier ([`EdgeMap::frontier_with`]).
struct Cuts {
    /// Positions in the frontier, in order.
    runs: NodeArray<Range<usize>>,
    /// The number of runs of each group, in order.
    groups: Vec<usize>,
}

/// How the frontier drivers run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Runs in parallel, lists whole.
    Parallel,
    /// Runs and the parts of long lists in parallel.
    Parts,
    /// Runs on the calling thread, lists whole.
    Serial,
}

impl Mode {
    /// [`par::map_ranges`], or the same chunks in order on the calling thread.
    fn map_ranges<T: Send>(
        self,
        len: usize,
        grain: NonZeroUsize,
        f: impl Fn(Range<usize>) -> T + Send + Sync,
    ) -> Vec<T> {
        if self == Self::Serial {
            let g = grain.get();
            (0..len.div_ceil(g))
                .map(|i| f(i * g..((i + 1) * g).min(len)))
                .collect()
        } else {
            par::map_ranges(len, grain, f)
        }
    }
}

/// The values of `results` added in order, or the first error.
fn add_all<T: Reduce>(results: impl IntoIterator<Item = Result<T, Error>>) -> Result<T, Error> {
    results
        .into_iter()
        .try_fold(T::ZERO, |sum, x| x.map(|x| sum.add(x)))
}

/// A `u64` as an index into memory.
pub(crate) fn ix(x: u64) -> usize {
    usize::try_from(x).expect("an index into memory")
}

/// What a kernel meets when state is cut into segments: only on wasm32, for an array
/// above 1 GiB (ADR 0002), which the planner refuses first.
pub(super) const SEGMENTS: Error = Error::Invalid(
    "state of more than one segment: on this target an array above 1 GiB is cut into \
     segments, which the kernels do not read",
);

/// An array whose values may be in one segment: a [`NodeArray`], or a [`SegVec`].
pub trait Segmented {
    /// The values.
    type Item;
    /// The values as one slice, if they are in one segment.
    fn whole(&self) -> Option<&[Self::Item]>;
    /// The values as one mutable slice, if they are in one segment.
    fn whole_mut(&mut self) -> Option<&mut [Self::Item]>;
}

impl<T> Segmented for NodeArray<T> {
    type Item = T;
    fn whole(&self) -> Option<&[T]> {
        self.as_slice()
    }
    fn whole_mut(&mut self) -> Option<&mut [T]> {
        self.as_mut_slice()
    }
}

impl<T: Copy> Segmented for SegVec<T> {
    type Item = T;
    fn whole(&self) -> Option<&[T]> {
        self.as_slice()
    }
    fn whole_mut(&mut self) -> Option<&mut [T]> {
        self.as_mut_slice()
    }
}

/// The values of `v` as one slice, as the drivers take per-node state. An array is
/// always one slice on 64-bit targets (ADR 0002).
///
/// # Errors
///
/// [`Error::Invalid`] if `v` has more than one segment: on wasm32, above 1 GiB.
pub fn one_segment<V: Segmented>(v: &V) -> Result<&[V::Item], Error> {
    v.whole().ok_or(SEGMENTS)
}

/// As [`one_segment`], mutable.
///
/// # Errors
///
/// As [`one_segment`].
pub fn one_segment_mut<V: Segmented>(v: &mut V) -> Result<&mut [V::Item], Error> {
    v.whole_mut().ok_or(SEGMENTS)
}

/// Why a driver failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// Compressed records that do not decode to what the index says.
    Decode(DecodeError),
    /// A data part that does not belong to its index.
    Format(FormatError),
    /// A stream could not be read.
    Read(ReadError),
    /// The list of `node` names `target`, which is not a node of the graph: the input is
    /// corrupt.
    Target {
        /// The node whose list is corrupt.
        node: u32,
        /// The entry that is out of range.
        target: u32,
    },
    /// Arrays that are not a graph, or a column a kernel cannot use.
    Invalid(&'static str),
    /// A buffer does not fit in the memory budget.
    Memory(MemoryError),
    /// A weight or a cost that the kernel cannot use: negative, NaN or infinite
    /// (`docs/spec/graph-semantics.md` § 4.4). `entry` is its position in the column.
    Weight {
        /// The column: `weight`, or `out` and `inn` of a directed projection.
        column: &'static str,
        /// The position of the value in its per-entry column.
        entry: u64,
        /// The value.
        value: f64,
    },
    /// A parameter that the kernel cannot use: an empty seed set, a node that is not in
    /// the graph.
    Argument(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(e) => e.fmt(f),
            Self::Format(e) => e.fmt(f),
            Self::Read(e) => e.fmt(f),
            Self::Target { node, target } => write!(
                f,
                "the list of node {node} names {target}, which is not a node of the graph"
            ),
            Self::Invalid(what) => write!(f, "not a graph: {what}"),
            Self::Memory(e) => e.fmt(f),
            Self::Weight {
                column,
                entry,
                value,
            } => write!(
                f,
                "entry {entry} of `{column}` has weight {value}; a weight must be finite and \
                 not negative"
            ),
            Self::Argument(what) => f.write_str(what),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Decode(e) => Some(e),
            Self::Format(e) => Some(e),
            Self::Read(e) => Some(e),
            Self::Memory(e) => Some(e),
            Self::Target { .. } | Self::Invalid(_) | Self::Weight { .. } | Self::Argument(_) => {
                None
            }
        }
    }
}

impl From<DecodeError> for Error {
    fn from(e: DecodeError) -> Self {
        Self::Decode(e)
    }
}

impl From<ReadError> for Error {
    fn from(e: ReadError) -> Self {
        Self::Read(e)
    }
}

impl From<MemoryError> for Error {
    fn from(e: MemoryError) -> Self {
        Self::Memory(e)
    }
}

impl From<InsufficientBudget> for Error {
    fn from(e: InsufficientBudget) -> Self {
        Self::Memory(e.into())
    }
}

/// What a [`EdgeMap`] handed to kernel bodies: [`EdgeMap::work`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traversed {
    /// Lists, one per row handed out.
    pub lists: u64,
    /// Their entries: the edges traversed.
    pub entries: u64,
}

impl Reduce for Traversed {
    const ZERO: Self = Self {
        lists: 0,
        entries: 0,
    };
    fn add(self, other: Self) -> Self {
        Self {
            lists: self.lists + other.lists,
            entries: self.entries + other.entries,
        }
    }
}

/// How a [`EdgeMap`] cuts and reads. None of it changes a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Entries per parallel task, about. A task is at least one reduction block.
    pub chunk_entries: u64,
    /// Entries per decoded or read batch, about. A batch holds at least one list.
    pub batch_entries: usize,
    /// Advise the source of a frontier's byte ranges before it reads them: for cold or
    /// out-of-core storage. On a warm memory map it costs system calls for nothing.
    pub prefetch: bool,
    /// Run the tasks of every second scan in reverse order. Tasks run in any order
    /// already, so results do not change. On a stream larger than the page cache, the
    /// next scan then starts with the pages the last one read last, which are still
    /// cached (Grafu's "elevator" order, ASPLOS 2024).
    pub alternate: bool,
}

impl Default for Settings {
    /// Tasks of 2^16 entries and batches of 8,192 entries (FINDINGS § M1-13); no
    /// prefetch; scans in node order.
    fn default() -> Self {
        Self {
            chunk_entries: 1 << 16,
            batch_entries: 8192,
            prefetch: false,
            alternate: false,
        }
    }
}

/// A value the drivers add up in a fixed order: by reduction blocks, then blocks in
/// order (module documentation, "Determinism").
///
/// Implement it only for values whose sum does not depend on the grouping: integers,
/// [`ExactSum`], tuples of these. Never for a type that holds an `f32` or `f64`, a
/// newtype included: a float sum would change its bits with the cut of the blocks,
/// which is a choice of this version (DESIGN D14). `tools/lints.py --check`
/// refuses such an `impl` in a product crate.
pub trait Reduce: Send + Sized {
    /// The value of no nodes.
    const ZERO: Self;
    /// `self + other`.
    #[must_use]
    fn add(self, other: Self) -> Self;
}

impl Reduce for () {
    const ZERO: Self = ();
    fn add(self, (): Self) -> Self {}
}

macro_rules! reduce_by_add {
    ($($t:ty: $zero:expr),*) => {$(
        impl Reduce for $t {
            const ZERO: Self = $zero;
            #[inline]
            fn add(self, other: Self) -> Self {
                self + other
            }
        }
    )*};
}
reduce_by_add!(u32: 0, u64: 0);

impl Reduce for ExactSum {
    const ZERO: Self = Self::new();
    fn add(mut self, other: Self) -> Self {
        self.merge(&other);
        self
    }
}

impl<A: Reduce, B: Reduce> Reduce for (A, B) {
    const ZERO: Self = (A::ZERO, B::ZERO);
    #[inline]
    fn add(self, other: Self) -> Self {
        (self.0.add(other.0), self.1.add(other.1))
    }
}

/// Per-node outputs that can be cut between tasks: a slice of one value per node, a
/// tuple of such, or `()` for none.
pub trait Split: Send + Sized {
    /// The part of the first `mid` nodes, and the rest.
    fn split_at(self, mid: usize) -> (Self, Self);
}

impl Split for () {
    fn split_at(self, _: usize) -> (Self, Self) {
        ((), ())
    }
}

impl<T: Send> Split for &mut [T] {
    fn split_at(self, mid: usize) -> (Self, Self) {
        self.split_at_mut(mid)
    }
}

impl<A: Split, B: Split> Split for (A, B) {
    fn split_at(self, mid: usize) -> (Self, Self) {
        let (a0, a1) = self.0.split_at(mid);
        let (b0, b1) = self.1.split_at(mid);
        ((a0, b0), (a1, b1))
    }
}

/// The filter that passes every node.
#[must_use]
pub fn all(_: Node<'_>) -> bool {
    true
}

/// What the body of a scan or a frontier driver returns: `()`, or [`ControlFlow<Error>`]
/// for a body that can fail, as one that reads other lists through [`ListAccess::get`]. A body
/// that breaks with an error stops the pass: the driver calls no more bodies, and
/// returns the error (of several that broke at once, one of them).
pub trait Flow {
    /// Whether the body can break: a body that returns `()` costs no check.
    const FALLIBLE: bool;
    /// The error the body broke with.
    fn error(self) -> Option<Error>;
}

impl Flow for () {
    const FALLIBLE: bool = false;
    #[inline]
    fn error(self) -> Option<Error> {
        None
    }
}

impl Flow for ControlFlow<Error> {
    const FALLIBLE: bool = true;
    #[inline]
    fn error(self) -> Option<Error> {
        self.break_value()
    }
}

/// Whether a body of one driver call broke ([`Flow`]): set once, read before each body.
#[derive(Default)]
struct Stop(AtomicBool);

impl Stop {
    /// Whether bodies of a [`Flow`] `F` should no longer be called.
    #[inline]
    fn stopped<F: Flow>(&self) -> bool {
        F::FALLIBLE && self.0.load(Ordering::Relaxed)
    }

    /// Keeps the error of `flow`, if it broke, in `failed`, and stops the call.
    #[inline]
    fn check<F: Flow>(&self, flow: F, failed: &mut Option<Error>) {
        if let Some(e) = flow.error() {
            self.0.store(true, Ordering::Relaxed);
            failed.get_or_insert(e);
        }
    }
}

/// One node and its list, as a body receives them.
#[derive(Clone, Copy, Debug)]
pub struct Row<'r, 'g> {
    /// The node.
    pub node: Node<'g>,
    /// Its list.
    pub list: &'r [Node<'g>],
    /// The entries before the list, in node order.
    pub first_entry: u64,
}

impl Row<'_, '_> {
    /// The positions of the list's entries in a per-entry column (one value per entry,
    /// in node order): `&weights[row.entries()]` are the weights of the list.
    ///
    /// # Panics
    ///
    /// If the positions do not fit in memory on this target.
    #[must_use]
    pub fn entries(&self) -> Range<usize> {
        let first = ix(self.first_entry);
        first..first + self.list.len()
    }
}

/// What a body has besides its row: the kernel's per-worker scratch, and random access
/// to other lists. The two are separate fields, so a body can use both at once.
#[derive(Debug)]
pub struct Worker<'w, 'g, S: Source, W> {
    /// The scratch of this worker, made by the `init` of [`EdgeMap::scan_with`] or
    /// [`EdgeMap::frontier_with`] and kept from task to task of one call.
    pub scratch: &'w mut W,
    /// Random access to the lists of other nodes.
    pub lists: ListAccess<'w, 'g, S>,
}

/// Random access to lists from inside a body: [`Worker::lists`].
pub struct ListAccess<'w, 'g, S: Source> {
    reader: &'w mut Option<S::Reader>,
    /// What this task read, added to the plan's counters when the task ends: one shared
    /// counter per read would be taken by every worker at once.
    work: &'w mut Traversed,
    plan: &'w EdgeMap<'w, 'g, S>,
}

impl<S: Source> fmt::Debug for ListAccess<'_, '_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lists").finish_non_exhaustive()
    }
}

impl<'g, S: Source> ListAccess<'_, 'g, S> {
    /// The row of `v`, by random access, while the body's own row stays valid. It is
    /// decoded or read into a second reader of this worker.
    ///
    /// # Errors
    ///
    /// The list could not be read or is corrupt, or the reader does not fit in the
    /// budget.
    pub fn get(&mut self, v: Node<'g>) -> Result<Row<'_, 'g>, Error> {
        let plan = self.plan;
        let reader = match self.reader {
            Some(r) => r,
            None => self.reader.insert(plan.new_reader()?),
        };
        let (first_entry, list) = plan.source.list(reader, v.get())?;
        self.work.lists += 1;
        self.work.entries += list.len() as u64;
        // SAFETY: the source returns lists of its nodes only (`Source`'s contract).
        let list = unsafe { as_nodes(list) };
        Ok(Row {
            node: v,
            list,
            first_entry,
        })
    }
}

/// A reader of the pool, and the second reader for [`ListAccess::get`].
struct Slot<R> {
    reader: R,
    side: Option<R>,
}

/// A source with its work partition and its pool of readers: what the drivers run on.
/// Made by [`EdgeMap::with`]; `'g` is its brand (see [`Node`]).
pub struct EdgeMap<'s, 'g, S: Source> {
    source: &'s S,
    brand: Brand<'g>,
    block: u32,
    /// The most entries of a reduction block before its last list.
    block_entries: u64,
    /// The first node of each reduction block, then the node count: made by the first
    /// driver call, so that a call reads no offset to find its blocks.
    starts: OnceLock<NodeArray<u32>>,
    /// The first node and the first reduction block of each parallel task, in order,
    /// then the node count and the block count: a task holds whole blocks.
    tasks: Vec<(u32, u32)>,
    batch: usize,
    /// Lists per call of a reader, at most: a block, or a frontier run.
    lists: usize,
    prefetch: bool,
    alternate: bool,
    /// Scans run so far: [`EdgeMap::scans`], and [`Settings::alternate`].
    scans: AtomicU64,
    /// Readers that no task holds. A task takes one or makes one, and gives it back.
    pool: Mutex<Vec<Slot<S::Reader>>>,
    memory: Memory,
    /// [`Traversed`]: lists, entries.
    work: [AtomicU64; 2],
}

impl<S: Source> fmt::Debug for EdgeMap<'_, '_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Plan")
            .field("nodes", &self.source.nodes())
            .field("block", &self.block)
            .field("tasks", &(self.tasks.len() - 1))
            .field("batch", &self.batch)
            .finish_non_exhaustive()
    }
}

/// The most nodes in a reduction block of a graph of `n` nodes: about 4096 blocks of
/// that many, a power of two between 64 and 4096.
#[must_use]
pub fn block_nodes(n: u32) -> u32 {
    n.div_ceil(BLOCKS)
        .next_power_of_two()
        .clamp(MIN_BLOCK, MAX_BLOCK)
}

/// The most reduction blocks of a graph of `n` nodes, `⌈n / b⌉ + ⌈n / 4b⌉ − 1` for blocks
/// of at most `b` nodes ([`block_nodes`]), so at most `1.25 · ⌈n / b⌉`. Besides the last,
/// a block ends after `b` nodes, at most `⌊(n − 1) / b⌋` such blocks, or past
/// `4 · b · m / n` of the `m` entries, fewer than `n / 4b` such blocks. A driver call
/// holds one partial value per block.
#[must_use]
pub fn blocks(n: u32) -> u32 {
    let b = block_nodes(n);
    (n.div_ceil(b) + n.div_ceil(HUB_BLOCKS * b)).saturating_sub(1)
}

/// The most entries of a reduction block of `source` before its last list: those of
/// [`HUB_BLOCKS`] times [`block_nodes`] nodes of average degree.
fn block_entries(source: &impl Source) -> u64 {
    let n = source.nodes();
    let entries =
        u128::from(source.entries()) * u128::from(block_nodes(n)) * u128::from(HUB_BLOCKS);
    u64::try_from(entries.div_ceil(u128::from(n.max(1)))).unwrap_or(u64::MAX)
}

/// The end of the reduction block of `source` that starts at node `start`, whose list
/// starts at entry `at`, and the entry the end's list starts at. The block ends after
/// `block` nodes, or after the node whose list takes it past `most` entries, whichever
/// comes first. So a block of nodes of average degree holds them all, and a block of
/// hubs ends early. Counts of the index only: the blocks are the same for every source
/// of the graph.
fn block_end(source: &impl Source, block: u32, most: u64, start: u32, at: u64) -> (u32, u64) {
    let cap = start.saturating_add(block).min(source.nodes());
    let limit = at.saturating_add(most);
    let to = source.entry_offset(cap);
    if to <= limit {
        return (cap, to);
    }
    // The first node after `start` whose list starts past `limit`, by bisection: offsets
    // do not fall.
    let (mut lo, mut hi) = (start + 1, cap);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if source.entry_offset(mid) > limit {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    (
        lo,
        if lo == cap {
            to
        } else {
            source.entry_offset(lo)
        },
    )
}

/// Takes a value from `pool`, or makes one.
/// A value of no size (no scratch, the reader of [`Raw`]) is made, not pooled: frontier
/// runs are short, and every worker would take the one lock.
fn take<T>(pool: &Mutex<Vec<T>>, make: impl FnOnce() -> T) -> T {
    if size_of::<T>() == 0 {
        return make();
    }
    let taken = pool.lock().unwrap_or_else(PoisonError::into_inner).pop();
    taken.unwrap_or_else(make)
}

/// Gives a value back to `pool`.
fn give<T>(pool: &Mutex<Vec<T>>, value: T) {
    if size_of::<T>() == 0 {
        return;
    }
    pool.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(value);
}

impl<'s, S: Source> EdgeMap<'s, '_, S> {
    /// Cuts `source` into tasks and calls `f` with the plan. Readers are made when they
    /// are first needed, each reserved against `memory`.
    ///
    /// The plan, and every [`Node`] and per-node state made from it, exist only inside
    /// `f`. Their brand `'g` is new for each call, so the nodes of one plan cannot index
    /// the state of another. This compiles, inside one plan:
    ///
    /// ```
    /// # use std::sync::Mutex;
    /// # use std::sync::atomic::Ordering::Relaxed;
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, NodeList, Raw, Settings};
    /// # let (offsets, targets, values) = ([0_u64, 0], [0_u32; 0], [1.0_f64]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// # let leak = Mutex::new(None);
    /// let id = EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     let v = a.node(0).unwrap();
    ///     assert_eq!(a.per_node(&values).unwrap()[v], 1.0);
    ///     assert!(a.node_set(&m).unwrap().insert(v));
    ///     a.node_cells(&m).unwrap().store(v, v, Relaxed);
    ///     let mut list = NodeList::new(&m);
    ///     list.push(v).unwrap();
    ///     a.frontier(list.as_slice().unwrap(), |(): &mut (), _, _| ()).unwrap();
    ///     *leak.lock().unwrap() = Some(v.get());
    ///     v.get()
    /// });
    /// # assert_eq!(id, 0);
    /// ```
    ///
    /// Each of the following uses a node of plan `a` in plan `b`, or outside its plan,
    /// and does not compile:
    ///
    /// ```compile_fail,E0521
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
    /// # let (offsets, targets, values) = ([0_u64, 0], [0_u32; 0], [1.0_f64]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     let v = a.node(0).unwrap();
    ///     EdgeMap::with(&csr, &m, Settings::default(), |b| {
    ///         let _ = b.per_node(&values).unwrap()[v];
    ///     });
    /// });
    /// ```
    ///
    /// ```compile_fail,E0521
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
    /// # let (offsets, targets) = ([0_u64, 0], [0_u32; 0]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     let v = a.node(0).unwrap();
    ///     EdgeMap::with(&csr, &m, Settings::default(), |b| {
    ///         b.node_set(&m).unwrap().insert(v);
    ///     });
    /// });
    /// ```
    ///
    /// ```compile_fail,E0521
    /// # use std::sync::atomic::Ordering::Relaxed;
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
    /// # let (offsets, targets) = ([0_u64, 0], [0_u32; 0]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     let v = a.node(0).unwrap();
    ///     EdgeMap::with(&csr, &m, Settings::default(), |b| {
    ///         b.node_cells(&m).unwrap().store(v, v, Relaxed);
    ///     });
    /// });
    /// ```
    ///
    /// ```compile_fail,E0521
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{NodeList, EdgeMap, Raw, Settings};
    /// # let (offsets, targets) = ([0_u64, 0], [0_u32; 0]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     let mut list = NodeList::new(&m);
    ///     list.push(a.node(0).unwrap()).unwrap();
    ///     EdgeMap::with(&csr, &m, Settings::default(), |b| {
    ///         b.frontier(list.as_slice().unwrap(), |(): &mut (), _, _| ()).unwrap();
    ///     });
    /// });
    /// ```
    ///
    /// ```compile_fail,E0521
    /// # use std::sync::Mutex;
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
    /// # let (offsets, targets) = ([0_u64, 0], [0_u32; 0]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// # let leak = Mutex::new(None);
    /// EdgeMap::with(&csr, &m, Settings::default(), |a| {
    ///     *leak.lock().unwrap() = Some(a.node(0).unwrap());
    /// });
    /// ```
    ///
    /// ```compile_fail
    /// # use everygraph_core::Memory;
    /// # use everygraph_kernels::edge_map::{EdgeMap, Raw, Settings};
    /// # let (offsets, targets) = ([0_u64, 0], [0_u32; 0]);
    /// # let csr = Raw::new(&offsets, &targets).unwrap();
    /// # let m = Memory::unlimited();
    /// let v = EdgeMap::with(&csr, &m, Settings::default(), |a| a.node(0).unwrap());
    /// ```
    pub fn with<R>(
        source: &'s S,
        memory: &Memory,
        settings: Settings,
        f: impl for<'g> FnOnce(EdgeMap<'s, 'g, S>) -> R,
    ) -> R {
        f(EdgeMap::new(source, memory, settings))
    }

    /// As [`with`](Self::with), with two sources over the same nodes, such as the out-
    /// and the in-adjacency of a directed graph. The two plans share the brand `'g`, so
    /// a node of one indexes the state of the other.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] if the two sources do not have the same node count.
    pub fn with_pair<T: Source, R>(
        source: &'s S,
        other: &'s T,
        memory: &Memory,
        settings: Settings,
        f: impl for<'g> FnOnce(EdgeMap<'s, 'g, S>, EdgeMap<'s, 'g, T>) -> R,
    ) -> Result<R, Error> {
        if source.nodes() != other.nodes() {
            return Err(Error::Invalid("two adjacencies with different node counts"));
        }
        Ok(f(
            EdgeMap::new(source, memory, settings),
            EdgeMap::new(other, memory, settings),
        ))
    }
}

impl<'s, 'g, S: Source> EdgeMap<'s, 'g, S> {
    fn new(source: &'s S, memory: &Memory, settings: Settings) -> Self {
        let n = source.nodes();
        let (block, most) = (block_nodes(n), block_entries(source));
        let mut tasks = Vec::new();
        let (mut start, mut at, mut count) = (0, source.entry_offset(0), 0);
        while start < n {
            tasks.push((start, count));
            let limit = at.saturating_add(settings.chunk_entries.max(1));
            loop {
                (start, at) = block_end(source, block, most, start, at);
                count += 1;
                if start == n || at >= limit {
                    break;
                }
            }
        }
        tasks.push((n, count));
        Self {
            source,
            brand: Brand::default(),
            block,
            block_entries: most,
            starts: OnceLock::new(),
            tasks,
            batch: settings.batch_entries.max(1),
            lists: ix(block.into()).max(FRONTIER_GRAIN),
            prefetch: settings.prefetch,
            alternate: settings.alternate,
            scans: AtomicU64::new(0),
            pool: Mutex::new(Vec::new()),
            memory: memory.clone(),
            work: [AtomicU64::new(0), AtomicU64::new(0)],
        }
    }

    /// The source.
    #[must_use]
    pub fn source(&self) -> &'s S {
        self.source
    }

    /// Number of nodes.
    #[must_use]
    pub fn nodes(&self) -> u32 {
        self.source.nodes()
    }

    /// The most nodes in a reduction block, a function of the node count alone.
    #[must_use]
    pub fn block_nodes(&self) -> u32 {
        self.block
    }

    /// The number of reduction blocks.
    pub(crate) fn block_count(&self) -> u32 {
        self.tasks.last().map_or(0, |t| t.1)
    }

    /// What the drivers and [`ListAccess::get`] handed to bodies so far (module
    /// documentation, "Work counters").
    #[must_use]
    pub fn work(&self) -> Traversed {
        Traversed {
            lists: self.work[0].load(Ordering::Relaxed),
            entries: self.work[1].load(Ordering::Relaxed),
        }
    }

    /// The scans run so far: the passes over the lists, of every node or of those that
    /// pass a filter. A frontier is not a scan.
    #[must_use]
    pub fn scans(&self) -> u64 {
        self.scans.load(Ordering::Relaxed)
    }

    fn count(&self, work: Traversed) {
        self.work[0].fetch_add(work.lists, Ordering::Relaxed);
        self.work[1].fetch_add(work.entries, Ordering::Relaxed);
    }

    /// Node `id`, if it is one.
    #[must_use]
    pub fn node(&self, id: u32) -> Option<Node<'g>> {
        // SAFETY: `id` is below the node count, checked here.
        (id < self.nodes()).then(|| unsafe { Node::new_unchecked(id) })
    }

    /// The degree of `v`.
    #[must_use]
    pub fn degree(&self, v: Node<'g>) -> u32 {
        self.source.degree(v.get())
    }

    /// `values`, one per node, indexed by the plan's nodes without bounds checks.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] if `values` is shorter than the node count.
    pub fn per_node<'a, T>(&self, values: &'a [T]) -> Result<PerNode<'a, 'g, T>, Error> {
        PerNode::new(values, self.nodes())
            .ok_or(Error::Invalid("per-node values: fewer than the nodes"))
    }

    /// Cell `v` holding `v`, for every node: a union-find's parents.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if the cells do not fit in the budget.
    pub fn node_cells(&self, memory: &Memory) -> Result<NodeCells<'g>, Error> {
        NodeCells::identity(memory, self.nodes())
    }

    /// An empty list with room for every node of the plan, so that it holds any set of
    /// them without growing: a frontier.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if the list does not fit in the budget.
    pub fn node_list(&self, memory: &Memory) -> Result<NodeList<'g>, Error> {
        NodeList::with_room(memory, "node list", self.nodes())
    }

    /// The empty set of the plan's nodes.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if the set does not fit in the budget.
    pub fn node_set(&self, memory: &Memory) -> Result<NodeSet<'g>, Error> {
        NodeSet::empty(memory, self.nodes())
    }

    fn new_reader(&self) -> Result<S::Reader, Error> {
        self.source.reader(&self.memory, self.batch, self.lists)
    }

    /// Runs `f` with a slot of the pool, or a new one, and gives it back.
    fn with_slot<R>(
        &self,
        f: impl FnOnce(&mut Slot<S::Reader>) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let taken = if size_of::<S::Reader>() == 0 {
            None
        } else {
            self.pool
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop()
        };
        let mut slot = match taken {
            Some(slot) => slot,
            None => Slot {
                reader: self.new_reader()?,
                side: None,
            },
        };
        let result = f(&mut slot);
        self.source.idle(&mut slot.reader);
        if let Some(side) = &mut slot.side {
            self.source.idle(side);
        }
        if size_of::<S::Reader>() != 0 {
            give(&self.pool, slot);
        }
        result
    }

    /// Runs `task` on every task in parallel, each with its part of `out` and of the
    /// blocks' partial values, and adds the partial values in block order. With
    /// `backward`, the tasks are handed out from the last.
    fn run<O, A>(
        &self,
        out: O,
        backward: bool,
        task: impl Fn(&[u32], O, &mut [A]) -> Result<(), Error> + Sync,
    ) -> Result<A, Error>
    where
        O: Split,
        A: Reduce,
    {
        let starts = self.block_starts()?;
        let blocks = ix(self.block_count().into());
        // An accumulator can be large (two `ExactSum`s are 1.2 KB), and a block holds at
        // most 64 nodes below 2^18 nodes, with at most `blocks(n)` blocks.
        let _held = self.memory.reserve(
            "edge-map partial values",
            MemoryKind::Anonymous,
            (blocks as u64).saturating_mul(size_of::<A>() as u64),
        )?;
        let mut partials: Vec<A> = (0..blocks).map(|_| A::ZERO).collect();
        let mut pieces = Vec::new();
        let (mut out, mut rest) = (out, partials.as_mut_slice());
        for t in self.tasks.windows(2) {
            let (mine, others) = out.split_at(ix((t[1].0 - t[0].0).into()));
            let (sums, more) = rest.split_at_mut(ix((t[1].1 - t[0].1).into()));
            let task = &starts[ix(t[0].1.into())..=ix(t[1].1.into())];
            pieces.push((task, Some(mine), sums, Ok(())));
            (out, rest) = (others, more);
        }
        if backward {
            pieces.reverse();
        }
        par::for_each_chunk_mut(&mut pieces, NonZeroUsize::MIN, |_, chunk| {
            for (r, out, sums, result) in chunk.iter_mut() {
                *result = task(r, out.take().expect("one call each"), sums);
            }
        });
        if backward {
            pieces.reverse();
        }
        pieces.into_iter().try_for_each(|p| p.3)?;
        Ok(partials.into_iter().fold(A::ZERO, A::add))
    }

    /// [`scan_with`](Self::scan_with) without scratch.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with).
    pub fn scan<O, A, F>(
        &self,
        out: O,
        filter: impl Fn(Node<'g>) -> bool + Sync,
        body: impl Fn(&mut A, &mut O, usize, Row<'_, 'g>, &mut Worker<'_, 'g, S, ()>) -> F + Sync,
    ) -> Result<A, Error>
    where
        O: Split,
        A: Reduce,
        F: Flow,
    {
        self.scan_with(out, filter, || (), body)
    }

    /// Calls `body(acc, out, i, row, worker)` for every node with `filter(node)`, where
    /// `row` holds the node and its list, `out` is the task's part of the outputs, `i`
    /// the node's index in it, and `worker` the worker's scratch (made by `init`) and its
    /// random access. Returns the sum of the reduction blocks' `acc`. A body that can
    /// fail returns [`ControlFlow<Error>`] ([`Flow`]).
    ///
    /// `filter` is called once or twice per node: sources that decode or read (all but
    /// [`Raw`]) first check that it passes some node of a reduction block, and skip the
    /// block when it passes none. It may read state that the body changes, if the
    /// kernel's answer does not depend on when it sees the change.
    ///
    /// # Errors
    ///
    /// The lists could not be read or are corrupt, or a reader does not fit in the
    /// budget, or a body broke with an error. The outputs are then partly written.
    pub fn scan_with<O, A, W, F>(
        &self,
        out: O,
        filter: impl Fn(Node<'g>) -> bool + Sync,
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, &mut O, usize, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        O: Split,
        A: Reduce,
        W: Send,
        F: Flow,
    {
        self.scan_keep(out, filter, init, body).map(|(sum, _)| sum)
    }

    /// As [`scan_with`](Self::scan_with), and also returns the workers' scratch values,
    /// in no fixed order: about one per worker that ran a task, none if `W` has no size.
    /// A total that does not depend on the order of its parts ([`ExactSum`]) can be kept
    /// there, once per worker, instead of once per reduction block.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with).
    pub fn scan_keep<O, A, W, F>(
        &self,
        out: O,
        filter: impl Fn(Node<'g>) -> bool + Sync,
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, &mut O, usize, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<(A, Vec<W>), Error>
    where
        O: Split,
        A: Reduce,
        W: Send,
        F: Flow,
    {
        let scratch = Mutex::new(Vec::new());
        let stop = Stop::default();
        let backward = self.scans.fetch_add(1, Ordering::Relaxed) % 2 == 1 && self.alternate;
        self.run(out, backward, |starts, mut out, sums| {
            let task = span(starts);
            let mut w = take(&scratch, &init);
            let result = self.with_slot(|Slot { reader, side }| {
                self.source.begin_task(reader, task.clone());
                let (mut lists, mut entries, mut work) = (0, 0, Traversed::default());
                let mut failed = None;
                for (b, sum) in ranges(starts).zip(sums) {
                    let mut acc = A::ZERO;
                    let filter = |v| {
                        // SAFETY: the source asks only about nodes of `b` (`Source`'s
                        // contract), which is within the plan's nodes.
                        filter(unsafe { Node::new_unchecked(v) })
                    };
                    self.source
                        .scan(reader, b, filter, |v, first_entry, list| {
                            if stop.stopped::<F>() {
                                return;
                            }
                            // SAFETY: `v` is in `b` (`Source`'s contract).
                            let node = unsafe { Node::new_unchecked(v) };
                            // SAFETY: the source hands out lists of its nodes only.
                            let list = unsafe { as_nodes(list) };
                            lists += 1;
                            entries += list.len() as u64;
                            let row = Row {
                                node,
                                list,
                                first_entry,
                            };
                            let mut worker = Worker {
                                scratch: &mut w,
                                lists: ListAccess {
                                    reader: &mut *side,
                                    work: &mut work,
                                    plan: self,
                                },
                            };
                            let i = ix((v - task.start).into());
                            stop.check(body(&mut acc, &mut out, i, row, &mut worker), &mut failed);
                        })?;
                    *sum = acc;
                }
                self.count(work.add(Traversed { lists, entries }));
                failed.map_or(Ok(()), Err)
            });
            give(&scratch, w);
            result
        })
        .map(|sum| {
            let kept = scratch.into_inner().unwrap_or_else(PoisonError::into_inner);
            (sum, kept)
        })
    }

    /// Calls `body(acc, out, i, v, degree)` for every node `v`; as [`scan`](Self::scan)
    /// otherwise, without lists.
    ///
    /// # Errors
    ///
    /// None from the sources of this crate. The signature leaves room for a source that
    /// reads degrees from storage.
    pub fn vertices<O, A>(
        &self,
        out: O,
        body: impl Fn(&mut A, &mut O, usize, Node<'g>, u32) + Sync,
    ) -> Result<A, Error>
    where
        O: Split,
        A: Reduce,
    {
        self.run(out, false, |starts, mut out, sums| {
            let task = span(starts);
            for (b, sum) in ranges(starts).zip(sums) {
                let mut acc = A::ZERO;
                self.source.degrees(b, |v, d| {
                    // SAFETY: `v` is in `b` (`Source`'s contract), within the nodes.
                    let node = unsafe { Node::new_unchecked(v) };
                    body(&mut acc, &mut out, ix((v - task.start).into()), node, d);
                });
                *sum = acc;
            }
            Ok(())
        })
    }

    /// [`frontier_with`](Self::frontier_with) without scratch.
    ///
    /// # Errors
    ///
    /// As [`frontier_with`](Self::frontier_with).
    pub fn frontier<A, F>(
        &self,
        frontier: &[Node<'g>],
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, ()>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        F: Flow,
    {
        self.frontier_with(frontier, || (), body)
    }

    /// Calls `body(acc, row, worker)` for each node of `frontier`, with its list, decoded
    /// by random access. Returns the sum of the `acc` of each run, in frontier order
    /// (module documentation, "Frontiers"). A frontier of one run is done on the calling
    /// thread, so a level of a traversal with many small levels costs no fork-join.
    ///
    /// `frontier` should be increasing (a [`Frontier`]'s round, or a [`NodeList`] made by
    /// [`NodeSet::drain_into`]): then consecutive nodes are decoded together. That is
    /// needed for speed only: a frontier in any order is still read correctly and safely.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with).
    pub fn frontier_with<A, W, F>(
        &self,
        frontier: &[Node<'g>],
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        self.drive(
            frontier,
            Mode::Parallel,
            &Mutex::new(Vec::new()),
            init,
            body,
        )
    }

    /// As [`frontier`](Self::frontier), over the nodes of `set`, which it empties; the set
    /// holds at most `most` nodes. The set is cut into tasks of `TASK_WORDS` marked
    /// words ([`NodeSet::drain_tasks`]); a task takes the nodes of its words, in
    /// increasing order, and reads their lists in groups of [`FRONTIER_GRAIN`], as
    /// `frontier` does. So no pass lists the set before the lists are read: a level of a
    /// traversal is one fork-join, and its listing is spread over the workers.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with): the set is then empty. Or the tasks do not fit
    /// in the budget ([`set_tasks_bytes`] at most): the set is then unchanged.
    pub(crate) fn frontier_set<A, F>(
        &self,
        set: &mut NodeSet<'g>,
        most: u64,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, ()>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        F: Flow,
    {
        self.drive_set(set, most, Take::All, || (), body)
    }

    /// As [`frontier_set`](Self::frontier_set), with scratch, but a list of more than
    /// [`PART_ENTRIES`] entries is cut into parts at multiples of [`PART_ENTRIES`], and
    /// the parts run in parallel: so that a round of a few hubs runs on every thread. The
    /// tasks leave the nodes of such lists in the set; once they are done, those nodes
    /// are listed and read as one frontier, each list a run of its own, its parts a wave
    /// at a time (`drive`, [`Mode::Parts`]). Their values add after the tasks'. `body` is
    /// called once per part, with the part as `row.list` and the part's first entry as
    /// `row.first_entry`, and with scratch and random access of its own.
    ///
    /// A body may not assume that it is called once per node, that `row.list` is the
    /// whole list or its length the degree, or that its scratch holds what an earlier
    /// part of the same node left there. Its updates must commute (an atomic minimum,
    /// an atomic decrement), a write it makes once per node must give the same value
    /// from every part, and a value that another part of the same node changes may be
    /// read stale. k-core's peel and SSSP's relaxation are such bodies.
    ///
    /// # Errors
    ///
    /// As [`frontier_set`](Self::frontier_set), or the list of the long lists does not fit
    /// in the budget: the set is then empty.
    pub(crate) fn push_set<A, W, F>(
        &self,
        set: &mut NodeSet<'g>,
        most: u64,
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        self.drive_set(set, most, Take::Short, init, body)
    }

    /// The sum of `body` over the nodes of `task`, a task of a cut set
    /// ([`NodeSet::cut`]), read as [`frontier_set`](Self::frontier_set) reads them; with
    /// `take`, the task takes them out of the set.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with); the task still takes all its nodes.
    pub(crate) fn frontier_task<A, F>(
        &self,
        task: Taker<'_, 'g>,
        take: bool,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, ()>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        F: Flow,
    {
        let take = if take { Take::All } else { Take::Nothing };
        let scratch = Mutex::new(Vec::new());
        self.task_lists::<FRONTIER_GRAIN, _, _, _>(task, take, &scratch, &|| (), &body)
            .0
    }

    /// [`frontier_set`](Self::frontier_set) and [`push_set`](Self::push_set). Every
    /// group of every task takes its scratch from one pool, so no more scratch exists at
    /// once than there are workers.
    fn drive_set<A, W, F>(
        &self,
        set: &mut NodeSet<'g>,
        most: u64,
        take: Take,
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        let scratch = Mutex::new(Vec::new());
        let tasks = set.drain_tasks(
            most,
            |task| {
                // A group no longer than the set: a frontier of a few nodes fills no
                // buffer of `FRONTIER_GRAIN`.
                if most <= SMALL_GROUP as u64 {
                    self.task_lists::<SMALL_GROUP, _, _, _>(task, take, &scratch, &init, &body)
                } else {
                    self.task_lists::<FRONTIER_GRAIN, _, _, _>(task, take, &scratch, &init, &body)
                }
            },
            |a, b| Ok(a?.add(b?)),
        )?;
        let Some((sum, kept)) = tasks else {
            return Ok(A::ZERO);
        };
        let sum = sum.and_then(|sum| {
            if kept == 0 {
                return Ok(sum);
            }
            let mut long = NodeList::with_room(&self.memory, "edge-map long lists", 0)?;
            set.drain_into(&mut long)?;
            let long = self.drive(long.as_slice()?, Mode::Parts, &scratch, &init, &body)?;
            Ok(sum.add(long))
        });
        if sum.is_err() {
            set.clear();
        }
        sum
    }

    /// Reads the lists of the nodes of `task` that `take` reads, in groups of `N`
    /// ([`drive_set`](Self::drive_set)); returns their sum and the number of nodes left
    /// in the set. A body's error stops its task's reading, not the taking: the task's
    /// words end as `take` says. The other tasks still read all their lists, and the
    /// first error in task order is returned.
    fn task_lists<const N: usize, A, W, F>(
        &self,
        task: Taker<'_, 'g>,
        take: Take,
        scratch: &Mutex<Vec<W>>,
        init: &(impl Fn() -> W + Sync),
        body: &(impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync),
    ) -> (Result<A, Error>, u64)
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        let lists = |sum: Result<A, Error>, group: &[Node<'g>]| {
            sum.and_then(|s| Ok(s.add(self.drive(group, Mode::Parallel, scratch, init, body)?)))
        };
        let (mut group, mut len, mut sum) = (None, 0, Ok(A::ZERO));
        let kept = task.for_each(|v| {
            if take == Take::Short && ix(self.degree(v).into()) > PART_ENTRIES {
                return false;
            }
            let g = group.get_or_insert([v; N]);
            g[len] = v;
            len += 1;
            if len == N {
                sum = lists(std::mem::replace(&mut sum, Ok(A::ZERO)), &g[..]);
                len = 0;
            }
            take != Take::Nothing
        });
        let sum = match &group {
            Some(g) if len > 0 => lists(sum, &g[..len]),
            _ => sum,
        };
        (sum, kept)
    }

    /// As [`frontier_with`](Self::frontier_with), with the same value, but every run on
    /// the calling thread: for small frontiers whose kernel wants no fork-join and a
    /// memory peak that does not depend on the schedule.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with).
    pub fn frontier_serial_with<A, W, F>(
        &self,
        frontier: &[Node<'g>],
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        self.drive(frontier, Mode::Serial, &Mutex::new(Vec::new()), init, body)
    }

    /// The frontier drivers (module documentation, "Frontiers"). The drivers' own tasks
    /// that hold a reader slot run to their end and wait for no other task, so they take
    /// no more slots than there are workers. A body that forks may hold its slot while
    /// it waits, and its worker may then take a second one: k-core's exact count splits
    /// a hub's list inside its body, and the planner's two readers per k-core worker
    /// cover that depth. A run reads its lists and calls the body on each. A task per
    /// group cuts the group, and forks its runs if it has more than one: so a frontier
    /// whose groups are one run each forks as a plain map over its groups. In
    /// [`Mode::Parts`], a group with a long list waits until the others are done; then
    /// those groups are cut ([`cut`](Self::cut)), and a long list is a run of its own:
    /// it is copied out of a slot, which is given back, and its parts then take a slot
    /// each.
    fn drive<A, W, F>(
        &self,
        frontier: &[Node<'g>],
        mode: Mode,
        scratch: &Mutex<Vec<W>>,
        init: impl Fn() -> W + Sync,
        body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, W>) -> F + Sync,
    ) -> Result<A, Error>
    where
        A: Reduce,
        W: Send,
        F: Flow,
    {
        let frontier = ids(frontier);
        let stop = Stop::default();
        // One call of the body with a worker's scratch and a slot's side reader, unless
        // a body broke; returns what the body read through `ListAccess::get`, and keeps its
        // error in `failed`.
        let call = |acc: &mut A,
                    row: Row<'_, 'g>,
                    w: &mut W,
                    side: &mut Option<S::Reader>,
                    failed: &mut Option<Error>| {
            let mut work = Traversed::ZERO;
            if stop.stopped::<F>() {
                return work;
            }
            let mut worker = Worker {
                scratch: w,
                lists: ListAccess {
                    reader: side,
                    work: &mut work,
                    plan: self,
                },
            };
            stop.check(body(acc, row, &mut worker), failed);
            work
        };
        // A run: lists read by one reader, each handed to the body whole.
        let run = |nodes: &[u32]| {
            let mut w = take(scratch, &init);
            let result = self.with_slot(|Slot { reader, side }| {
                if self.prefetch {
                    self.source.prefetch(nodes);
                }
                let (mut acc, mut failed) = (A::ZERO, None);
                let mut work = Traversed {
                    lists: nodes.len() as u64,
                    entries: 0,
                };
                self.source.lists(reader, nodes, |v, first_entry, list| {
                    // SAFETY: `v` is a node of the frontier (`Source`'s contract).
                    let node = unsafe { Node::new_unchecked(v) };
                    // SAFETY: the source hands out lists of its nodes only.
                    let list = unsafe { as_nodes(list) };
                    let row = Row {
                        node,
                        list,
                        first_entry,
                    };
                    let side_work = call(&mut acc, row, &mut w, side, &mut failed);
                    work.entries += list.len() as u64;
                    work = work.add(side_work);
                })?;
                failed.map_or(Ok((acc, work)), Err)
            });
            give(scratch, w);
            result
        };
        // One part of a list that was copied out.
        let part = |node: Node<'g>, first_entry: u64, list: &[Node<'g>]| {
            let mut w = take(scratch, &init);
            let result = self.with_slot(|Slot { side, .. }| {
                let (mut acc, mut failed) = (A::ZERO, None);
                let row = Row {
                    node,
                    list,
                    first_entry,
                };
                let work = call(&mut acc, row, &mut w, side, &mut failed);
                failed.map_or(Ok((acc, work)), Err)
            });
            give(scratch, w);
            result
        };
        let degree = |i: usize| ix(self.source.degree(frontier[i]).into());
        let long = |t: &Range<usize>| {
            mode == Mode::Parts && t.len() == 1 && degree(t.start) > PART_ENTRIES
        };
        let finish = |(acc, work): (A, Traversed)| {
            self.count(work);
            acc
        };
        // A task per group, as `par::map_ranges` cuts the frontier: it cuts its group, and
        // forks its runs if it has more than one; it holds no slot while it waits. In
        // `Mode::Parts`, a group with a long list waits for the waves below (`None`). On
        // the calling thread, the runs add as they end.
        let group = |i: usize| -> Option<Result<(A, Traversed), Error>> {
            let g = i * FRONTIER_GRAIN..((i + 1) * FRONTIER_GRAIN).min(frontier.len());
            let mut runs = self.group_runs(frontier, g, mode);
            let first = runs.next().expect("a group is at least one run");
            let Some(second) = runs.next() else {
                return (!long(&first)).then(|| run(&frontier[first]));
            };
            let runs = [first, second].into_iter().chain(runs);
            if mode == Mode::Serial {
                return Some(add_all(runs.map(|r| run(&frontier[r]))));
            }
            // A run holds at least one node, so a group has no more runs than nodes.
            let (mut cuts, mut count) = ([const { 0..0 }; FRONTIER_GRAIN], 0);
            for (cut, r) in cuts.iter_mut().zip(runs) {
                (*cut, count) = (r, count + 1);
            }
            let cuts = &cuts[..count];
            if cuts.iter().any(long) {
                return None;
            }
            Some(
                self.hold::<Result<(A, Traversed), Error>>(count)
                    .and_then(|_held| {
                        add_all(par::map_ranges(count, NonZeroUsize::MIN, |r| {
                            run(&frontier[cuts[r.start].clone()])
                        }))
                    }),
            )
        };
        let groups = frontier.len().div_ceil(FRONTIER_GRAIN).max(1);
        if mode == Mode::Serial {
            let mut total = <(A, Traversed)>::ZERO;
            for i in 0..groups {
                total = total.add(group(i).expect("lists whole: no group waits")?);
            }
            return Ok(finish(total));
        }
        if groups == 1 {
            if let Some(value) = group(0) {
                return Ok(finish(value?));
            }
        }
        let _held = self.hold::<Option<Result<(A, Traversed), Error>>>(groups)?;
        let done = par::map_ranges(groups, NonZeroUsize::MIN, |r| group(r.start));
        let waiting = done.iter().filter(|d| d.is_none()).count();
        if waiting == 0 {
            return Ok(finish(add_all(done.into_iter().flatten())?));
        }
        let _wait = self.hold::<usize>(waiting)?;
        let mut at = (0..groups).filter(|&i| done[i].is_none());
        let wait: Vec<usize> = (0..waiting)
            .map(|_| at.next().expect("a waiting group"))
            .collect();
        let cuts = self.cut(frontier, &wait)?;
        let runs = one_segment(&cuts.runs)?;
        let (acc, work) = {
            // A result per run, and the first error apart: the results stay small.
            let failed = Mutex::new(None);
            let keep = |r: Result<(A, Traversed), Error>| match r {
                Ok(x) => Some(x),
                Err(e) => {
                    let mut f = failed.lock().unwrap_or_else(PoisonError::into_inner);
                    f.get_or_insert(e);
                    None
                }
            };
            let _held = self.hold::<Option<(A, Traversed)>>(runs.len())?;
            let mut results: Vec<Option<(A, Traversed)>> = (0..runs.len()).map(|_| None).collect();
            let hubs: Vec<usize> = (0..runs.len()).filter(|&i| long(&runs[i])).collect();
            // The long lists, a wave at a time: copied out, then their parts in parallel,
            // those of the first wave with the other runs. A wave holds no more entries
            // than the longest of them, or `WAVE`, so the copies stay within one
            // reader's longest buffer.
            let most = hubs
                .iter()
                .map(|&h| degree(runs[h].start))
                .max()
                .unwrap_or(0)
                .max(WAVE);
            let (mut at, mut first) = (0, true);
            while first || at < hubs.len() {
                let (mut end, mut entries) = (at, 0);
                while end < hubs.len()
                    && (end == at || entries + degree(runs[hubs[end]].start) <= most)
                {
                    entries += degree(runs[hubs[end]].start);
                    end += 1;
                }
                let wave = &hubs[at..end];
                // The wave's lists in one buffer, each copied by a task of its own.
                let hub = |h: usize| frontier[runs[wave[h]].start];
                let mut ends = vec![0];
                for h in 0..wave.len() {
                    ends.push(ends[h] + ix(self.source.degree(hub(h)).into()));
                }
                let mut buffer = None;
                if let Some(&v) = wave.first() {
                    // SAFETY: a node of the frontier, to fill the buffer before the copies.
                    let any = unsafe { Node::new_unchecked(frontier[runs[v].start]) };
                    let buffer = buffer.insert(NodeArray::try_from_fn(
                        &self.memory,
                        "edge-map long lists",
                        ends[wave.len()],
                        |_| any,
                    )?);
                    par::for_each_range_mut(
                        one_segment_mut(buffer)?,
                        &ends,
                        NonZeroUsize::MIN,
                        |h, out| {
                            let copied = self.with_slot(|Slot { reader, .. }| {
                                self.source.lists(reader, &[hub(h)], |_, _, list| {
                                    // SAFETY: the source hands out lists of its nodes only.
                                    out.copy_from_slice(unsafe { as_nodes(list) });
                                })
                            });
                            if let Err(e) = copied {
                                keep(Err(e));
                            }
                        },
                    );
                }
                if let Some(e) = failed.lock().unwrap_or_else(PoisonError::into_inner).take() {
                    return Err(e);
                }
                let buffer = buffer
                    .as_ref()
                    .map(one_segment)
                    .transpose()?
                    .unwrap_or_default();
                let copies: Vec<(u64, &[Node<'g>])> = (0..wave.len())
                    .map(|h| {
                        (
                            self.source.entry_offset(hub(h)),
                            &buffer[ends[h]..ends[h + 1]],
                        )
                    })
                    .collect();
                let pieces: Vec<(usize, Range<usize>)> = copies
                    .iter()
                    .enumerate()
                    .flat_map(|(h, (_, list))| {
                        (0..list.len())
                            .step_by(PART_ENTRIES)
                            .map(move |s| (h, s..(s + PART_ENTRIES).min(list.len())))
                    })
                    .collect();
                let others = if first { runs.len() } else { 0 };
                let _parts = self.hold::<Option<(A, Traversed)>>(others + pieces.len())?;
                let done = mode.map_ranges(others + pieces.len(), NonZeroUsize::MIN, |r| {
                    let Some((h, range)) = r.start.checked_sub(others).map(|p| &pieces[p]) else {
                        let t = &runs[r.start];
                        return if long(t) {
                            None
                        } else {
                            keep(run(&frontier[t.clone()]))
                        };
                    };
                    let (first_entry, list) = &copies[*h];
                    // SAFETY: a node of the frontier.
                    let node = unsafe { Node::new_unchecked(hub(*h)) };
                    keep(part(
                        node,
                        first_entry + range.start as u64,
                        &list[range.clone()],
                    ))
                });
                let mut done = done.into_iter();
                for (i, r) in done.by_ref().take(others).enumerate() {
                    results[i] = r;
                }
                for (h, (_, list)) in copies.iter().enumerate() {
                    let whole = Traversed {
                        lists: 1,
                        entries: list.len() as u64,
                    };
                    let mut sum = Some((A::ZERO, whole));
                    for next in done.by_ref().take(list.len().div_ceil(PART_ENTRIES)) {
                        sum = sum.zip(next).map(|(s, x)| s.add(x));
                    }
                    results[wave[h]] = sum;
                }
                (at, first) = (end, false);
            }
            if let Some(e) = failed.into_inner().unwrap_or_else(PoisonError::into_inner) {
                return Err(e);
            }
            // Runs add in order within their group, the groups in order.
            let mut results = results.into_iter().map(|r| r.expect("every run is done"));
            let mut counts = cuts.groups.iter();
            let mut total = <(A, Traversed)>::ZERO;
            for value in done {
                let group = match value {
                    Some(value) => value?,
                    None => results
                        .by_ref()
                        .take(*counts.next().expect("a count per waiting group"))
                        .fold(<(A, Traversed)>::ZERO, Reduce::add),
                };
                total = total.add(group);
            }
            total
        };
        Ok(finish((acc, work)))
    }

    /// The runs of the nodes `g` of `frontier`, a group, as positions in the frontier. A
    /// run ends before the node that would take it past [`RUN_ENTRIES`] (a node counts
    /// its degree plus one), and holds at least one node; in [`Mode::Parts`], a node of
    /// more than [`PART_ENTRIES`] entries is a run of its own.
    fn group_runs<'a>(
        &'a self,
        frontier: &'a [u32],
        g: Range<usize>,
        mode: Mode,
    ) -> impl Iterator<Item = Range<usize>> + 'a {
        let whole = mode != Mode::Parts && self.one_run(&frontier[g.clone()]);
        let (mut at, mut done) = (g.start, false);
        std::iter::from_fn(move || {
            if done {
                return None;
            }
            if whole {
                done = true;
                return Some(g.clone());
            }
            let (start, mut entries) = (at, 0);
            while at < g.end {
                let degree = ix(self.source.degree(frontier[at]).into());
                let long = mode == Mode::Parts && degree > PART_ENTRIES;
                if entries > 0 && (long || entries + degree + 1 > RUN_ENTRIES) {
                    break;
                }
                entries += degree + 1;
                at += 1;
                if long {
                    break;
                }
            }
            // An empty group is one empty run.
            done = at == g.end;
            Some(start..at)
        })
    }

    /// Whether `nodes` is increasing and the lists of the node range it spans hold no
    /// more than [`RUN_ENTRIES`] with one per node: then its exact cut is one run, found
    /// without a degree per node (a frontier of consecutive nodes, Leiden's).
    fn one_run(&self, nodes: &[u32]) -> bool {
        let (Some(&first), Some(&last)) = (nodes.first(), nodes.last()) else {
            return true;
        };
        if !nodes.windows(2).fold(true, |ok, w| ok & (w[0] < w[1])) {
            return false;
        }
        let span = self.source.entry_offset(last + 1) - self.source.entry_offset(first);
        span + nodes.len() as u64 <= RUN_ENTRIES as u64
    }

    /// A reservation for `count` values of `T`: the results of parallel tasks.
    fn hold<T>(&self, count: usize) -> Result<Reservation, Error> {
        let bytes = (count as u64).saturating_mul(size_of::<T>() as u64);
        Ok(self
            .memory
            .reserve("edge-map frontier results", MemoryKind::Anonymous, bytes)?)
    }

    /// The runs of the groups `wait` of `frontier` in [`Mode::Parts`], as ranges of
    /// positions in it, and the number of runs of each
    /// ([`group_runs`](Self::group_runs)). The runs are counted first, then written into
    /// memory of that size.
    fn cut(&self, frontier: &[u32], wait: &[usize]) -> Result<Cuts, Error> {
        // A few groups are cut on the calling thread: a fork costs more than their cuts.
        let how = if wait.len() <= CUT_ALONE {
            Mode::Serial
        } else {
            Mode::Parallel
        };
        let group = |i: usize| {
            let start = wait[i] * FRONTIER_GRAIN;
            start..(start + FRONTIER_GRAIN).min(frontier.len())
        };
        let groups = how.map_ranges(wait.len(), NonZeroUsize::MIN, |r| {
            self.group_runs(frontier, group(r.start), Mode::Parts)
                .count()
        });
        let count: usize = groups.iter().sum();
        // Each group's runs end where the index says: they are written where they go.
        let mut ends = NodeArray::try_from_fn(&self.memory, "edge-map run ends", count, |_| 0_u32)?;
        let at: Vec<usize> = std::iter::once(0)
            .chain(groups.iter().scan(0, |sum, &c| {
                *sum += c;
                Some(*sum)
            }))
            .collect();
        let fill = |g: usize, out: &mut [u32]| {
            let runs = self.group_runs(frontier, group(g), Mode::Parts);
            for (end, r) in out.iter_mut().zip(runs) {
                *end = u32::try_from(r.end).expect("a position in the frontier");
            }
        };
        let out = one_segment_mut(&mut ends)?;
        if how == Mode::Serial {
            for g in 0..groups.len() {
                fill(g, &mut out[at[g]..at[g + 1]]);
            }
        } else {
            par::for_each_range_mut(out, &at, NonZeroUsize::MIN, |g, out: &mut [u32]| {
                fill(g, out);
            });
        }
        let ends = one_segment(&ends)?;
        // A group's first run starts at the group; any other where the run before ends.
        let start = |i: usize| match at.binary_search(&i) {
            Ok(g) => group(g).start,
            Err(_) => ix(ends[i - 1].into()),
        };
        let runs = NodeArray::try_from_fn(&self.memory, "edge-map frontier runs", count, |i| {
            start(i)..ix(ends[i].into())
        })?;
        Ok(Cuts { runs, groups })
    }

    /// Calls `body(acc, out, i, row)` for every node with `filter(node)`, as
    /// [`scan`](Self::scan) does, but hands its list out in pieces, while `body` returns
    /// [`ControlFlow::Continue`]: the entries before [`PREFIX`], then those before
    /// `GROWTH × PREFIX`, `GROWTH² × PREFIX`, and so on. `row.list` is the piece and
    /// `row.first_entry` the piece's first entry. An empty list is one empty piece. The
    /// pieces are the same on every source.
    ///
    /// A compressed source decodes the first piece of each list in its batches, and each
    /// later piece, by random access, only when the body asks for it: for a body that
    /// stops early, as bottom-up BFS at the first parent.
    ///
    /// # Errors
    ///
    /// As [`scan_with`](Self::scan_with).
    pub fn scan_until<O, A>(
        &self,
        out: O,
        filter: impl Fn(Node<'g>) -> bool + Sync,
        body: impl Fn(&mut A, &mut O, usize, Row<'_, 'g>) -> ControlFlow<()> + Sync,
    ) -> Result<A, Error>
    where
        O: Split,
        A: Reduce,
    {
        let backward = self.scans.fetch_add(1, Ordering::Relaxed) % 2 == 1 && self.alternate;
        self.run(out, backward, |starts, mut out, sums| {
            let task = span(starts);
            self.with_slot(|Slot { reader, side }| {
                self.source.begin_task(reader, task.clone());
                let (mut work, mut failed) = (Traversed::ZERO, None);
                for (b, sum) in ranges(starts).zip(sums) {
                    let mut acc = A::ZERO;
                    let filter = |v| {
                        // SAFETY: the source asks only about nodes of `b` (`Source`'s
                        // contract), which is within the plan's nodes.
                        filter(unsafe { Node::new_unchecked(v) })
                    };
                    let f = |v, first_entry, prefix: &[u32], degree: u32| {
                        if failed.is_some() {
                            return;
                        }
                        // SAFETY: `v` is in `b` (`Source`'s contract).
                        let node = unsafe { Node::new_unchecked(v) };
                        // SAFETY: the source hands out lists of its nodes only.
                        let have = unsafe { as_nodes(prefix) };
                        let degree = ix(degree.into());
                        let i = ix((v - task.start).into());
                        work.lists += 1;
                        let (mut at, mut prev) = (0, 0);
                        loop {
                            let to = degree.min(if at == 0 { PREFIX } else { at * GROWTH });
                            let piece = if to <= have.len() {
                                &have[at..to]
                            } else {
                                let side = match side {
                                    Some(r) => Ok(r),
                                    None => self.new_reader().map(|r| side.insert(r)),
                                };
                                match side.and_then(|r| self.source.list_part(r, v, (at, prev), to))
                                {
                                    // SAFETY: as above.
                                    Ok(part) => unsafe { as_nodes(part) },
                                    Err(e) => {
                                        failed = Some(e);
                                        return;
                                    }
                                }
                            };
                            work.entries += piece.len() as u64;
                            let row = Row {
                                node,
                                list: piece,
                                first_entry: first_entry + at as u64,
                            };
                            let stop = body(&mut acc, &mut out, i, row).is_break();
                            match piece.last() {
                                Some(last) if !stop && to < degree => (at, prev) = (to, last.get()),
                                _ => return,
                            }
                        }
                    };
                    self.source.scan_prefixes(reader, b, filter, PREFIX, f)?;
                    *sum = acc;
                }
                self.count(work);
                failed.map_or(Ok(()), Err)
            })
        })
    }

    /// The first node of each reduction block, then the node count: `block_count() + 1`
    /// values, found once per plan and held in its ledger until the plan ends.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if they do not fit in the budget.
    pub(crate) fn block_starts(&self) -> Result<&[u32], Error> {
        if let Some(starts) = self.starts.get() {
            return one_segment(starts);
        }
        let n = self.nodes();
        let len = ix(self.block_count().into()) + 1;
        let mut starts = NodeArray::try_from_fn(&self.memory, "edge-map block starts", len, |_| 0)?;
        let (mut start, mut at) = (0, self.source.entry_offset(0));
        for s in &mut one_segment_mut(&mut starts)?[1..] {
            (start, at) = block_end(self.source, self.block, self.block_entries, start, at);
            *s = start;
        }
        debug_assert_eq!(start, n, "the blocks cover the nodes");
        one_segment(self.starts.get_or_init(|| starts))
    }
}

/// The nodes of the blocks that `starts` begins, which ends with the end of the last.
fn span(starts: &[u32]) -> Range<u32> {
    starts[0]..starts[starts.len() - 1]
}

/// The blocks that `starts` begins, which ends with the end of the last.
fn ranges(starts: &[u32]) -> impl Iterator<Item = Range<u32>> + '_ {
    starts.windows(2).map(|w| w[0]..w[1])
}

#[cfg(test)]
mod tests;
