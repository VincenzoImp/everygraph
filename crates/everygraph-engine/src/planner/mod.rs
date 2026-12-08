// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The planner: how a whole-graph operation runs within its memory budget, chosen before
//! any work, and shown as the plan of `docs/ux-contract.md` § 3.
//!
//! [`plan`] reads only what the graph file's index and statistics and the machine say
//! (P-2, [`GraphFacts`]), and the counted work of the call's registry entry and of the
//! builders of the representations it needs (`cost.rs`, `crate::represent`). It has no
//! code per operation. It predicts no time (P-19): every choice is made from counts. It
//! decides:
//!
//! - **Whether the operation fits** (P-5): the kernel's per-node state, the result
//!   columns and the readers' buffers must fit the budget. If they do not, the plan is
//!   a refusal with the exact smallest budget that fits (P-13, P-14, M-5), and with the
//!   ways forward that exist (P-15): a larger budget, and a parameter's lighter value
//!   that the entry declares (`PageRank`'s f32 state). A lighter value is offered,
//!   never chosen (DESIGN D14).
//! - **The regime** (DESIGN D11, ADR 0031 step 2, ux-contract § 3.2): `in_memory` when
//!   every holder fits the budget and the graph's data part is in memory: a graph that
//!   was never written, or a data part the page cache can keep beside the run
//!   (`page_cache`: M, what the operating system could give the page cache beside the
//!   run, what it holds of the data part counted once, is at least the data bytes S).
//!   Where the system reports no memory figure, the budget stands for that memory, and
//!   the default budget is the smallest that fits, which leaves the page cache none. The
//!   data part is read through the graph file's memory map, whose pages the budget never
//!   counts (`docs/api-sketch.md` § 2.4). Otherwise an operation that scans is `streamed` when the stream's readers
//!   fit: the edges are read in passes by positional reads (`Compressed::streamed`),
//!   each reader's window in the budget. An operation that reads lists at random (a
//!   frontier kernel), one that reads a directed graph's in-lists too, and a scan whose
//!   readers do not fit are `mapped`: read as needed from the map. The regime never
//!   changes the thread count.
//! - **The representations a call needs** (`crate::represent`): the in-lists of a
//!   directed graph whose file does not hold them, transposed in memory (`transposing`),
//!   and the undirected projection, merged from both lists (`merging`), each as a phase
//!   of its own and counted in the plan's peak; or what the session kept of an earlier
//!   call. A representation the session keeps counts in every later plan; a plan it does
//!   not fit beside drops it first.
//! - **The decode tier** (ADR 0004, condition 5): a raw copy of the adjacency, decoded
//!   into the budget, is built only when the caller forces it ([`Force::tier`]). A BFS
//!   of the whole graph reads a copy the session already holds, when its plan on the
//!   copy fits the budget. The copy holds the out-lists only: a directed graph with
//!   in-lists searches on the compressed lists, bottom-up steps included, and an
//!   operation that reads the in-lists cannot be forced onto it. A copy the session
//!   holds counts in every later plan; a plan it does not fit beside drops it first.
//! - **Threads** (DESIGN D13): the physical cores for the memory-bound kernels of this
//!   crate, fewer for a small graph, at most what was asked, and fewer again only when
//!   the plan does not fit the budget on more. A scan whose stream does not fit on them
//!   reads the map on them rather than streaming on fewer: provisional, from one A/B
//!   (PR #625), until the validation matrix (f1-09) checks it.
//! - **The form of a view** ([`view_form`]): a mask, or materialized when the work reads
//!   its lists more than once and the copy fits (ADR 0010; provisional until #93's
//!   crossover measurement). Either gives the same bits.
//! - **A kept result** (`run::kept`): served from the file in place of the kernel, by
//!   the lookup `run::execute` serves it with.
//! - **The read mode** (ux-contract § 3.2, `regime.read_mode`): a streamed plan reads the
//!   graph file's data part around the page cache (`direct`) only when M is less than its
//!   bytes and the page cache does not hold them; through the cache (`buffered`)
//!   otherwise, and where the platform or the file system cannot read direct
//!   (`ReadModes::direct`). The other regimes, and a graph in memory, read in place
//!   (`mapped`).
//! - **Access advice per phase** (ADR 0029): `MADV_RANDOM` only for a random-access
//!   phase whose working set exceeds the budget; a scan resets `MADV_NORMAL`; a graph
//!   that fits is advised `WillNeed`, so that the map is warm.
//!
//! **Memory** (ADR 0031, step 1). A run is a sequence of stages ([`Stage`]): the opening
//! of the graph file, the build of each representation it needs, and the kernel's phase.
//! A caller that takes memory once the run is done ([`Request::after`], the rows a
//! command prints) has a last stage, `result`: the result and those bytes, beside what
//! the session keeps, without the run's working memory.
//! Each holds its holders ([`PlanHolder`]) together: the open file's indexes and what the
//! session keeps, in every stage after the opening, and the memory outside the ledger.
//! A holder needs `least` bytes and can reach `most`, or has no bound; an elastic one
//! works in less than its most. The peak is the largest stage. A plan counts each
//! holder's most, its least when it is elastic or has no bound ([`PlanHolder::planned`]):
//! an elastic holder takes more only when the budget has room, and writes the rest to
//! scratch ([`Plan::scratch_bytes`]). A call whose entry has a holder of no bound
//! (strong components' pairs) needs more than its plan counts when the graph's structure
//! asks for it: its plan is not [`bounded`](Plan::bounded), and its refusal names no
//! smallest budget. A stable entry has no such holder: its plan is refused.
//!
//! **Admission** (ADR 0031, step 1; `docs/ux-contract.md` P-22) is in three bands
//! ([`Band`]). A plan whose peak is within the budget runs. One that cannot reach a
//! checkpoint within the budget is refused before any work. In between, the run goes to
//! its checkpoint: there its kernel has counted what its holders will hold, the same
//! function plans the run again with them ([`Request::counted`]), and the run continues,
//! or is refused with the exact smallest budget. What a run holds until its checkpoint
//! ([`Plan::counting_bytes`]) is every holder at what the plan counts for it, but the
//! holders of its entry that are not exact, at their least: its kernel reserves none of
//! them before the checkpoint (`everygraph_kernels::operation::Checkpoint`). So it
//! reaches the checkpoint as surely as an admitted plan runs. A plan with a checkpoint
//! ahead and a holder of no bound goes to its checkpoint too, whatever its peak: what it
//! needs is not known before. A run that goes to its checkpoint keeps nothing beside it:
//! its session drops what the run does not read. A run whose plan fits keeps what fits
//! beside it; when it then counts more than its entry bounds (statistics that lie) and
//! is refused at its checkpoint, its session drops what it kept beside the run, and the
//! refusal names the smallest budget of the run alone. A call whose entry declares no
//! checkpoint has no band in between: it is refused before any work. [`Plan::admit`]
//! takes what an admitted plan may hold from the process's ledger, in one reservation,
//! and the checkpoint lowers it to the plan of what the run counted.
//!
//! Every choice can be forced ([`Force`]). None changes a result: every source gives
//! the same bits, for any thread count (DESIGN D14, the edge-map framework's rules),
//! and `tests/planner/bits.rs` runs every choice against the in-memory run.
//!
//! [`run::execute`] carries a plan out. A plan is a value: making one reads nothing and
//! writes nothing. It serializes to the plan document of § 3.6 ([`Plan::to_json`]),
//! from which `everygraph-host` draws the text of `explain` (§ 3.4).

mod admit;
mod build;
mod cost;
mod document;
mod measured;

use std::num::NonZeroUsize;

use everygraph_core::{
    AccessHint, Budget, NoDirect, PROCESS_RESERVE, ReadMode, ReadModes, Rounding, Storage,
    SystemMemory,
};
pub use everygraph_format::adjacency::InLists;
use everygraph_format::adjacency::{AdjacencyIndex, DegreeProfile};
use everygraph_kernels::edge_map::{Compressed, Settings};
pub use everygraph_kernels::operation::Regime;
use everygraph_kernels::operation::{
    Bytes, Call, Counts, ListCounts, Literal, Needs, Representation, Shape, Stability, Times,
    Unsupported,
};
use everygraph_kernels::result::RunFacts;

pub use admit::{Grant, process_ledger};
pub use build::{BuildInput, BuildPlan, BuildSite, Checkpoint, build};
use cost::Supplies;
pub use cost::advice;
pub use document::{rounded, rounded_down};

use crate::hints::Hints;
use crate::represent;
use crate::run;

/// Where a setting came from (`origin` of `docs/ux-contract.md` § 3.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The call's argument, or the command's option.
    Argument,
    /// The value given when the graph was opened.
    Graph,
    /// `EVERYGRAPH_MEMORY` or `EVERYGRAPH_THREADS`.
    Environment,
    /// The built-in default.
    Default,
}

