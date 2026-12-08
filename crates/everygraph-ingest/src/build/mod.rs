// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The graph build (issue #35): a text edge list to the sections of a `.eg` graph, in a
//! memory budget, with the same bytes at any thread count and any budget.
//!
//! # Passes
//!
//! 1. **Keys.** The identifier dictionary reads every block ([`crate::ids`]); invalid
//!    rows are counted and refused here.
//! 2. **Items.** Each row becomes its items: one per loop row kept, one per other row
//!    on a directed graph, one in each direction on an undirected one
//!    (`docs/spec/graph-semantics.md` § 2.3). This pass counts the items of each node.
//! 3. **Buckets.** Buckets are ranges of at most 2^16 source nodes, cut at exact
//!    boundaries from those counts (module `layout`). The longest prefix of buckets that
//!    fits the budget is filled in memory by `par::scatter`; the items of the other
//!    buckets go to spill files as 6-byte records (module `fill`). The rows are parsed again
//!    for this pass, twice when something is in memory (the scatter counts first).
//! 4. **Lists.** Bucket after bucket, in node order, each node's items are sorted; equal
//!    targets are one pair, with their number of items as its events; the list is
//!    encoded (module `finish`). Records go straight to the data section; the statistics
//!    (`docs/spec/eg-adjacency.md` § 3.3), the index and the `.events` section (ADR 0028)
//!    are written at the end, the statistics counted on the way.
//!
//! When everything fits, nothing is written but the output: no spill.
//!
//! A weight or a time column is carried by every item through these passes and stored
//! beside the lists, per event or per pair (module `columns`, `docs/spec/eg-columns.md`
//! § 6); the in-adjacency's items carry the out-adjacency's stored values.
//!
//! # Determinism
//!
//! Every boundary that depends on the budget (buckets, rounds, what spills) or on the
//! schedule (the order of spill chunks) is followed by a sort of each list, whose key is
//! total (an item with columns carries its input position); the scatter is stable; the dictionary's form depends on its keys alone. So
//! the sections are a function of the input and the options: a budget gives these
//! bytes or a refusal, never other bytes (DESIGN D14).
//!
//! # The input
//!
//! Each block's identifiers are digested the first time it is read, by the
//! dictionary, and compared every later time: an input that changes or is cut short
//! between passes is refused ([`BuildError::InputChanged`]), never built from two
//! files.

mod columns;
mod fill;
mod finish;
mod layout;
mod lists;
mod needs;
mod rows;
pub(crate) mod transpose;
pub(crate) mod tuning;

use std::alloc::Allocator;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io;
use std::num::NonZeroUsize;

use everygraph_core::{
    ByteSink, ByteSource, InsufficientBudget, Memory, MemoryError, MemoryKind, Reservation, widen,
};
use everygraph_format::adjacency::{AdjacencyEvents, AdjacencyIndex, EncodeError, FormatError};
use everygraph_format::columns::ColumnError;
use everygraph_format::container::{
    Container, ContainerError, Entry, HASH_CHUNK, Kind, Provenance, Writer,
};
use everygraph_format::identity::{self, DigestError};

use crate::ids::{
    self, Buf, Dictionary, DictionaryError, IdOrder, InvalidKeys, KeyKind, Scratch,
    build_dictionary,
};
use crate::text::{IdType, Layout as TextLayout, OnInvalid, TextError, TextReader};

use columns::{FromRow, Out, Tagged};
use lists::{BeforeCut, Context, Names, Written, fill_lists, write_lists};
pub use needs::{
    BuildNeed, BuildNeeds, BuildStage, Cut, ITEMS, Identifiers, MappedRows, Sample, SampleError,
    needs, resident_bytes,
};
use rows::{InFlight, Rows, TextKeys};
pub use transpose::{Transposition, add_in_adjacency};
pub(crate) use tuning::{TUNING, Tuning};

pub(crate) const ONE: NonZeroUsize = NonZeroUsize::MIN;

/// The out-adjacency's sections.
pub const OUT_DATA: &str = "adjacency.out.data";
/// The index of the out-adjacency.
pub const OUT_INDEX: &str = "adjacency.out.index";
/// The `.events` section of the out-adjacency, when some pair has more than one event.
pub const OUT_EVENTS: &str = "adjacency.out.events";
/// The statistics of the out-adjacency (`docs/spec/eg-adjacency.md` § 3.3).
pub const OUT_STATS: &str = "adjacency.out.stats";
/// The data of the in-adjacency of a directed graph: the transpose of the out-adjacency
/// (DESIGN D6), derived from it.
pub const IN_DATA: &str = "adjacency.in.data";
/// The index of the in-adjacency.
pub const IN_INDEX: &str = "adjacency.in.index";
/// The `.events` section of the in-adjacency: present exactly when the out-adjacency
/// has one.
pub const IN_EVENTS: &str = "adjacency.in.events";
/// The statistics of the in-adjacency.
pub const IN_STATS: &str = "adjacency.in.stats";
/// The provenance record of the build.
pub const PROVENANCE: &str = "provenance/ingest";

const OUT: Names = Names {
    adjacency: "adjacency.out",
    data: OUT_DATA,
    index: OUT_INDEX,
    events: OUT_EVENTS,
    stats: OUT_STATS,
};

/// What happens to a row from a node to itself (`docs/spec/graph-semantics.md` § 2.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelfLoops {
    /// Dropped and counted (the default, A3).
    #[default]
    Drop,
    /// Kept: a pair of the node with itself.
    Keep,
}

/// What happens to a row whose pair was seen before (`graph-semantics.md` § 2.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Duplicates {
    /// Each row is an event of its pair (the default, A1).
    #[default]
    Events,
    /// The pair keeps its first row; the others are dropped and counted.
    Collapse,
    /// The rows are merged into the pair's one edge.
    Sum,
}

/// The options that are part of the graph's identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphOptions {
    /// Directed, or undirected (each row is the unordered pair of its ends).
    pub directed: bool,
    /// Loop rows.
    pub self_loops: SelfLoops,
    /// Repeated rows.
    pub duplicates: Duplicates,
}

/// Where the direction of a graph came from (`docs/spec/graph-semantics.md` § 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectedFrom {
    /// The caller said.
    Caller,
    /// The source and target columns are named `from`/`to` or `source`/`target`.
    ColumnNames,
    /// Nothing said: undirected.
    Default,
}