/// Where the kernels read lists from (DESIGN D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The compressed adjacency of the graph file.
    Compressed,
    /// A raw copy decoded into the budget, kept by the session.
    Raw,
}

/// What the machine has (P-2), as `everygraph_io` probes it.
#[derive(Clone, Copy, Debug)]
pub struct Machine {
    /// Physical cores.
    pub cores: NonZeroUsize,
    /// Hardware threads.
    pub hardware_threads: NonZeroUsize,
    /// Memory, if it could be read.
    pub memory: Option<SystemMemory>,
    /// The storage of the graph file, if it could be read.
    pub storage: Option<Storage>,
    /// How the page backend of the run's budget rounds a block (`Pages::rounding`): the
    /// plan adds the most it can add to the arrays it counts.
    pub pages: Rounding,
}

/// What the graph file says about the graph, without a pass over its edges: its
/// indexes and the statistics of its adjacencies (`docs/spec/eg-adjacency.md` § 3.3).
#[derive(Clone, Debug)]
pub struct GraphFacts {
    /// The file, as it was named; `None` for a graph in memory.
    pub path: Option<String>,
    /// Bytes of the file.
    pub bytes: u64,
    /// Nodes.
    pub nodes: u32,
    /// Stored edges: every event counts.
    pub edges: u64,
    /// Entries of the adjacency the kernels read.
    pub entries: u64,
    /// Bytes of its compressed data part.
    pub data_bytes: u64,
    /// The longest list.
    pub max_degree: u32,
    /// Whether the graph is directed.
    pub directed: bool,
    /// Whether some pair repeats: the entries have events.
    pub repeats: bool,
    /// Whether the file serves this operation's result: `run::kept`, the lookup that
    /// `run::execute` serves it by.
    pub kept: bool,
    /// Bytes the open graph file holds of the same budget for the whole run: its
    /// adjacency indexes and their statistics, which `everygraph_ingest::graph::Graph`
    /// and its `Stats` keep reserved. `of` and `with_in` set those of the adjacencies
    /// they read.
    pub held: u64,
    /// The most the budget held while the file was opened: `Graph::open` reads an index
    /// section whole and parses it, three times its length. A smallest budget below it
    /// cannot open the graph. 0 when the caller does not count the opening.
    pub opened: u64,
    /// The in-adjacency of a directed graph, when the file holds one.
    pub inn: Option<InLists>,
    /// The size of the in-lists, as the out-adjacency's statistics count it: what
    /// building them makes when the file does not hold them. `None` where the
    /// statistics do not say (a file written before they did).
    pub in_size: Option<InLists>,
    /// What the file's kept results say of the graph ([`Hints::of`]); unknown when the
    /// caller does not read them.
    pub hints: Hints,
    /// What the data part of the file offers a stream; `None` for a graph in memory.
    pub stored: Option<Stored>,
}

/// What the data part of a graph file offers a stream ([`ReadModes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stored {
    /// Bytes of it the page cache holds, where the platform says.
    pub cached: Option<u64>,
    /// Whether a stream can read it direct, or why not.
    pub direct: Result<(), NoDirect>,
}

impl Stored {
    /// What `part` offers now.
    #[must_use]
    pub fn of(part: &dyn ReadModes) -> Self {
        Self {
            cached: part.cached_bytes(),
            direct: part.direct(),
        }
    }
}

/// Bytes the open file holds for the index and the statistics of one adjacency.
fn held_for(index: &AdjacencyIndex, degrees: &DegreeProfile) -> u64 {
    u64::try_from(index.heap_bytes() + degrees.heap_bytes()).unwrap_or(u64::MAX)
}

impl GraphFacts {
    /// The facts of the out-adjacency of a graph file of `bytes` bytes at `path` with
    /// `edges` edges: its index, and the degree counts of its statistics, which a file
    /// without them counts from the index (`everygraph_ingest::graph::Graph::stats`).
    #[must_use]
    pub fn of(
        index: &AdjacencyIndex,
        degrees: &DegreeProfile,
        path: Option<String>,
        bytes: u64,
        edges: u64,
    ) -> Self {
        Self {
            path,
            bytes,
            nodes: degrees.nodes(),
            edges,
            entries: degrees.entries(),
            data_bytes: index.data_bytes(),
            max_degree: degrees.max_degree(),
            directed: false,
            repeats: index.has_events(),
            kept: false,
            held: held_for(index, degrees),
            opened: 0,
            inn: None,
            in_size: None,
            hints: Hints::default(),
            stored: None,
        }
    }

    /// The same graph, with `index` as its in-adjacency, of the degree counts
    /// `degrees`, which the open file holds too.
    #[must_use]
    pub fn with_in(self, index: &AdjacencyIndex, degrees: &DegreeProfile) -> Self {
        Self {
            inn: Some(InLists {
                data_bytes: index.data_bytes(),
                max_degree: degrees.max_degree(),
            }),
            held: self.held.saturating_add(held_for(index, degrees)),
            ..self
        }
    }

    /// Whether the kernels can read the in-lists of this graph.
    fn has_in(&self) -> bool {
        self.directed && self.inn.is_some()
    }
}

/// Choices made by the caller instead of the planner: every choice can be forced
/// (#45). A forced choice that does not fit is refused like any other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Force {
    /// The regime.
    pub regime: Option<Regime>,
    /// The decode tier.
    pub tier: Option<Tier>,
    /// The access advice of every phase.
    pub advice: Option<AccessHint>,
    /// Exactly these threads, where `threads` is the most the planner may use.
    pub threads: Option<NonZeroUsize>,
    /// The read mode of a streamed plan; a stream that cannot read direct reads
    /// buffered, and the plan says why.
    pub read_mode: Option<ReadMode>,
}

/// What was asked, besides the operation.
#[derive(Clone, Debug, Default)]
pub struct Request {
    /// The memory budget and where it came from; `None`: the default (P-11,
    /// `SystemMemory::default_budget`), or where the platform reports no memory figure,
    /// the smallest budget that fits the plan on the threads it chooses.
    pub memory: Option<(u64, Origin)>,
    /// The most threads and where that came from; `None`: the physical cores.
    pub threads: Option<(NonZeroUsize, Origin)>,
    /// The representations the session holds.
    pub held: Vec<Held>,
    /// Bytes the process's ledger holds for other graphs and calls: the page cache
    /// cannot use them (ADR 0031, step 2).
    pub elsewhere: u64,
    /// The most the process's ledger can give the call, with what it holds already for
    /// the call's graph and session and the process's part of the reserve, which the
    /// plan counts: the budget is at most this. `None`: the call has the ledger alone.
    pub room: Option<u64>,
    /// What the run counted at its checkpoint ([`Plan::counted`]): the plan has no
    /// checkpoint left. `None` before the run.
    pub counted: Option<RunCounts>,
    /// Bytes the caller takes in the same ledger once the run is done, beside the
    /// result: the rows a command prints. The plan counts them in a stage after the run
    /// ([`Stage::name`] `result`), where the run's working memory is free.
    pub after: u64,
    /// Choices forced by the caller.
    pub force: Force,
}

impl Request {
    /// The same request, of a call inside the process's ledger `root`, which holds
    /// `own` bytes already for the call's graph and its session: the call plans against
    /// what the ledger has left (ADR 0031, "Promise 2"). A budget asked for above the
    /// ledger's limit counts as the limit: [`Plan::admit`] raises it.
    #[must_use]
    pub fn within(self, root: &Budget, own: u64) -> Self {
        // The root holds the process's part of the reserve once; every plan counts it.
        let elsewhere = root
            .used()
            .saturating_sub(own.saturating_add(PROCESS_RESERVE));
        let limit = self
            .memory
            .map_or(root.limit(), |(asked, _)| asked.max(root.limit()));
        Self {
            elsewhere,
            room: Some(limit.saturating_sub(elsewhere)),
            ..self
        }
    }
}

/// What a run counted at its checkpoint, and how it reads ([`Plan::counted`]).
#[derive(Clone, Debug)]
pub struct RunCounts {
    /// The bytes each holder named here holds: the plan takes each as exact, and as no
    /// less than the holder's least.
    holders: Vec<(&'static str, u64)>,
    /// The lists the kernel counted, which a refusal there gives as its reason.
    lists: ListCounts,
    /// The read window of the run's stream, which its readers keep; 0 when it does not
    /// stream.
    window: usize,
    /// The threads the call takes when its plan fits: a refusal at the checkpoint offers
    /// the budget for all of them beside the smallest (P-14).
    all: NonZeroUsize,
}

/// A representation that a session holds, and so counts in every plan
/// (`run::Session`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// Which.
    pub rep: Representation,
    /// Bytes it holds of the budget.
    pub bytes: u64,
    /// Whether it is of this graph; another graph's is dropped first.
    pub usable: bool,
}