/// The direction of a graph read with `layout`: what the caller asked, else directed
/// exactly when the source and target columns are named like a direction (`from`/`to`,
/// `source`/`target`, in any case).
#[must_use]
pub fn infer_direction(layout: &TextLayout, asked: Option<bool>) -> (bool, DirectedFrom) {
    if let Some(directed) = asked {
        return (directed, DirectedFrom::Caller);
    }
    let name = |i| {
        layout
            .header
            .as_ref()
            .and_then(|h| h.get(i))
            .map(|n: &String| n.to_ascii_lowercase())
    };
    match (
        name(layout.source).as_deref(),
        name(layout.target).as_deref(),
    ) {
        (Some("from"), Some("to")) | (Some("source"), Some("target")) => {
            (true, DirectedFrom::ColumnNames)
        }
        _ => (false, DirectedFrom::Default),
    }
}

/// Options of [`build`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct BuildOptions {
    /// The graph's options.
    pub graph: GraphOptions,
    /// How the identifier dictionary is built.
    pub ids: ids::BuildOptions,
    /// The most blocks the parallel facade runs at once: the size of the thread pool.
    /// Text blocks are read at most this many at once, in buffers reserved before the
    /// reads begin; the other buffers held per thread are reserved for this many, and
    /// a larger pool than this makes the process hold more than the budget says.
    pub threads: NonZeroUsize,
    /// On a directed graph, write the in-adjacency too (the default).
    pub in_adjacency: bool,
}

impl BuildOptions {
    /// These graph options, the default dictionary, and `threads`.
    #[must_use]
    pub fn new(graph: GraphOptions, threads: NonZeroUsize) -> Self {
        Self {
            graph,
            ids: ids::BuildOptions::default(),
            threads,
            in_adjacency: true,
        }
    }
}

/// The phases of a build (`docs/ux-contract.md` § 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuildPhase {
    /// The input read once, for the identifier dictionary. Counts blocks.
    Reading,
    /// The dictionary built. No count.
    Identifiers,
    /// The items, the buckets and the lists. Counts rounds.
    Building,
    /// The written file read back and checked ([`check`]). Counts sections.
    Checking,
}

impl BuildPhase {
    /// The name printed in progress lines.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Reading => "reading",
            Self::Identifiers => "identifiers",
            Self::Building => "building",
            Self::Checking => "checking",
        }
    }
}

/// Where a build says how far it is. Called from any thread.
pub trait Progress: Sync {
    /// `phase` starts; `total` is its count when known.
    fn begin(&self, phase: BuildPhase, total: Option<u64>) {
        let _ = (phase, total);
    }

    /// `done` more of `phase`'s count are done.
    fn advance(&self, phase: BuildPhase, done: u64) {
        let _ = (phase, done);
    }

    /// `phase` ended, having made `made`: rows read, identifiers, buckets, sections
    /// checked.
    fn end(&self, phase: BuildPhase, made: u64) {
        let _ = (phase, made);
    }

    /// Whether the caller asked the build to stop. Asked once per block of input and
    /// once per round of lists; the build then ends with [`BuildError::Stopped`].
    fn stopped(&self) -> bool {
        false
    }

    /// Returns once the caller has taken every event sent before, so that a stop it
    /// asks for in answer to one of them is seen by the next [`Progress::stopped`].
    /// Asked before a phase ends, since what follows keeps the phase's result. A caller
    /// that takes each event as it is sent has nothing to do.
    fn settle(&self) {}

    /// The build starts a part: it has reserved nothing for it and read nothing of its
    /// input. Called before [`keys`] reads the input, and again before [`lists`] does,
    /// whose keys may come from another run.
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the build's plan does not fit its budget: the build
    /// ends with [`BuildError::Budget`] before any work.
    fn admit(&self) -> Result<(), InsufficientBudget> {
        Ok(())
    }

    /// The build has read its input and collected its distinct identifiers, its first
    /// checkpoint (`docs/ux-contract.md` P-22): it has found what `read` gives, and holds
    /// nothing yet that depends on them beyond what it held to collect them. Called once,
    /// during [`BuildPhase::Identifiers`], before the dictionary is built; and once more, with
    /// figures that hold whatever the identifiers, when the dictionary then fails on its
    /// budget after `read` gave figures that rest on the identifiers' hashes
    /// ([`crate::ids::Collected::likely`]): its refusal then ends the build in place of
    /// that failure. A budget that did not hold the bitmap of integer identifiers beside
    /// the blocks read comes here too, the identifiers counted without it: `read` then
    /// gives what the build takes in a budget that holds the bitmap, which this one does
    /// not.
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the build does not reach its cut in its budget with
    /// what it found: it ends with [`BuildError::Budget`], having reserved nothing more.
    fn identifiers(&self, read: &Identifiers) -> Result<(), InsufficientBudget> {
        let _ = read;
        Ok(())
    }

    /// The build is at its cut, its checkpoint (`docs/ux-contract.md` P-22): it has
    /// counted what `cut` gives, and holds nothing yet that depends on its budget beyond
    /// what it held to count. Called once, during [`BuildPhase::Building`]. The answer says
    /// what the build does with the rows its counting pass kept mapped.
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the build does not fit its budget with what it
    /// counted: it ends with [`BuildError::Budget`], having reserved nothing more.
    fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
        let _ = cut;
        Ok(MappedRows::Keep)
    }

    /// The transposition that writes the in-adjacency of a directed graph is at its cut,
    /// the build's second checkpoint: it has read the out-adjacency and counted what
    /// `cut` gives, and holds nothing yet that depends on its budget beyond what it held
    /// to count. Called once, during [`BuildPhase::Building`], after
    /// [`checkpoint`](Self::checkpoint).
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the transposition does not fit the budget with what it
    /// counted: the build ends with [`BuildError::Budget`], having reserved nothing more.
    fn transposition(&self, cut: &Transposition<'_>) -> Result<(), InsufficientBudget> {
        let _ = cut;
        Ok(())
    }
}

/// A [`Progress`] that ignores everything.
#[derive(Clone, Copy, Debug, Default)]
pub struct Silent;

impl Progress for Silent {}

/// How a build ran (`docs/ux-contract.md` § 3.2, `regime.name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// Every item was held in memory: nothing was written but the output.
    InMemory,
    /// The items of some buckets went to spill files.
    OnDisk,
}

/// What a build read and wrote: the ingest report of `docs/spec/graph-semantics.md`
/// § 2.8, and how the build ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Report {
    /// Rows read.
    pub rows: u64,
    /// Rows that could not be read, or whose identifier does not fit the column's kind.
    pub rejected: u64,
    /// Loop rows dropped.
    pub dropped_self_loops: u64,
    /// Repeated rows dropped (`duplicates="collapse"`).
    pub dropped_duplicates: u64,
    /// Repeated rows merged into their pair (`duplicates="sum"`).
    pub merged: u64,
    /// Events stored.
    pub edges: u64,
    /// Loop rows stored.
    pub self_loops: u64,
    /// Rows stored as events that repeat a pair (`duplicates="events"`).
    pub repeated: u64,
    /// Pairs, kept loops included.
    pub pairs: u64,
    /// Nodes.
    pub nodes: u64,
    /// Nodes with no stored edge.
    pub isolates: u64,
    /// Entries of the out-adjacency.
    pub entries: u64,
    /// Stored events of the out-adjacency (its `.events` section's count).
    pub events: u64,
    /// Bytes of the `.events` section; 0 when there is none.
    pub events_bytes: u64,
    /// The largest multiplicity of a pair (`docs/spec/graph-semantics.md` § 2.7); 0
    /// without a pair.
    pub multiplicity_max: u64,
    /// Whether the in-adjacency was written.
    pub in_adjacency: bool,
    /// In memory, or with spills.
    pub regime: Regime,
    /// Buckets the items were cut into.
    pub buckets: usize,
    /// Bytes written to spill files.
    pub spilled_bytes: u64,
}

impl Report {
    /// The counts under the keys of `docs/spec/graph-semantics.md` § 2.8, as stored in
    /// the provenance.
    #[must_use]
    pub fn counts(&self) -> [(&'static str, u64); 11] {
        [
            ("counts.rows", self.rows),
            ("dropped.rejected", self.rejected),
            ("dropped.self_loops", self.dropped_self_loops),
            ("dropped.duplicates", self.dropped_duplicates),
            ("counts.merged", self.merged),
            ("counts.edges", self.edges),
            ("counts.self_loops", self.self_loops),
            ("counts.repeated", self.repeated),
            ("counts.pairs", self.pairs),
            ("counts.nodes", self.nodes),
            ("counts.isolates", self.isolates),
        ]
    }
}

/// Why a build failed. Nothing it wrote is a graph: the sink holds no commit.
#[derive(Debug)]
#[non_exhaustive]
pub enum BuildError {
    /// The input could not be read, or has invalid rows.
    Text(TextError),
    /// Identifiers that do not fit the kind of their column, which makes their rows
    /// invalid (`design/DECISIONS.md`, "Identifier columns").
    InvalidKeys(InvalidKeys),
    /// The identifier dictionary failed.
    Dictionary(DictionaryError),
    /// The budget cannot hold a step: refused before it allocates.
    Budget(InsufficientBudget),
    /// Memory that fits the budget could not be allocated, or cannot be addressed.
    Memory(MemoryError),
    /// A compressed input: read it through [`TextReader::decompress_into`] first.
    Compressed,
    /// The input changed while it was read.
    InputChanged,
    /// The graph exceeds a limit of the format.
    TooLarge(&'static str),
    /// The scratch storage could not be made or written.
    Scratch(io::Error),
    /// The scratch storage could not be read back, or does not hold what was written.
    ScratchRead(io::Error),
    /// The output container failed.
    Container(ContainerError),
    /// The encoder refused its input (an internal error).
    Encode(EncodeError),
    /// A section read back is not valid ([`check`]).
    Format(FormatError),
    /// The graph is undirected: it has no in-adjacency.
    Undirected,
    /// A property column could not be written.
    Column(ColumnError),
    /// The graph identity or a column digest could not be computed from the sections
    /// written (`docs/spec/eg-container.md` § 6).
    Digest(DigestError),
    /// Two stored columns would have this name: a weight column named `edges`, `first`
    /// or `last` under `duplicates="sum"`, or one column read as the weight and the time
    /// (`docs/spec/eg-columns.md` § 6). Refused before any work.
    ColumnClash(String),
    /// The caller asked to stop ([`Progress::stopped`]).
    Stopped,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(e) => e.fmt(f),
            Self::InvalidKeys(keys) => write!(
                f,
                "{} identifiers do not fit the kind of their column",
                keys.count
            ),
            Self::Dictionary(e) => e.fmt(f),
            Self::Budget(e) => e.fmt(f),
            Self::Memory(e) => e.fmt(f),
            Self::Compressed => f.write_str("a compressed input must be decompressed first"),
            Self::InputChanged => f.write_str("the input changed while it was read"),
            Self::TooLarge(what) => write!(f, "the graph is too large: {what}"),
            Self::Scratch(e) => write!(f, "temporary storage failed: {e}"),
            Self::ScratchRead(e) => write!(f, "temporary storage could not be read: {e}"),
            Self::Container(e) => e.fmt(f),
            Self::Encode(e) => e.fmt(f),
            Self::Format(e) => e.fmt(f),
            Self::Undirected => f.write_str("an undirected graph has no in-adjacency"),
            Self::Column(e) => e.fmt(f),
            Self::ColumnClash(name) => write!(f, "two stored columns would be named {name}"),
            Self::Stopped => f.write_str("stopped at the caller's request"),
            Self::Digest(e) => write!(f, "the graph identity cannot be computed: {e}"),
        }
    }
}

impl Error for BuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Text(e) => Some(e),
            Self::Dictionary(e) => Some(e),
            Self::Budget(e) => Some(e),
            Self::Memory(e) => Some(e),
            Self::Scratch(e) | Self::ScratchRead(e) => Some(e),
            Self::Container(e) => Some(e),
            Self::Encode(e) => Some(e),
            Self::Format(e) => Some(e),
            Self::Column(e) => Some(e),
            Self::Digest(e) => Some(e),
            _ => None,
        }
    }
}

impl From<TextError> for BuildError {
    fn from(e: TextError) -> Self {
        Self::Text(e)
    }
}