/// A way forward of a refusal (ux-contract M-5, P-14, P-15), as data: what it changes,
/// what it gives and what it needs. `everygraph-host` words it on each surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    /// What it changes.
    pub change: Change,
    /// What it gives.
    pub note: WayNote,
    /// What the run may still need beyond it, said after the note.
    pub then: StillNeeds,
    /// What it needs, when it is a budget.
    pub needs_bytes: Option<u64>,
}

impl Way {
    /// A budget of `bytes`, which gives `note`.
    fn budget(bytes: u64, note: WayNote) -> Self {
        Self {
            change: Change::Budget {
                memory: Some(bytes),
                threads: None,
            },
            note,
            then: StillNeeds::Nothing,
            needs_bytes: Some(bytes),
        }
    }

    /// The same, with `then` after its note.
    fn then(self, then: StillNeeds) -> Self {
        Self { then, ..self }
    }

    /// A machine with at least `bytes` of memory.
    fn machine(bytes: u64) -> Self {
        Self {
            change: Change::Machine(bytes),
            note: WayNote::None,
            then: StillNeeds::Nothing,
            needs_bytes: Some(bytes),
        }
    }
}

/// What a way forward changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// The budget, the threads, or both.
    Budget {
        /// The budget in bytes.
        memory: Option<u64>,
        /// The threads.
        threads: Option<NonZeroUsize>,
    },
    /// A machine with at least this many bytes of memory.
    Machine(u64),
    /// The default budget: no budget given.
    Default,
    /// The lighter value of this parameter, which its entry declares.
    Lighter(&'static str, Literal),
    /// These parameters of the call, which its entry declares for an operation it cannot
    /// run.
    Instead(&'static [(&'static str, Literal)]),
}

/// What a way forward gives (P-14, P-15, P-16, P-22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayNote {
    /// Nothing to say.
    None,
    /// The memory free now.
    Free,
    /// The default budget, this many bytes now.
    Default(u64),
    /// The least the run needs, on this many threads when it says.
    Least(Option<usize>),
    /// The least the run needs on one thread is this many bytes.
    LeastOnOne(u64),
    /// The least the run needs on all its threads, this many.
    LeastForAll(usize),
    /// The smallest budget that works, for this graph when the run `counted` it, on this
    /// many threads when it says.
    Smallest {
        /// Whether the run counted what it needs at a checkpoint.
        counted: bool,
        /// The threads.
        threads: Option<usize>,
    },
    /// The smallest budget that works for this graph on one thread is this many bytes.
    SmallestOnOne(u64),
    /// A budget that works for this graph, on this many threads.
    Works(usize),
    /// On one thread the run works in this many bytes.
    WorksOnOne(u64),
    /// The budget for all the threads the run takes, this many.
    ForAll(usize),
    /// What the entry says the change gives.
    Gives(&'static str),
}

/// What a run may still need beyond a way forward, or count after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StillNeeds {
    /// Nothing.
    Nothing,
    /// Its holders of no bound need more, by the graph: the first one, when it is named.
    Unbounded(Option<&'static str>),
    /// A build's per-node state needs more, by the input.
    PerNode,
    /// A build counts its in-adjacency once its out-adjacency is written.
    InAdjacency,
    /// A build counts the items of each node next.
    Items,
}

/// A plan that cannot run, or a budget that cannot be asked for, as data: the error
/// document of ux-contract § 6.1 without its words ([`Refusal::to_json`]), which
/// `everygraph-host` writes.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    /// `InsufficientBudget`; `UsageError` for a budget above the machine (P-16);
    /// `Unsupported` for an operation this graph or version cannot run.
    pub error: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// Why.
    pub cause: Cause,
    /// For `InsufficientBudget`: what does not fit.
    pub shortfall: Option<Shortfall>,
    /// The machine's memory in all, if known.
    pub machine_memory_bytes: Option<u64>,
    /// What would work (P-15).
    pub ways_forward: Vec<Way>,
    /// When it was decided (P-22).
    pub when: RefusedAt,
    /// The document's `cause`, as JSON: what a log of the refusal records.
    pub why: String,
}

/// Why a plan cannot run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    /// It does not fit its budget: its [`Shortfall`] says by how much.
    Budget,
    /// The budget asked for is more than the machine has in all (P-16).
    AboveMachine {
        /// The budget asked for.
        asked: u64,
        /// The memory free now.
        free: u64,
        /// The default budget now.
        default: u64,
    },
    /// The operation cannot run on this graph, or in this version.
    Cannot(CannotRun),
    /// The plan serves a kept result that the file does not hold: it was made for
    /// another file, or `run::kept` did not find it.
    NotKept,
}

/// Why an operation cannot run (`Unsupported` of ux-contract § 6.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CannotRun {
    /// Its entry says why, and the way forward (`Call::needs`).
    Declared(Unsupported),
    /// Its state of one value per node or per entry is above 1 GiB, which this target
    /// cuts into segments that the kernels do not read (wasm32, ADR 0002).
    Segmented,
    /// It holds state of no memory bound, which a stable operation may not do: a defect
    /// of its entry.
    NoBound,
    /// It reads an edge property, and this version reads none of a graph file.
    NoProperty,
    /// A forced raw copy needs its offsets in one segment and every list within one
    /// part (`Raw::decode`).
    NoRawCopy,
    /// A forced raw copy holds the out-lists only, and it reads the in-lists too.
    NoRawIn,
    /// A forced raw copy is decoded into memory, so it cannot be streamed.
    RawStreamed,
    /// A forced streamed regime reads the out-lists only, and it reads the in-lists too.
    NoStreamIn,
    /// A forced regime is not one it runs in.
    NoRegime,
    /// It needs the in-adjacency, which the file does not hold, and building it needs its
    /// offsets and entries each in one segment.
    NoTranspose,
    /// It counts the edges of each pair along the in-adjacency, which the file does not
    /// hold; in-lists built from the out-lists have no events.
    NoBuiltWeights,
    /// It needs the in-adjacency, which the lanes given to `run::run` lack.
    LacksInLists,
    /// It reads the undirected projection, which `run::execute` merges and `run::run`
    /// does not.
    LacksProjection,
    /// It reads an edge property, which the lanes given to `run::run` lack.
    LacksProperty,
}

impl CannotRun {
    /// Its name in a document (`cause.cannot`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Declared(_) => "declared",
            Self::Segmented => "segmented",
            Self::NoBound => "no_bound",
            Self::NoProperty => "no_property",
            Self::NoRawCopy => "no_raw_copy",
            Self::NoRawIn => "no_raw_in",
            Self::RawStreamed => "raw_streamed",
            Self::NoStreamIn => "no_stream_in",
            Self::NoRegime => "no_regime",
            Self::NoTranspose => "no_transpose",
            Self::NoBuiltWeights => "no_built_weights",
            Self::LacksInLists => "lacks_in_lists",
            Self::LacksProjection => "lacks_projection",
            Self::LacksProperty => "lacks_property",
        }
    }
}

/// When a refusal is decided (`when` of `docs/ux-contract.md` § 6.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RefusedAt {
    /// Before any work.
    #[default]
    Before,
    /// At the checkpoint of the run, from what it counted. The graph file is unchanged.
    Checkpoint,
}

/// How a plan is admitted (ADR 0031, step 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// Its peak is within the budget: it runs.
    Run,
    /// What it holds until its checkpoint is within the budget, and its peak is not or
    /// it has a holder of no bound: it runs to its checkpoint, and is decided there.
    Checkpoint,
    /// It is refused before any work.
    Refused,
}

/// What a plan needs that the budget does not have (P-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortfall {
    /// All the plan needs on its threads: the state, the readers' buffers, and what the
    /// open graph and the session hold.
    pub needs_bytes: u64,
    /// The threads the call would take: before any work, what it needs is on them.
    pub threads: usize,
    /// What it needs, before any work; `None` at a checkpoint, where it is what the run
    /// counted.
    pub parts: Option<Breakdown>,
    /// At a checkpoint of a build, what the budgets it names are.
    pub named: Option<NamedBudget>,
    /// At the checkpoint of a run, the lists its kernel counted, with the words its
    /// entry names them in ([`Entry::checkpoint`](everygraph_kernels::operation::Entry)).
    pub lists: Option<(&'static str, ListCounts)>,
    /// Whether the edges stay on disk, whatever the budget.
    pub on_disk: bool,
    /// The budget.
    pub budget_bytes: u64,
    /// The exact smallest budget that fits, on one thread (P-14), also when the machine
    /// has less; `None` when the plan has no bound.
    pub smallest_budget_bytes: Option<u64>,
    /// Whether this machine has less memory in all than the least the plan needs, so
    /// that no budget on it is enough.
    pub beyond_machine: bool,
    /// The nodes of the arithmetic.
    pub nodes: u64,
    /// The bytes each node needs, rounded down: `nodes × bytes_each` is most of the
    /// state.
    pub bytes_each: u64,
}