impl From<DictionaryError> for BuildError {
    fn from(e: DictionaryError) -> Self {
        match e {
            DictionaryError::Budget(b) => Self::Budget(b),
            DictionaryError::Input(inner) if inner.is::<rows::Changed>() => Self::InputChanged,
            DictionaryError::Input(inner) if inner.is::<rows::Stop>() => Self::Stopped,
            DictionaryError::Input(inner) => match inner.downcast::<TextError>() {
                Ok(text) => Self::Text(*text),
                Err(other) => Self::Dictionary(DictionaryError::Input(other)),
            },
            other => Self::Dictionary(other),
        }
    }
}

impl From<MemoryError> for BuildError {
    fn from(e: MemoryError) -> Self {
        match e {
            MemoryError::Budget(b) => Self::Budget(b),
            other => Self::Memory(other),
        }
    }
}

impl From<InsufficientBudget> for BuildError {
    fn from(e: InsufficientBudget) -> Self {
        Self::Budget(e)
    }
}

impl From<io::Error> for BuildError {
    fn from(e: io::Error) -> Self {
        Self::Scratch(e)
    }
}

impl From<ContainerError> for BuildError {
    fn from(e: ContainerError) -> Self {
        Self::Container(e)
    }
}

impl From<EncodeError> for BuildError {
    fn from(e: EncodeError) -> Self {
        match e {
            EncodeError::OutOfMemory { bytes } => Self::Memory(MemoryError::AllocationFailed {
                purpose: "adjacency encoder",
                bytes,
            }),
            EncodeError::Budget(refused) => Self::Budget(refused),
            other => Self::Encode(other),
        }
    }
}

impl From<FormatError> for BuildError {
    fn from(e: FormatError) -> Self {
        Self::Format(e)
    }
}

impl From<ColumnError> for BuildError {
    fn from(e: ColumnError) -> Self {
        match e {
            ColumnError::Container(e) => Self::Container(e),
            other => Self::Column(other),
        }
    }
}

impl BuildError {
    /// A read of the scratch that failed: spill files and the dictionary's sections. The
    /// kind of a system error is kept, so that callers can tell, say, a missing file.
    pub(crate) fn scratch_read(e: everygraph_core::ReadError) -> Self {
        let kind = match &e {
            everygraph_core::ReadError::Backend(cause) => cause
                .downcast_ref::<io::Error>()
                .map_or(io::ErrorKind::Other, io::Error::kind),
            everygraph_core::ReadError::OutOfBounds { .. } => io::ErrorKind::UnexpectedEof,
            _ => io::ErrorKind::Other,
        };
        Self::ScratchRead(io::Error::new(kind, e))
    }

    /// Scratch bytes read back that are not what was written.
    pub(crate) fn scratch_damaged(what: &'static str) -> Self {
        Self::ScratchRead(io::Error::new(io::ErrorKind::InvalidData, what))
    }
}

impl From<DigestError> for BuildError {
    fn from(e: DigestError) -> Self {
        match e {
            DigestError::Container(e) => Self::Container(e),
            DigestError::Budget(refused) => Self::Budget(refused),
            DigestError::TooLarge(bytes) => Self::Memory(MemoryError::AllocationFailed {
                purpose: "graph digest",
                bytes,
            }),
            other => Self::Digest(other),
        }
    }
}

/// A build whose sections are written but not committed: the provenance record, which
/// holds the report, comes last ([`commit`](Self::commit)).
#[derive(Debug)]
pub struct Unfinished<K: ByteSink> {
    writer: Writer<K>,
    report: Report,
    parameters: BTreeMap<String, String>,
    directed: bool,
    /// The budget of the build, for the pass that computes the graph identity.
    memory: Memory,
}

impl<K: ByteSink> Unfinished<K> {
    /// What the build read and wrote.
    #[must_use]
    pub fn report(&self) -> &Report {
        &self.report
    }

    /// Adds `provenance` with the build's parameters and report (its `operation` is
    /// set to `ingest`) and the graph identity and column digests
    /// (`docs/spec/eg-container.md` § 6), which it computes from the sections written,
    /// points every section at it, and commits. Returns the sink, which then holds a
    /// graph.
    ///
    /// # Errors
    ///
    /// The container failed, or the digests could not be computed; the sink then holds
    /// no commit.
    pub fn commit(self, mut provenance: Provenance) -> Result<(K, Report), BuildError>
    where
        K: Sync,
    {
        let Self {
            mut writer,
            report,
            parameters,
            directed,
            memory,
        } = self;
        provenance.operation = "ingest".into();
        provenance.parameters.extend(parameters);
        for (key, value) in report.counts() {
            provenance.parameters.insert(key.into(), value.to_string());
        }
        identity::seal(&mut writer, PROVENANCE, provenance, directed, &memory)?;
        writer.commit()?;
        Ok((writer.into_sink(), report))
    }
}

/// Builds the graph of the plain-text edge list `reader` into the container `out`,
/// within the budget of `memory`, with `scratch` for what does not fit: [`keys`], then
/// [`lists`]. The sections are written; [`Unfinished::commit`] adds the provenance and
/// commits.
///
/// # Errors
///
/// Those of [`keys`] and [`lists`].
pub fn build<S, Sc, K>(
    reader: &TextReader<S>,
    options: &BuildOptions,
    memory: &Memory,
    scratch: &Sc,
    out: K,
    progress: &dyn Progress,
) -> Result<Unfinished<K>, BuildError>
where
    S: ByteSource + Sync,
    Sc: Scratch,
    K: ByteSink + Sync,
{
    build_tuned(reader, options, memory, scratch, out, progress, &TUNING)
}

/// Memory kept free of every plan, for what no reservation holds (the allocator's own
/// rounding, thread stacks): a sixteenth of what is available.
const SLACK_SHIFT: u32 = 4;

pub(crate) fn build_tuned<S, Sc, K>(
    reader: &TextReader<S>,
    options: &BuildOptions,
    memory: &Memory,
    scratch: &Sc,
    sink: K,
    progress: &dyn Progress,
    tuning: &Tuning,
) -> Result<Unfinished<K>, BuildError>
where
    S: ByteSource + Sync,
    Sc: Scratch,
    K: ByteSink + Sync,
{
    let keys = keys(reader, options, memory, scratch, progress)?;
    lists_tuned(
        reader, &keys, options, memory, scratch, sink, progress, tuning,
    )
}