/// What a plan needs, in the terms of P-13.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Breakdown {
    /// Per-node state of this many bytes, which `nodes × bytes_each` of the shortfall
    /// says, with the representation the run holds, and the rest.
    PerNode {
        /// The state.
        bytes: u64,
        /// The representation it holds beside: the raw copy, the projection, the
        /// in-lists.
        with: Option<Representation>,
    },
    /// The largest holders of the largest stage, and the rest.
    Holders(Vec<Part>),
}

/// One holder that a refusal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// What it holds.
    pub name: &'static str,
    /// The bytes the plan counts for it.
    pub bytes: u64,
    /// The count and the bytes of each, when its figure is one count times a size.
    pub each: Option<(u64, u64)>,
}

/// What the budgets of a refusal at a build's checkpoint are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedBudget {
    /// The exact smallest that works: every stage of the build is counted.
    Exact,
    /// The least the out-adjacency needs, at the first cut of a build whose
    /// transposition makes a cut of its own once the out-adjacency is written.
    OutAdjacency,
    /// A budget that reaches the cut, once the input's identifiers are collected: the
    /// items of each node are counted there. It rests on bounds of the identifiers'
    /// count and lengths, so it is not a lower bound.
    Identifiers,
}

/// An estimate of a count of bytes: a value, an interval, and its basis (ux-contract
/// P-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimate {
    /// The value.
    pub value: u64,
    /// The interval's lower end.
    pub low: u64,
    /// The interval's upper end, a bound.
    pub high: u64,
    /// `exact`, `sampled` or `model`.
    pub basis: &'static str,
}

impl Estimate {
    fn exact(value: u64) -> Self {
        Self {
            value,
            low: value,
            high: value,
            basis: "exact",
        }
    }
}

/// One phase of a plan: its name as progress shows it, whether a stored result serves
/// it, the edge bytes it reads and the advice its reads get.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phase {
    /// The name (`^[a-z]{1,11}$`).
    pub name: &'static str,
    /// Served by a stored result (P-12): it reads no edges.
    pub kept: bool,
    /// The bytes of compressed edges it reads: the counted work of `docs/ux-contract.md`
    /// § 1, "long operation". `None` for a search, whose passes its levels set.
    pub bytes_read: Option<Estimate>,
    /// How its reads are advised.
    pub advice: AccessHint,
}

/// A holder of a plan's memory (`holders` of `docs/ux-contract.md` § 3.6): the kernel's,
/// as its registry entry declares them, and the planner's own (the open graph's indexes,
/// the readers' buffers, the representations built or kept, the reserve). It belongs to
/// one [`Stage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanHolder {
    /// What it holds.
    pub name: &'static str,
    /// The bytes it needs at the least.
    pub least: u64,
    /// The bytes it can reach; `None` when no bound is known before the run.
    pub most: Option<u64>,
    /// Whether it works in less than `most`: it spills to scratch or shrinks.
    pub elastic: bool,
    /// Whether it gives its memory back to a plan that needs it: an elastic holder, or a
    /// representation the session keeps beside the run, which a plan it does not fit
    /// beside drops.
    pub reclaimable: bool,
    /// Whether the run holds only its least until its checkpoint: a holder of an entry
    /// with a checkpoint ahead that is not exact. The kernel reserves none of it before
    /// the checkpoint, whether it says there what it counted for it or not.
    counted: bool,
    /// Whether the ledger holds it before the run begins: the open graph's indexes, a
    /// representation the session keeps. The run's own budget does not count it.
    before: bool,
    /// The count and the bytes of each, when its figure is one count times a size: the
    /// threads' read buffers, a value per node.
    each: Option<(u64, u64)>,
    /// Whether its figure grows with the nodes alone, or not at all: not with the
    /// entries or the threads.
    per_node: bool,
}

impl PlanHolder {
    /// Exactly `bytes`.
    fn exact(name: &'static str, bytes: u64) -> Self {
        Self {
            name,
            least: bytes,
            most: Some(bytes),
            elastic: false,
            reclaimable: false,
            counted: false,
            before: false,
            each: None,
            per_node: true,
        }
    }

    /// At most `bytes`; no least is known.
    fn upper(name: &'static str, bytes: u64) -> Self {
        Self {
            least: 0,
            ..Self::exact(name, bytes)
        }
    }

    /// The holder of an entry, on a graph of `counts`; of a run with a `checkpoint`
    /// ahead, before which its kernel reserves no holder that is not exact.
    fn of(h: &everygraph_kernels::operation::Holder, counts: &Counts, checkpoint: bool) -> Self {
        let (least, most) = (h.least(counts), h.most(counts));
        let grows = |b: &Bytes| b.per_entry > 0 || b.per_worker > 0;
        let each = h.most.and_then(|b| b.term(counts)).filter(|&(n, each)| {
            (least == 0 || Some(least) == most) && n.checked_mul(each) == most
        });
        Self {
            name: h.name,
            least,
            most,
            elastic: h.elastic.is_some(),
            reclaimable: h.elastic.is_some(),
            counted: checkpoint && most != Some(least),
            before: false,
            each,
            per_node: !grows(&h.least) && !h.most.as_ref().is_some_and(grows),
        }
    }

    /// The same, as `count` items of `each` bytes when that is its figure.
    fn times(self, count: u64, each: u64) -> Self {
        Self {
            each: (each > 0 && count.checked_mul(each) == self.most).then_some((count, each)),
            ..self
        }
    }

    /// `bytes` of a representation, as exact as the build of `built` says.
    fn built(rep: Representation, bytes: u64, built: &represent::Built) -> Self {
        let name = represent::built(rep).holds;
        if built.exact {
            Self::exact(name, bytes)
        } else {
            Self::upper(name, bytes)
        }
    }

    /// A representation that a run does not hold.
    fn none(rep: Representation) -> Self {
        Self::exact(represent::built(rep).holds, 0)
    }

    /// The bytes a plan counts for it: its most, or its least when it works in less or
    /// has no bound.
    #[must_use]
    pub fn planned(&self) -> u64 {
        match self.most {
            Some(most) if !self.elastic => most,
            _ => self.least,
        }
    }

    /// The bytes it holds until the run's checkpoint: its least when the kernel reserves
    /// it only after, else what the plan counts for it.
    fn counting(&self) -> u64 {
        if self.counted {
            self.least
        } else {
            self.planned()
        }
    }
}

/// A stage of a run (ADR 0031, step 1): a moment of it, with the holders it holds
/// together. The plan's peak is its largest stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    /// Its name: `opening` for the opening of the graph file, `result` for what is held
    /// once the run is done ([`Request::after`]), else the name of the phase it is
    /// (`transposing`, the operation's).
    pub name: &'static str,
    /// Its holders, the memory outside the ledger (P-21) last.
    pub holders: Vec<PlanHolder>,
    /// The bytes the plan counts for it: what it counts for each holder in the ledger
    /// ([`PlanHolder::planned`]), and the memory outside the ledger beside those.
    pub bytes: u64,
    /// The bytes it holds until the run's checkpoint: as `bytes`, with each holder of
    /// the entry that is not exact at its least. `bytes`, in a run without a checkpoint
    /// ahead.
    pub counting: u64,
}

impl Stage {
    /// The stage `name` that holds `ledger` in the ledger, and beside it the reserve of a
    /// call on `threads` threads that maps `mapped` bytes. Holders of no bytes are left
    /// out.
    fn new(name: &'static str, mut ledger: Vec<PlanHolder>, threads: usize, mapped: u64) -> Self {
        ledger.retain(|h| h.most != Some(0));
        let reserve = |bytes| everygraph_core::reserve(threads, mapped, bytes);
        let planned = total(ledger.iter().map(PlanHolder::planned));
        let counting = total(ledger.iter().map(PlanHolder::counting));
        let outside = PlanHolder {
            least: reserve(total(ledger.iter().map(|h| h.least))),
            most: most(&ledger).map(reserve),
            ..PlanHolder::exact("memory outside the ledger", 0)
        };
        ledger.push(outside);
        Self {
            name,
            holders: ledger,
            bytes: planned.saturating_add(reserve(planned)),
            counting: counting.saturating_add(reserve(counting)),
        }
    }

    /// The bytes it needs at the least: its holders' least together.
    #[must_use]
    pub fn least(&self) -> u64 {
        total(self.holders.iter().map(|h| h.least))
    }

    /// The bytes it can reach: its holders' most together; `None` when one has no
    /// bound.
    #[must_use]
    pub fn most(&self) -> Option<u64> {
        most(&self.holders)
    }
}

/// The name of the stage that opens the graph file.
const OPENING: &str = "opening";

/// The name of the stage after the run: the caller holds the result and what it takes
/// beside it ([`Request::after`]).
const RESULT: &str = "result";

/// Bytes together.
fn total(bytes: impl Iterator<Item = u64>) -> u64 {
    bytes.fold(0, u64::saturating_add)
}

/// The most `holders` can reach together; `None` when one has no bound.
fn most(holders: &[PlanHolder]) -> Option<u64> {
    holders
        .iter()
        .try_fold(0, |sum: u64, h| Some(sum.saturating_add(h.most?)))
}

/// Where a plan takes a representation from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// The graph file holds it.
    File,
    /// The session kept it from an earlier call.
    Held,
    /// The run builds it first, and the session keeps it.
    Build,
}

/// A plan (ux-contract § 3.2): what an operation will do and cost, or why it cannot.
#[derive(Clone, Debug)]
pub struct Plan {
    call: Call,
    needs: Needs,
    stored: bool,
    graph: GraphFacts,
    machine: Machine,
    /// What was asked: admission and the checkpoint plan again from it.
    request: Request,
    budget: u64,
    /// The part of the budget the process holds outside the ledger.
    reserve: u64,
    budget_from: Origin,
    threads: NonZeroUsize,
    threads_from: Origin,
    regime: Regime,
    tier: Tier,
    build_raw: bool,
    supplies: Supplies,
    drops: Vec<Representation>,
    settings: Settings,
    /// The read window of the streamed regime; 0 in the others.
    window: usize,
    read_mode: ReadMode,
    read_why: ReadWhy,
    resident: Resident,
    cost: cost::Cost,
    stages: Vec<Stage>,
    /// What the run's own budget holds at the most ([`Plan::run_bytes`]).
    run: u64,
    phases: Vec<Phase>,
    refusal: Option<Refusal>,
    /// The facts of the run that made the result the plan serves ([`Plan::with_measured`]).
    measured: Option<RunFacts>,
}

/// Decides how `call` runs on `graph` (module documentation). When the plan does not fit
/// on the threads it would choose, it takes fewer: each holds a reader, and the thread
/// count never changes a result (DESIGN D14). A plan that still does not fit is admitted
/// to its checkpoint when its entry declares one and what it holds until there fits
/// ([`Band`]); else it is refused. So is a plan with a checkpoint ahead and a holder of
/// no bound. A refused plan is the plan on the threads it would choose: its refusal names
/// what that plan needs, and the smallest budget over every thread count, which is the
/// one of a single thread.
///
/// # Errors
///
/// A usage error (P-16) when the budget asked for is more than the machine's memory in
/// all: it is never lowered.
pub fn plan(
    call: &Call,
    graph: &GraphFacts,
    machine: &Machine,
    request: &Request,
) -> Result<Plan, Box<Refusal>> {
    let memory = machine.memory;
    let threads_from = request.threads.map_or(Origin::Default, |(_, from)| from);
    let first = first_threads(graph, machine, request);
    let budget = match request.memory {
        Some((bytes, _)) => {
            if let Some(m) = memory.filter(|m| bytes > m.total()) {
                return Err(Box::new(document::too_much(
                    call.name(),
                    bytes,
                    &m,
                    first.get(),
                )));
            }
            bytes
        }
        // The default (P-11). Where the platform reports no memory figure, it is the
        // smallest budget that fits the plan on the threads it chooses: the peak of the
        // plan with no limit. The budget then stands for the memory the page cache could
        // use and leaves it none, so a stored data part stays on disk.
        None => memory.map_or_else(
            || choose(call, graph, machine, request, u64::MAX, first).peak_bytes(),
            |m| m.default_budget(first.get()),
        ),
    };
    // A call inside a process's ledger has at most what the ledger leaves it: its
    // default is the smaller of that and what the system has available now.
    let budget = request.room.map_or(budget, |room| budget.min(room));
    let budget_from = request.memory.map_or(Origin::Default, |(_, from)| from);
    let at = |threads| Plan {
        budget_from,
        threads_from,
        ..choose(call, graph, machine, request, budget, threads)
    };
    // Threads fall only when the plan does not fit on more: the regime never changes
    // them, so they do not drop where the data part comes to fit the page cache.
    let mut plan = at(first);
    let full = plan.clone();
    if request.force.threads.is_none() {
        let mut t = first.get();
        while plan.peak_bytes() > budget && t > 1 {
            t -= 1;
            plan = at(NonZeroUsize::new(t).unwrap_or(NonZeroUsize::MIN));
        }
    }
    let builds_in = plan.supplies.inn == Some(Supply::Build);
    let refusal = if let Some(refused) = run::unsupported(call, graph.directed) {
        Some(CannotRun::Declared(refused))
    } else if !cost::one_segment(graph, &plan.needs) {
        Some(CannotRun::Segmented)
    } else if !plan.bounded() && call.entry().sheet.stability == Stability::Stable {
        Some(CannotRun::NoBound)
    } else if plan.needs.reads(Representation::Property) {
        Some(CannotRun::NoProperty)
    } else if plan.tier == Tier::Raw && !cost::raw_fits(graph) {
        Some(CannotRun::NoRawCopy)
    } else if plan.tier == Tier::Raw && plan.reads_in() {
        Some(CannotRun::NoRawIn)
    } else if plan.tier == Tier::Raw && plan.regime == Regime::Streamed {
        Some(CannotRun::RawStreamed)
    } else if plan.regime == Regime::Streamed && !plan.streams() {
        Some(CannotRun::NoStreamIn)
    } else if !call.entry().sheet.regimes.contains(&plan.regime) {
        Some(CannotRun::NoRegime)
    } else if builds_in && !represent::transposable(graph) {
        Some(CannotRun::NoTranspose)
    } else if builds_in && plan.needs.reads(Representation::Events) && graph.repeats {
        Some(CannotRun::NoBuiltWeights)
    } else {
        None
    };
    if let Some(refused) = refusal {
        plan.refusal = Some(document::unsupported(call, refused));
    } else if plan.counting_bytes() > budget {
        // The refused plan is the one on the threads the call would take: its refusal
        // names what that needs, and the smallest budget, on the fewest threads. At its
        // checkpoint a run keeps its threads: the refused plan is the one it runs, and
        // the budget for all the threads the call takes is the other way forward.
        let on = |c: &Call| choose(c, graph, machine, request, budget, plan.threads);
        let full = request.counted.as_ref().map_or(full, |c| at(c.all));
        let refusal = document::refusal(&full, &plan, &on);
        let shown = if request.counted.is_some() {
            plan
        } else {
            full
        };
        plan = Plan {
            refusal: Some(refusal),
            ..shown
        };
    }
    Ok(plan)
}

/// The threads `call` takes when its plan fits: those forced, else as many as the graph
/// gives work to, up to the cap the request or the machine sets.
fn first_threads(graph: &GraphFacts, machine: &Machine, request: &Request) -> NonZeroUsize {
    let cap = request.threads.map_or(machine.cores, |(cap, _)| cap);
    request
        .force
        .threads
        .unwrap_or_else(|| cost::threads(graph, cap))
}

/// Where a run of a call that `needs` what it says on `graph` takes the in-lists and the
/// projection from, when the session keeps what `held` says.
fn supplies(needs: &Needs, graph: &GraphFacts, held: &dyn Fn(Representation) -> bool) -> Supplies {
    if !graph.directed {
        return Supplies {
            inn: None,
            projection: None,
        };
    }
    let kept_or_built = |rep| {
        if held(rep) {
            Supply::Held
        } else {
            Supply::Build
        }
    };
    let projection = needs
        .reads(Representation::Projection)
        .then(|| kept_or_built(Representation::Projection));
    let inn = if projection == Some(Supply::Held) {
        None
    } else if graph.inn.is_some()
        && (needs.reads(Representation::Projection) || needs.reads(Representation::InLists))
    {
        Some(Supply::File)
    } else if needs.requires_in() {
        Some(kept_or_built(Representation::InLists))
    } else {
        None
    };
    Supplies { inn, projection }
}