/// What the phases `reading` and `identifiers` make, and all the later phases need of
/// them: the identifier dictionary, a digest of each block's identifiers, and the counts
/// of the first read. A job keeps it between runs (`crate::native::Job`).
pub struct Keys<'a, D> {
    dictionary: Dictionary<'a, D>,
    fingerprints: rows::Fingerprints,
    counts: KeyCounts,
}

impl<D> fmt::Debug for Keys<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Keys")
            .field("dictionary", &self.dictionary)
            .field("blocks", &self.fingerprints.blocks())
            .field("counts", &self.counts)
            .finish()
    }
}

/// What the first read of the input counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyCounts {
    /// Valid rows.
    pub rows: u64,
    /// Invalid rows (left out under [`OnInvalid::Skip`]).
    pub invalid_rows: u64,
}

impl<'a, D: ByteSource> Keys<'a, D> {
    /// The keys of another run: its dictionary, its digests as [`blocks`](Self::blocks)
    /// wrote them, held in `memory`, and its counts.
    ///
    /// # Errors
    ///
    /// [`BuildError::InputChanged`] when `blocks` is not a whole number of digests;
    /// [`BuildError::Budget`] when the digests do not fit.
    pub fn from_parts(
        dictionary: Dictionary<'a, D>,
        blocks: &[u8],
        counts: KeyCounts,
        memory: &Memory,
    ) -> Result<Self, BuildError> {
        let fingerprints = rows::Fingerprints::from_le_bytes(memory, blocks)?;
        Ok(Self {
            dictionary,
            fingerprints,
            counts,
        })
    }

    /// The identifier dictionary.
    #[must_use]
    pub fn dictionary(&self) -> &Dictionary<'a, D> {
        &self.dictionary
    }

    /// The digest of each block, 8 bytes each, little-endian.
    #[must_use]
    pub fn blocks(&self) -> Vec<u8> {
        self.fingerprints.to_le_bytes()
    }

    /// What the first read counted.
    #[must_use]
    pub fn counts(&self) -> KeyCounts {
        self.counts
    }
}

/// The phases `reading` and `identifiers` of a build: reads every block of `reader` and
/// builds its identifier dictionary in `scratch`, within the budget of `memory`.
///
/// # Errors
///
/// [`BuildError::Compressed`] for a compressed input; [`BuildError::ColumnClash`] before
/// any work; [`BuildError::Text`] when the input cannot be read or has invalid rows under
/// [`OnInvalid::Refuse`]; [`BuildError::InvalidKeys`] likewise for identifiers;
/// [`BuildError::Budget`] when the dictionary cannot fit the budget, before it allocates;
/// [`BuildError::Stopped`] when `progress` asked to stop; the other variants for
/// failures of the scratch or the input.
pub fn keys<'a, S, Sc>(
    reader: &TextReader<S>,
    options: &BuildOptions,
    memory: &'a Memory,
    scratch: &'a Sc,
    progress: &dyn Progress,
) -> Result<Keys<'a, Sc::Source>, BuildError>
where
    S: ByteSource + Sync,
    Sc: Scratch,
{
    let blocks = reader.blocks()?.ok_or(BuildError::Compressed)?;
    let columns = columns::outputs(reader.layout(), options.graph.duplicates);
    if let Some(name) = columns::clash(&columns) {
        return Err(BuildError::ColumnClash(name.to_owned()));
    }
    progress.admit()?;
    progress.begin(BuildPhase::Reading, Some(widen(blocks)));
    let fingerprints = rows::Fingerprints::new(memory, blocks)?;
    // Made at the start of each read of the dictionary, which takes what the budget
    // has left, and given back at its end.
    let in_flight = InFlight::new(reader, memory, options.threads.get(), blocks, 0);
    let keys = TextKeys::new(&in_flight, &fingerprints, progress)?;
    // Integer keys far above the keys the text can hold can only take the hashed form,
    // at any budget; the plan's sample counts the bitmap up to there.
    let mut ids_options = options.ids;
    if reader.layout().ids_mixed_sign {
        ids_options.kind = ids_options.kind.or(Some(KeyKind::Bytes));
    }
    let most = keys_at_most(reader.source().len());
    ids_options.max_keys = Some(ids_options.max_keys.map_or(most, |keys| keys.min(most)));
    let built = build_dictionary(&keys, &ids_options, memory.accountant(), scratch)?;
    if blocks == 0 {
        progress.end(BuildPhase::Reading, 0);
        progress.begin(BuildPhase::Identifiers, None);
    }
    let summary = keys.summarize()?;
    if built.invalid.count > 0 && reader.on_invalid() == OnInvalid::Refuse {
        return Err(BuildError::InvalidKeys(built.invalid));
    }
    finish(
        progress,
        BuildPhase::Identifiers,
        u64::from(built.dictionary.len()),
    )?;
    Ok(Keys {
        dictionary: built.dictionary,
        fingerprints,
        counts: KeyCounts {
            rows: summary.rows,
            invalid_rows: summary.invalid_rows,
        },
    })
}

/// The most distinct keys a text of `bytes` bytes holds: a row is at least `0 0` and a
/// line end.
fn keys_at_most(bytes: u64) -> u64 {
    bytes / 2 + 1
}

/// The phase `building`: the lists of `reader`, whose identifiers are `keys`, written
/// into a new container in `out` with the dictionary, within the budget of `memory` and
/// with `scratch` for what does not fit. The sections are written;
/// [`Unfinished::commit`] adds the provenance and commits.
///
/// # Errors
///
/// [`BuildError::InputChanged`] when the input is not the one `keys` were made of;
/// [`BuildError::Budget`] when a step cannot fit the budget, before it allocates;
/// [`BuildError::Stopped`] when `progress` asked to stop; the other variants for
/// failures of the scratch, the output or the input.
pub fn lists<S, D, Sc, K>(
    reader: &TextReader<S>,
    keys: &Keys<'_, D>,
    options: &BuildOptions,
    memory: &Memory,
    scratch: &Sc,
    out: K,
    progress: &dyn Progress,
) -> Result<Unfinished<K>, BuildError>
where
    S: ByteSource + Sync,
    D: ByteSource + Sync,
    Sc: Scratch,
    K: ByteSink + Sync,
{
    progress.admit()?;
    lists_tuned(
        reader, keys, options, memory, scratch, out, progress, &TUNING,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of `lists` and the sizes tests shrink"
)]
fn lists_tuned<S, D, Sc, K>(
    reader: &TextReader<S>,
    keys: &Keys<'_, D>,
    options: &BuildOptions,
    memory: &Memory,
    scratch: &Sc,
    sink: K,
    progress: &dyn Progress,
    tuning: &Tuning,
) -> Result<Unfinished<K>, BuildError>
where
    S: ByteSource + Sync,
    D: ByteSource + Sync,
    Sc: Scratch,
    K: ByteSink + Sync,
{
    let blocks = reader.blocks()?.ok_or(BuildError::Compressed)?;
    if blocks != keys.fingerprints.blocks() {
        return Err(BuildError::InputChanged);
    }
    let graph = options.graph;
    let columns = columns::outputs(reader.layout(), graph.duplicates);
    let dictionary = &keys.dictionary;
    let nodes = dictionary.len();

    progress.begin(BuildPhase::Building, None);
    go_on(progress)?;
    let cx = Context {
        graph,
        memory,
        scratch,
        tuning,
        threads: options.threads.get(),
        progress,
    };
    let input = Input {
        reader,
        dictionary,
        fingerprints: &keys.fingerprints,
        rows: keys.counts.rows,
    };
    let layout = reader.layout();
    let in_adjacency = graph.directed && options.in_adjacency;
    let out = (&columns[..], in_adjacency);
    // The build's ledger in all: what is free, the digests and the dictionary's resident
    // part.
    let ledger =
        memory.available() + keys.fingerprints.reserved_bytes() + dictionary.reserved_bytes();
    let (mut writer, out) = if layout.weight.is_none() && layout.time.is_none() {
        out_lists::<u32, _, _, _, _>(&input, out, &cx, sink, ledger)?
    } else {
        out_lists::<Tagged, _, _, _, _>(&input, out, &cx, sink, ledger)?
    };
    let OutLists {
        pass,
        isolates,
        written: Written {
            pairs,
            events_bytes,
            stats,
        },
        mut regime,
        buckets,
        mut spilled_bytes,
    } = out;
    let mut made = buckets;
    let in_lists = if in_adjacency {
        let (transposed, in_lists) = transpose::transpose_into(&mut writer, &columns, &cx, ledger)?;
        spilled_bytes += transposed.spilled_bytes;
        made += transposed.buckets;
        if !transposed.in_memory {
            regime = Regime::OnDisk;
        }
        in_lists
    } else if graph.directed {
        transpose::count_in_lists(&writer, &cx)?
    } else {
        // The lists of an undirected graph are their own transpose.
        stats.size
    };
    stats.write(&mut writer, in_lists)?;
    copy_dictionary(dictionary, &mut writer, memory)?;
    finish(progress, BuildPhase::Building, widen(made))?;

    let events = graph.duplicates == Duplicates::Events;
    let invalid_rows = keys.counts.invalid_rows;
    let rejected = invalid_rows + pass.rejected;
    let (dropped_duplicates, merged, repeated) = match graph.duplicates {
        Duplicates::Events => (0, 0, pairs.repeats),
        Duplicates::Collapse => (pairs.repeats, 0, 0),
        Duplicates::Sum => (0, pairs.repeats, 0),
    };
    let report = Report {
        rows: pass.rows + invalid_rows,
        rejected,
        dropped_self_loops: pass.dropped_loops,
        dropped_duplicates,
        merged,
        edges: pairs.pairs + repeated,
        self_loops: if events {
            pairs.loop_rows
        } else {
            pairs.loop_pairs
        },
        repeated,
        pairs: pairs.pairs,
        nodes: u64::from(nodes),
        isolates,
        entries: pairs.entries,
        events: pairs.events,
        events_bytes,
        multiplicity_max: match graph.duplicates {
            Duplicates::Collapse => pairs.most.min(1),
            _ => pairs.most,
        },
        in_adjacency,
        regime,
        buckets,
        spilled_bytes,
    };
    let mut parameters = parameters(&graph, reader.layout());
    let mut put = |key: &str, value: String| parameters.insert(key.to_owned(), value);
    put(
        "order",
        match dictionary.order() {
            IdOrder::SortedKey => "sorted-key",
            _ => "first-appearance",
        }
        .into(),
    );
    put("isolated_kept", report.isolates.to_string());
    put("multiplicity.max", report.multiplicity_max.to_string());
    put("isolated_dropped", "0".into());
    Ok(Unfinished {
        writer,
        report,
        parameters,
        directed: graph.directed,
        memory: memory.clone(),
    })
}

/// `source`, whose reads fail once `progress` asks to stop: what reads a whole file (a
/// check, a hash) stops within one read (`docs/ux-contract.md` C-4).
pub(crate) struct Stoppable<'a, S> {
    pub(crate) source: S,
    pub(crate) progress: &'a dyn Progress,
}

impl<S: ByteSource> ByteSource for Stoppable<'_, S> {
    fn len(&self) -> u64 {
        self.source.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), everygraph_core::ReadError> {
        if self.progress.stopped() {
            return Err(everygraph_core::ReadError::Backend(Box::new(rows::Stop)));
        }
        self.source.read_at(offset, buf)
    }
}

/// An empty buffer with room for `len` elements, from the pages of `memory`: a large one
/// goes back to the system when it is dropped, so that no thread's heap keeps it
/// (`design/DECISIONS.md`, "Large buffers get pages of their own"). The caller has
/// reserved it as `purpose`.
pub(crate) fn buffer<T>(
    memory: &Memory,
    len: usize,
    purpose: &'static str,
) -> Result<Buf<T>, BuildError> {
    ids::buf(memory.pages(), len).map_err(|e| {
        MemoryError::AllocationFailed {
            purpose,
            bytes: e.bytes,
        }
        .into()
    })
}

/// [`BuildError::Stopped`] if `progress` asked to stop: checked at the start of each
/// phase, once per block of input and once per round of lists (`docs/ux-contract.md`
/// C-4).
pub(crate) fn go_on(progress: &dyn Progress) -> Result<(), BuildError> {
    if progress.stopped() {
        Err(BuildError::Stopped)
    } else {
        Ok(())
    }
}

/// Ends `phase`, which made `made`, unless `progress` asked to stop at one of the events
/// before ([`Progress::settle`]): a phase whose end was sent is kept, a phase stopped
/// before its end is not.
pub(crate) fn finish(
    progress: &dyn Progress,
    phase: BuildPhase,
    made: u64,
) -> Result<(), BuildError> {
    progress.settle();
    go_on(progress)?;
    progress.end(phase, made);
    Ok(())
}