/// Whether a run reads what its session keeps of `rep`: a run on `tier` that does not
/// build its raw copy reads the copy kept; a run whose `supplies` take the in-lists or
/// the projection from the session reads those. A kept result is served without them.
fn reads_kept(
    kept_result: bool,
    (tier, builds_raw): (Tier, bool),
    supplies: Supplies,
    rep: Representation,
) -> bool {
    !kept_result
        && match rep {
            Representation::Raw => tier == Tier::Raw && !builds_raw,
            Representation::InLists => supplies.inn == Some(Supply::Held),
            Representation::Projection => supplies.projection == Some(Supply::Held),
            Representation::Degrees | Representation::Events | Representation::Property => false,
        }
}

/// The plan of `call` on `threads` threads within `budget`, before the refusal.
fn choose(
    call: &Call,
    graph: &GraphFacts,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
) -> Plan {
    // The process holds memory no ledger counts: the reserve comes out of the budget
    // first, and every choice below is made in what is left (P-21).
    let (whole, budget) = (
        budget,
        everygraph_core::ledger_within(budget, threads.get(), graph.bytes),
    );
    let needs = call.needs(graph.directed).unwrap_or(Needs::OUT);
    let usable = |rep| request.held.iter().any(|h| h.rep == rep && h.usable);
    let supplies = supplies(&needs, graph, &usable);
    let counted = request.counted.as_ref();
    // Whether a run on `tier` decodes the raw copy first.
    let builds_raw = |tier| tier == Tier::Raw && !usable(Representation::Raw) && !graph.kept;
    // What a run on `tier` reads of what the session keeps; the rest counts beside the
    // run when it fits, and is dropped first when it does not or is of another graph.
    let uses = |tier, rep| reads_kept(graph.kept, (tier, builds_raw(tier)), supplies, rep);
    let of = |tier| {
        let on = cost::On {
            graph,
            threads,
            tier,
            pages: machine.pages,
            counted: counted.map(|c| c.holders.as_slice()),
        };
        let mut cost = cost::Cost::of(call, &needs, &on, supplies);
        // What the run reads of what the session keeps holds what the session holds,
        // not what the graph's counts say: statistics that lie do not change it.
        for h in request
            .held
            .iter()
            .filter(|h| h.usable && uses(tier, h.rep))
        {
            let read = match h.rep {
                Representation::Raw => &mut cost.raw,
                Representation::InLists => &mut cost.inn,
                Representation::Projection => &mut cost.projection,
                Representation::Degrees | Representation::Events | Representation::Property => {
                    continue;
                }
            };
            *read = PlanHolder::exact(read.name, h.bytes);
            // The stages that build another representation from it hold it too (the
            // projection, merged from the kept in-lists).
            let name = read.name;
            let beside = cost.builds.iter_mut().flat_map(|b| b.holds.iter_mut());
            for hold in beside.filter(|hold| hold.name == name) {
                *hold = PlanHolder::exact(name, h.bytes);
            }
        }
        cost
    };
    let (compressed, raw) = (of(Tier::Compressed), of(Tier::Raw));
    // Whether a run on `tier` builds `rep` first, in a stage of its own.
    let builds = |tier, rep| match rep {
        Representation::Raw => builds_raw(tier),
        _ => !graph.kept && tier == Tier::Compressed,
    };
    // The stages of a run of `cost` on `tier`, in the ledger, and what the session keeps
    // that the run drops first. A kept result is read into the budget instead of
    // computed. The open file holds its indexes in every stage after its opening, and so
    // does what the session keeps beside the run, when it fits. A run under way drops
    // nothing: the plan of what it counted counts all that its session keeps. So nothing
    // is kept beside a run that has no bound until its checkpoint, where what it needs is
    // not known. (A bounded run that goes to its checkpoint has its peak above the
    // budget: nothing fits beside it either.)
    let stages_of = |tier: Tier, cost: &cost::Cost| {
        let under_way = counted.is_some();
        let undecided = !graph.kept
            && call.entry().checkpoint.is_some()
            && !under_way
            && cost.unknown.is_some();
        let mut stages: Vec<(&'static str, Vec<PlanHolder>)> = Vec::new();
        if graph.kept {
            stages.push((
                cost.phase,
                vec![PlanHolder::upper("kept result", cost.output)],
            ));
        } else {
            for b in cost.builds.iter().filter(|b| builds(tier, b.rep)) {
                stages.push((represent::built(b.rep).phase, b.holds.clone()));
            }
            stages.push((cost.phase, cost.holders()));
        }
        // Once the run is done its working memory is free: the session keeps the
        // representations, and the caller holds the result and takes its own bytes.
        if request.after > 0 {
            let mut after = vec![
                PlanHolder::upper("result", cost.output),
                PlanHolder::exact("rows", request.after),
            ];
            if !graph.kept {
                after.extend([cost.raw, cost.inn, cost.projection]);
            }
            stages.push((RESULT, after));
        }
        let indexes = PlanHolder {
            before: true,
            ..PlanHolder::exact("graph indexes", graph.held)
        };
        let mut beside = Vec::new();
        let mut drops = Vec::new();
        for h in &request.held {
            if h.usable && uses(tier, h.rep) {
                continue;
            }
            let peak = stages
                .iter()
                .map(|(_, s)| total(s.iter().chain(&beside).map(PlanHolder::planned)))
                .max()
                .unwrap_or(0)
                .saturating_add(graph.held);
            let fits = under_way || (!undecided && peak.saturating_add(h.bytes) <= budget);
            if h.usable && fits {
                beside.push(PlanHolder {
                    reclaimable: true,
                    before: true,
                    ..PlanHolder::exact(represent::built(h.rep).holds, h.bytes)
                });
            } else {
                drops.push(h.rep);
            }
        }
        let read = [
            Representation::Raw,
            Representation::InLists,
            Representation::Projection,
        ]
        .map(|rep| uses(tier, rep).then(|| represent::built(rep).holds));
        for (_, s) in &mut stages {
            for h in s.iter_mut() {
                h.before = read.contains(&Some(h.name));
            }
            s.insert(0, indexes);
            s.extend(&beside);
        }
        if graph.opened > 0 {
            let opening = PlanHolder::exact("opening the graph file", graph.opened);
            stages.insert(0, (OPENING, vec![opening]));
        }
        (stages, drops)
    };
    // The most a run of `stages` holds in the ledger: its largest stage.
    let ledger = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        stages
            .iter()
            .map(|(_, s)| total(s.iter().map(PlanHolder::planned)))
            .max()
            .unwrap_or(0)
    };
    // The raw copy holds the out-lists only: a run that reads the in-lists or the
    // projection, or builds them, reads the compressed lists. It is in memory: a forced
    // stream reads the compressed lists too. A copy the session keeps is read when the
    // plan on it fits. When neither plan fits, the plan is the one that needs less: its
    // refusal names the smallest budget. A kept result reads no copy.
    let tier = request.force.tier.unwrap_or_else(|| {
        let reads = !graph.kept
            && usable(Representation::Raw)
            && needs.reads(Representation::Raw)
            && request.force.regime != Some(Regime::Streamed)
            && supplies.inn.is_none()
            && supplies.projection.is_none()
            && cost::raw_fits(graph);
        let on_copy = reads && {
            let on = |tier, cost| ledger(&stages_of(tier, cost).0);
            let (copy, lists) = (on(Tier::Raw, &raw), on(Tier::Compressed, &compressed));
            copy <= budget || (lists > budget && copy < lists)
        };
        if on_copy { Tier::Raw } else { Tier::Compressed }
    });
    let cost = if tier == Tier::Raw { raw } else { compressed };
    let build_raw = builds_raw(tier);
    let (stages, drops) = stages_of(tier, &cost);
    let room = budget.saturating_sub(ledger(&stages));
    // The plan's peak, as `Stage::new` counts it, for the stages `stages` of a run.
    let peak = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        let ledger = ledger(stages);
        ledger.saturating_add(everygraph_core::reserve(threads.get(), graph.bytes, ledger))
    };
    let cached = graph.stored.and_then(|s| s.cached).unwrap_or(0);
    // M of the in-memory plan, or where the system reports no memory figure, what the
    // budget leaves beside it and what the ledger holds elsewhere.
    let beside = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        page_cache(machine.memory, request.elsewhere, peak(stages))
            .unwrap_or_else(|| whole.saturating_sub(request.elsewhere.saturating_add(peak(stages))))
    };
    // The data part is in memory: a graph that was never written, or a data part that the
    // page cache can keep beside the run. M counts what the page cache holds of it once:
    // a data part it holds but cannot keep beside the run's peak is evicted by the run. A
    // raw copy is in memory.
    let in_memory = tier == Tier::Raw || graph.stored.is_none() || cost.data <= beside(&stages);
    let scans = supplies.inn.is_none()
        && supplies.projection.is_none()
        && call.entry().sheet.regimes.contains(&Regime::Streamed);
    // A stream of the edges, when the run could read one: its readers' windows are in
    // the budget.
    let stream = (tier == Tier::Compressed && scans).then(|| {
        let reads = counted.map(|c| c.window);
        let (cost, window) = cost::streamed(cost.clone(), graph, budget, reads);
        let stages = stages_of(tier, &cost);
        (cost, window, stages)
    });
    let regime = request.force.regime.unwrap_or_else(|| {
        if in_memory && ledger(&stages) <= budget {
            Regime::InMemory
        } else if cost.access == everygraph_kernels::operation::Access::Scan
            && stream
                .as_ref()
                .is_some_and(|(_, _, (stages, _))| ledger(stages) <= budget)
        {
            Regime::Streamed
        } else {
            Regime::Mapped
        }
    });
    let (cost, window, stages, drops) = match stream {
        Some((cost, window, (stages, drops))) if regime == Regime::Streamed => {
            (cost, window, stages, drops)
        }
        _ => (cost, 0, stages, drops),
    };
    let settings = if window > 0 {
        Compressed::settings_for(graph.entries, graph.data_bytes, window)
    } else {
        Settings {
            prefetch: regime != Regime::InMemory
                && cost.access != everygraph_kernels::operation::Access::Scan,
            ..Settings::default()
        }
    };
    let resident = if regime != Regime::InMemory
        || tier == Tier::Raw
        || graph.stored.is_none()
        || machine.memory.is_none()
        || cost.data <= room
    {
        Resident::Budget
    } else if cached >= cost.data {
        Resident::Cached
    } else {
        Resident::Kept(beside(&stages))
    };
    let free = page_cache(machine.memory, request.elsewhere, peak(&stages));
    let (read_mode, read_why) = read_mode(regime, graph, free, request.force.read_mode);
    let advice = request.force.advice.unwrap_or(match tier {
        Tier::Raw => AccessHint::Normal,
        Tier::Compressed => advice(false, regime, cost.data, room),
    });

    let mut phases = Vec::new();
    for b in cost.builds.iter().filter(|b| builds(tier, b.rep)) {
        phases.push(Phase {
            name: represent::built(b.rep).phase,
            kept: false,
            bytes_read: Some(Estimate::exact(b.work.bytes_read)),
            advice: if b.rep == Representation::Raw {
                AccessHint::Sequential
            } else {
                advice
            },
        });
    }
    phases.push(Phase {
        name: cost.phase,
        kept: graph.kept,
        bytes_read: if graph.kept || tier == Tier::Raw {
            Some(Estimate::exact(0))
        } else {
            bytes_read(&cost)
        },
        advice,
    });
    // The process holds memory no ledger counts (P-21): each stage holds a reserve of its
    // own, so that a plan's peak is what the process holds.
    let reserve = everygraph_core::reserve(threads.get(), graph.bytes, ledger(&stages));
    let run = stages
        .iter()
        .filter(|(name, _)| ![OPENING, RESULT].contains(name))
        .map(|(_, s)| total(s.iter().filter(|h| !h.before).map(PlanHolder::planned)))
        .max()
        .unwrap_or(0);
    let stages = stages
        .into_iter()
        .map(|(name, holders)| Stage::new(name, holders, threads.get(), graph.bytes))
        .collect();
    let stored = call
        .result(Shape {
            directed: graph.directed,
            in_lists: graph.has_in(),
        })
        .stored;
    Plan {
        call: call.clone(),
        needs,
        stored,
        graph: graph.clone(),
        machine: *machine,
        request: request.clone(),
        budget: whole,
        reserve,
        budget_from: Origin::Default,
        threads,
        threads_from: Origin::Default,
        regime,
        tier,
        build_raw,
        supplies,
        drops,
        settings,
        window,
        read_mode,
        read_why,
        resident,
        cost,
        stages,
        run,
        phases,
        refusal: None,
        measured: None,
    }
}