/// The input of the passes, after the dictionary.
struct Input<'a, 'd, S, D> {
    reader: &'a TextReader<S>,
    dictionary: &'a Dictionary<'d, D>,
    fingerprints: &'a rows::Fingerprints,
    /// Rows of the input.
    rows: u64,
}

/// What [`out_lists`] found and wrote.
struct OutLists {
    pass: rows::BlockCounts,
    isolates: u64,
    written: Written,
    regime: Regime,
    buckets: usize,
    spilled_bytes: u64,
}

/// The out-adjacency of `input`, with items `T` and its `columns`, written into a new
/// container in `sink` by a build whose ledger is `ledger` bytes in all.
fn out_lists<T, S, D, Sc, K>(
    input: &Input<'_, '_, S, D>,
    (columns, in_adjacency): (&[Out], bool),
    cx: &Context<'_, Sc>,
    sink: K,
    ledger: u64,
) -> Result<(Writer<K>, OutLists), BuildError>
where
    T: FromRow,
    S: ByteSource + Sync,
    D: ByteSource + Sync,
    Sc: Scratch,
    K: ByteSink,
{
    let memory = cx.memory;
    let reader = input.reader;
    let row = rows::cache_bytes_per_row::<T>();
    let (digests, dictionary) = (
        input.fingerprints.reserved_bytes(),
        input.dictionary.reserved_bytes(),
    );
    let before = BeforeCut {
        shape: needs::Shape {
            blocks: widen(input.fingerprints.blocks()),
            block_memory: reader.block_memory(),
            piece_rows: widen(reader.piece_rows()),
            block_pieces: widen(reader.block_pieces()),
            tally: reader.tally_bytes(),
            problems: reader.problems_bytes(),
            rows: input.rows,
            rounding: memory.pages().rounding(),
            cache_rows: cx.tuning.cache_rows,
        },
        row,
        text_bytes: widen(reader.text_bytes()),
        digests,
        dictionary,
        tallies: needs::tallies_bytes(
            widen(input.fingerprints.blocks()),
            widen(cx.threads.min(input.fingerprints.blocks())),
            reader.tally_bytes(),
            reader.problems_bytes(),
        ),
        ledger,
        in_adjacency,
        working: input.dictionary.working()?,
    };
    let nodes = input.dictionary.len();
    let directed = cx.graph.directed;
    let events = cx.graph.duplicates == Duplicates::Events;
    let ends = rows::Ends::of(directed, in_adjacency, events);
    // The mapped rows are kept for the next passes when they take at most an eighth of
    // what is left: they are freed before the lists are finished, but the buckets
    // filled in memory live beside them.
    let cache = rows::Cache {
        rows: input.rows,
        counts: rows::ItemCounts::bytes_for(u64::from(nodes), ends),
    };
    let mut rows: Rows<'_, '_, S, D, T> = Rows::new(
        input,
        cx.graph,
        cx.progress,
        cx.threads,
        memory,
        cx.tuning.cache_rows.then_some(cache),
    )?;
    let transposition = (directed && in_adjacency).then_some(widen(columns.len()));
    // A column has a row for each item at most, and an item each end of a row at most.
    let digest = columns::digests_bytes(columns, input.rows.saturating_mul(2));
    let out = (columns.len(), transposition, digest);
    let filled = fill_lists(&mut rows, nodes, ends, out, &before, cx)?;
    drop(rows);
    let (pass, isolates, spilled_bytes) = (filled.pass, filled.isolates, filled.spilled_bytes);
    let (regime, buckets) = (filled.layout().regime(), filled.layout().buckets());
    let mut writer = Writer::create(sink)?;
    let written = write_lists(filled, &mut writer, OUT, columns, cx)?;
    Ok((
        writer,
        OutLists {
            pass,
            isolates,
            written,
            regime,
            buckets,
            spilled_bytes,
        },
    ))
}

/// The keys of [`parameters`]: those of every build, then the weight and time columns.
pub(crate) const PARAMETERS: [&str; 8] = [
    "directed",
    "self_loops",
    "duplicates",
    "ids",
    "source",
    "target",
    "weight",
    "time",
];

/// The parameters that a build of the text read as `layout` with `graph` records in its
/// provenance, before what the build itself finds (graph order, isolated nodes): the
/// direction, self-loops, duplicates, the identifier type, the source and target
/// columns, and the weight and time columns when there are. Two builds with the same
/// parameters from the same input make the same graph, so a file whose provenance holds
/// these is the cache of that build (`docs/api-sketch.md` § 2.7).
#[must_use]
pub fn parameters(graph: &GraphOptions, layout: &TextLayout) -> BTreeMap<String, String> {
    let self_loops = match graph.self_loops {
        SelfLoops::Drop => "drop",
        SelfLoops::Keep => "keep",
    };
    let duplicates = match graph.duplicates {
        Duplicates::Events => "events",
        Duplicates::Collapse => "collapse",
        Duplicates::Sum => "sum",
    };
    let ids = match layout.ids {
        IdType::String => "string",
        IdType::Hex => "hex",
        _ => "integer",
    };
    let name = |at: Option<usize>| at.map(|at| layout.column_name(at));
    let values = [
        Some(graph.directed.to_string()),
        Some(self_loops.into()),
        Some(duplicates.into()),
        Some(ids.into()),
        name(Some(layout.source)),
        name(Some(layout.target)),
        name(layout.weight),
        name(layout.time),
    ];
    PARAMETERS
        .into_iter()
        .zip(values)
        .filter_map(|(k, v)| Some((k.to_owned(), v?)))
        .collect()
}

/// What [`copy_dictionary`] reserves: a piece of a section.
const DICTIONARY_COPY: usize = 64 << 10;