/// Where an in-memory plan finds its graph's data part in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resident {
    /// In the budget beside the holders, or in memory already: the raw copy, a graph that
    /// was never written. Also where the system reports no memory figure, for which the
    /// budget stands for that memory, and the value of the other regimes.
    Budget,
    /// The page cache holds it, and can keep it beside the run.
    Cached,
    /// The page cache can keep it: it could use this many bytes beside the run (M).
    Kept(u64),
}

/// Why a plan reads its edges in its read mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadWhy {
    /// Not a stream of a graph file: through its memory map.
    Map,
    /// Not a stream of a graph file: from memory.
    Memory,
    /// The caller forced it.
    Forced,
    /// The page cache holds this many bytes of the edges, and can keep the rest only with
    /// them.
    Cached(u64),
    /// The page cache can keep the edges: it could use this many bytes beside the run.
    Fits(u64),
    /// It cannot: it could use this many bytes beside the run, what it holds of the
    /// edges included.
    TooSmall(u64),
    /// The memory free is not known.
    Unknown,
    /// Direct reads were chosen, and cannot be.
    NoDirect(NoDirect),
}

/// The read mode of a plan in `regime` on `graph`, when the page cache could use `free`
/// bytes beside the run ([`page_cache`]), and why (module documentation). Data the page
/// cache holds, or can keep beside what it holds, is never read direct; a few pages it
/// holds (the read-ahead of opening the file's index) do not decide.
fn read_mode(
    regime: Regime,
    graph: &GraphFacts,
    free: Option<u64>,
    forced: Option<ReadMode>,
) -> (ReadMode, ReadWhy) {
    let stored = match graph.stored {
        Some(s) if regime == Regime::Streamed => s,
        Some(_) => return (ReadMode::Mapped, ReadWhy::Map),
        None => return (ReadMode::Mapped, ReadWhy::Memory),
    };
    let data = graph.data_bytes;
    let cached = stored.cached.unwrap_or(0).min(data);
    let chosen = match (forced, free) {
        (Some(mode), _) => (mode, ReadWhy::Forced),
        _ if cached >= data => (ReadMode::Buffered, ReadWhy::Cached(cached)),
        (None, None) => (ReadMode::Buffered, ReadWhy::Unknown),
        (None, Some(free)) if free < data => (ReadMode::Direct, ReadWhy::TooSmall(free)),
        (None, Some(free)) if cached > 0 && free - cached < data => {
            (ReadMode::Buffered, ReadWhy::Cached(cached))
        }
        (None, Some(free)) => (ReadMode::Buffered, ReadWhy::Fits(free)),
    };
    match (chosen, stored.direct) {
        ((ReadMode::Direct, _), Err(no)) => (ReadMode::Buffered, ReadWhy::NoDirect(no)),
        _ => chosen,
    }
}

/// M of ADR 0031, step 2: the memory the operating system could give the page cache
/// beside a run whose plan's peak is `peak`, while the process's ledger holds `elsewhere`
/// for other calls; `None` when the system reports no memory figure. It is the memory
/// available now ([`SystemMemory::available`]): the smaller of the machine's (Linux
/// `MemAvailable`, Windows' available physical memory) and what a limit leaves. Each
/// counts the page cache that the system can reclaim, the bytes of the data part it holds
/// among them, exactly once: `MemAvailable` counts it, a control group's figure leaves its
/// file pages out of the usage (`everygraph_io::SystemMemoryProbe`), and a job object's
/// commit charge holds none. Pages charged to another control group are not counted,
/// which can only choose a stream where the map would have fitted. Under a limit equal to
/// the budget, M is what the budget leaves beside the plan.
fn page_cache(memory: Option<SystemMemory>, elsewhere: u64, peak: u64) -> Option<u64> {
    Some(
        memory?
            .available()
            .saturating_sub(elsewhere.saturating_add(peak)),
    )
}

/// The edge bytes the kernel of `cost` reads, as whole passes over the data parts it
/// reads; `high` is a bound. `None` for a search: a bottom-up step scans the lists again
/// at each level, so its levels set its passes.
fn bytes_read(cost: &cost::Cost) -> Option<Estimate> {
    let Times::Between(low, high) = cost.passes else {
        return None;
    };
    Some(Estimate {
        value: high.saturating_mul(cost.data),
        low: low.saturating_mul(cost.data),
        high: high.saturating_mul(cost.data),
        basis: "model",
    })
}

/// How a filtered view is held (ADR 0010; `edge_map::View`). Either gives the same
/// bits (DESIGN D14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewForm {
    /// A mask over the parent's lists: the bitsets, the map to parent ids and the
    /// offsets.
    Mask,
    /// The view's own lists, copied once into the budget.
    Materialized,
}

/// Bytes of a materialized view of `nodes` nodes and `entries` entries: its offsets and
/// targets (`edge_map::Raw`).
#[must_use]
pub fn materialized_bytes(nodes: u32, entries: u64) -> u64 {
    8 * (u64::from(nodes) + 1) + 4 * entries
}