/// Copies the sections of the dictionary into the container, a reserved piece at a time.
fn copy_dictionary<D: ByteSource, K: ByteSink>(
    dictionary: &Dictionary<'_, D>,
    writer: &mut Writer<K>,
    memory: &Memory,
) -> Result<(), BuildError> {
    const PIECE: usize = DICTIONARY_COPY;
    let _reservation = memory.reserve("dictionary copy", MemoryKind::Anonymous, widen(PIECE))?;
    let mut buf = vec![0_u8; PIECE];
    for (name, source) in dictionary.sections() {
        let mut section = writer.begin_section(name, Kind::ID_DICTIONARY, None)?;
        let mut at = 0;
        while at < source.len() {
            let n = usize::try_from((source.len() - at).min(widen(PIECE))).expect("below PIECE");
            source
                .read_at(at, &mut buf[..n])
                .map_err(BuildError::scratch_read)?;
            section.write(&buf[..n])?;
            at += widen(n);
        }
        section.finish()?;
    }
    Ok(())
}

/// What [`check`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Checked {
    /// Sections whose bytes match their hash: all of them.
    pub sections: usize,
    /// Nodes of the out-adjacency and of the dictionary.
    pub nodes: u32,
    /// Entries of the out-adjacency.
    pub entries: u64,
    /// Stored events, when the graph has a `.events` section.
    pub events: Option<u64>,
    /// Whether the file holds the in-adjacency.
    pub in_adjacency: bool,
}

/// Reads a graph file back and checks it: every section against its hash, the index of
/// the out-adjacency, its `.events` section whole when the index announces one (and
/// none otherwise, under any name of kind 5), and the dictionary's sections, which
/// must have as many keys as the adjacency has nodes. An in-adjacency is checked the
/// same way, and must have the nodes, the entries and the events of the out-adjacency
/// (`docs/spec/eg-adjacency.md` § 5); that it is the transpose is for
/// `everygraph_format::verify`.
///
/// # Errors
///
/// [`BuildError::Container`] when the file or a section is damaged,
/// [`BuildError::Format`] for an invalid adjacency, [`BuildError::Dictionary`] for an
/// invalid dictionary, [`BuildError::Budget`] when the index does not fit `memory`,
/// [`BuildError::Stopped`] when `progress` asked to stop (checked at every read).
pub fn check<S: ByteSource>(
    source: S,
    memory: &Memory,
    progress: &dyn Progress,
) -> Result<Checked, BuildError> {
    let source = Stoppable { source, progress };
    check_all(source, memory).map_err(|e| {
        if progress.stopped() {
            BuildError::Stopped
        } else {
            e
        }
    })
}

fn check_all<S: ByteSource>(source: S, memory: &Memory) -> Result<Checked, BuildError> {
    let file = Container::open(source)?;
    {
        let _buffer = memory.reserve("checking", MemoryKind::Anonymous, widen(HASH_CHUNK))?;
        file.verify_all()?;
    }
    let stray = file.entries().iter().any(|e| {
        (e.kind == Kind::ADJACENCY_EVENTS) != (&*e.name == OUT_EVENTS || &*e.name == IN_EVENTS)
    });
    if stray {
        return Err(FormatError::Invalid(
            "a section of kind 5 that is not adjacency.out.events or adjacency.in.events",
        )
        .into());
    }
    let (nodes, entries, events) = check_adjacency(&file, OUT, memory)?;
    let in_adjacency = file.get(IN_INDEX).is_some() || file.get(IN_DATA).is_some();
    if in_adjacency && check_adjacency(&file, transpose::IN, memory)? != (nodes, entries, events) {
        return Err(FormatError::Invalid(
            "the in-adjacency differs from the out-adjacency in nodes, entries or events",
        )
        .into());
    }
    let dictionary = Dictionary::open(memory.accountant(), |name| file.section(name).ok())?;
    if dictionary.len() != nodes {
        return Err(
            DictionaryError::Corrupt("the dictionary and the adjacency differ in nodes").into(),
        );
    }
    Ok(Checked {
        sections: file.entries().len(),
        nodes,
        entries,
        events,
        in_adjacency,
    })
}

/// The nodes, entries and stored events (with a `.events` section) of the adjacency
/// `names`, whose index and `.events` section are checked.
fn check_adjacency<S: ByteSource>(
    file: &Container<S>,
    names: Names,
    memory: &Memory,
) -> Result<(u32, u64, Option<u64>), BuildError> {
    let mut held = Reservation::empty(memory, "checking", MemoryKind::Anonymous);
    let read = |name: &str, held: &mut Reservation| {
        read_section(file.source(), file.get(name), name, held)
    };
    let index = AdjacencyIndex::parse(&read(names.index, &mut held)?)?;
    let data = file
        .get(names.data)
        .ok_or_else(|| ContainerError::NoSuchSection(names.data.into()))?;
    if data.len != index.data_bytes() {
        return Err(FormatError::Length {
            expected: index.data_bytes(),
            actual: data.len,
        }
        .into());
    }
    let events = match (index.has_events(), file.get(names.events)) {
        (true, Some(_)) => {
            let bytes = read(names.events, &mut held)?;
            let events = AdjacencyEvents::parse(&bytes, &index)?;
            events.check()?;
            Some(events.events())
        }
        (false, None) => None,
        _ => {
            return Err(
                FormatError::Invalid("index flag bit 1 and the .events section disagree").into(),
            );
        }
    };
    Ok((index.nodes(), index.entries(), events))
}

/// Section `name` of the container in `source` (`entry` its entry) read whole into
/// memory, for which `held` grows by three times its length: the bytes and what a parser
/// builds beside them (an index's sequences, the copy of an `.events` sequence). The
/// bytes come from the pages of `held`'s accountant, so a large section is given back to
/// the system, or kept for reuse inside the ledger, when it is dropped.
pub(crate) fn read_section<R: ByteSource>(
    source: &R,
    entry: Option<&Entry>,
    name: &str,
    held: &mut Reservation,
) -> Result<Vec<u8, &'static (dyn Allocator + Sync)>, BuildError> {
    let entry = entry.ok_or_else(|| ContainerError::NoSuchSection(name.into()))?;
    let len = usize::try_from(entry.len).map_err(|_| BuildError::TooLarge("a section"))?;
    held.try_grow(entry.len.saturating_mul(3))?;
    let mut bytes = Vec::new_in(held.memory().pages().allocator());
    bytes
        .try_reserve_exact(len)
        .map_err(|_| MemoryError::AllocationFailed {
            purpose: "a section read whole",
            bytes: entry.len,
        })?;
    bytes.resize(len, 0);
    source
        .read_at(entry.offset, &mut bytes)
        .map_err(|e| BuildError::Container(ContainerError::Read(e)))?;
    Ok(bytes)
}