/// The form of a view of `nodes` nodes and `entries` entries for work that reads every
/// list `passes` times, with `room` bytes of the budget free beside the work: materialized
/// when the work reads its lists more than once and the copy fits `room`; a mask
/// otherwise.
///
/// This rule is provisional (ADR 0010: the selectivity threshold is not ratified). In
/// the lab the materialized view ran each `PageRank` iteration faster than the mask at
/// every selectivity measured (1–90 %, orkut), and its build cost about one to two and a
/// half unfiltered iterations; the mask was ahead for work of one pass (BFS at 50 %)
/// and on memory. #93's crossover measurement replaces it.
#[must_use]
pub fn view_form(passes: u32, nodes: u32, entries: u64, room: u64) -> ViewForm {
    if passes >= 2 && materialized_bytes(nodes, entries) <= room {
        ViewForm::Materialized
    } else {
        ViewForm::Mask
    }
}

impl Plan {
    /// Whether it is admitted: it runs, or runs to its checkpoint ([`Band`]).
    #[must_use]
    pub fn fits(&self) -> bool {
        self.refusal.is_none()
    }

    /// How it is admitted.
    #[must_use]
    pub fn band(&self) -> Band {
        // The peak of a plan without a bound counts its holder of no bound at its
        // least: with a checkpoint ahead, what the run needs is known only there.
        let ahead = self.call.entry().checkpoint.is_some() && self.request.counted.is_none();
        if self.refusal.is_some() {
            Band::Refused
        } else if self.peak_bytes() > self.budget || (ahead && !self.bounded()) {
            Band::Checkpoint
        } else {
            Band::Run
        }
    }

    /// Why not, when it does not fit.
    #[must_use]
    pub fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// The call.
    #[must_use]
    pub fn call(&self) -> &Call {
        &self.call
    }

    /// What the call reads of the graph.
    #[must_use]
    pub fn needs(&self) -> &Needs {
        &self.needs
    }

    /// Whether its result on the whole graph is kept in the graph file.
    #[must_use]
    pub fn stored(&self) -> bool {
        self.stored
    }

    /// The memory budget in bytes.
    #[must_use]
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// The part of the plan's peak that the process holds outside the ledger (P-21):
    /// the process itself, its threads, and the page tables of the graph file and of
    /// the ledger.
    #[must_use]
    pub fn reserve(&self) -> u64 {
        self.reserve
    }

    /// The most the run's ledger may hold: the budget less the reserve
    /// ([`everygraph_core::ledger_within`]).
    #[must_use]
    pub fn ledger(&self) -> u64 {
        everygraph_core::ledger_within(self.budget, self.threads.get(), self.graph.bytes)
    }

    /// The threads to run on.
    #[must_use]
    pub fn threads(&self) -> NonZeroUsize {
        self.threads
    }

    /// The regime.
    #[must_use]
    pub fn regime(&self) -> Regime {
        self.regime
    }

    /// The decode tier.
    #[must_use]
    pub fn tier(&self) -> Tier {
        self.tier
    }

    /// Whether the run decodes the raw copy first, for the session to keep.
    #[must_use]
    pub fn builds_raw(&self) -> bool {
        self.build_raw
    }

    /// Where the run takes a directed graph's in-lists from, when it reads them.
    #[must_use]
    pub fn in_lists(&self) -> Option<Supply> {
        self.supplies.inn
    }

    /// Where the run takes a directed graph's undirected projection from, when it reads
    /// it.
    #[must_use]
    pub fn projection(&self) -> Option<Supply> {
        self.supplies.projection
    }

    /// Whether the run drops what the session keeps of `rep` first: it does not fit
    /// beside the run, or it is of another graph.
    #[must_use]
    pub fn drops(&self, rep: Representation) -> bool {
        self.drops.contains(&rep)
    }

    /// Whether the run reads what its session keeps of `rep`: the raw copy it runs on,
    /// the in-lists or the projection it takes from the session. What the session keeps
    /// and the run neither reads nor drops is counted beside the run.
    #[must_use]
    pub fn reads_kept(&self, rep: Representation) -> bool {
        let tier = (self.tier, self.build_raw);
        reads_kept(self.graph.kept, tier, self.supplies, rep)
    }

    /// Whether the run serves the result the file keeps instead of computing it.
    #[must_use]
    pub fn kept(&self) -> bool {
        self.graph.kept
    }

    /// The plan with `run`, the facts of the run that made the result it serves
    /// (`run::kept`): its document and `explain` then say what that run measured
    /// (`docs/ux-contract.md` P-20).
    #[must_use]
    pub fn with_measured(self, run: Option<RunFacts>) -> Self {
        Self {
            measured: run,
            ..self
        }
    }

    /// How the edge-map framework cuts and reads.
    #[must_use]
    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// The read window of each reader in the streamed regime, in bytes; 0 in the
    /// others.
    #[must_use]
    pub fn window(&self) -> usize {
        self.window
    }

    /// How the run reads the edges: [`ReadMode::Mapped`] unless it streams a graph file.
    #[must_use]
    pub fn read_mode(&self) -> ReadMode {
        self.read_mode
    }

    /// The phases in order.
    #[must_use]
    pub fn phases(&self) -> &[Phase] {
        &self.phases
    }

    /// The bytes the plan counts for its largest stage ([`Stage::bytes`]): the smallest
    /// budget it runs in whatever its run counts, with its elastic holders at their
    /// least. When the plan is [`bounded`](Self::bounded), the run reserves no more,
    /// beside what its elastic holders take when the budget has room.
    #[must_use]
    pub fn peak_bytes(&self) -> u64 {
        self.stages.iter().map(|s| s.bytes).max().unwrap_or(0)
    }

    /// The bytes the plan counts for the run's own budget at the most: its largest stage
    /// from the first phase to the end of the run, in the ledger, without what the ledger
    /// held before the run for the open graph and for the representations its session
    /// keeps. It is what the peak of the run's budget measures (`Grant::budget`), so it is
    /// the estimate of the run's record (`docs/ux-contract.md` P-9): the
    /// [peak](Self::peak_bytes) also counts those, the opening of the file, what the
    /// caller takes after the run and the memory outside the ledger, which no ledger
    /// measures.
    #[must_use]
    pub fn run_bytes(&self) -> u64 {
        self.run
    }

    /// The bytes the run holds until its checkpoint, where its kernel has counted what
    /// its holders will hold: its largest stage by [`Stage::counting`]. The smallest
    /// budget at which it is admitted, and no more than the peak of the plan of what
    /// the run counts ([`Plan::counted`]). The [peak](Self::peak_bytes), for a run
    /// without a checkpoint ahead.
    #[must_use]
    pub fn counting_bytes(&self) -> u64 {
        self.stages.iter().map(|s| s.counting).max().unwrap_or(0)
    }

    /// The bytes the run needs at the least: its largest stage by [`Stage::least`].
    #[must_use]
    pub fn least_bytes(&self) -> u64 {
        self.stages.iter().map(Stage::least).max().unwrap_or(0)
    }

    /// The bytes the run can reach: its largest stage by [`Stage::most`]; `None` when
    /// it is not [`bounded`](Self::bounded).
    #[must_use]
    pub fn high_bytes(&self) -> Option<u64> {
        self.stages
            .iter()
            .map(Stage::most)
            .try_fold(0, |high, most| Some(high.max(most?)))
    }

    /// The stages of the run in order, each with its holders.
    #[must_use]
    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }

    /// Whether the run has a bound: not for a call whose entry has a holder of no
    /// bound, which grows with the graph's structure.
    #[must_use]
    pub fn bounded(&self) -> bool {
        self.high_bytes().is_some()
    }

    /// The holder without a bound, when the plan is not [`bounded`](Self::bounded): its
    /// name and the purposes its reservations are made under, none when its state is not
    /// counted yet.
    #[must_use]
    pub fn unbounded(&self) -> Option<(&'static str, &'static [&'static str])> {
        self.cost.unknown.filter(|_| !self.bounded())
    }

    /// The most the run writes to scratch: what its elastic holders do not keep in
    /// memory.
    #[must_use]
    pub fn scratch_bytes(&self) -> u64 {
        self.cost.scratch
    }

    /// Whether the run reads a directed graph's in-lists, or the projection made with
    /// them.
    fn reads_in(&self) -> bool {
        self.supplies.projection.is_some() || (self.supplies.inn.is_some() && self.needs.reads_in())
    }

    /// Whether the run reads the out-lists alone, which a stream can.
    fn streams(&self) -> bool {
        self.supplies.inn.is_none() && self.supplies.projection.is_none()
    }
}
