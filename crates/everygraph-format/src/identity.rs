// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The logical digests of a graph (`docs/spec/eg-container.md` § 6, "Graph identity"
//! and "Column digests"): the graph identity, over the node count, the directedness and
//! the lists of the out-adjacency with their events, and one digest per property column,
//! over its values. Neither depends on how the lists or the values are encoded, so a
//! re-encoding of the same graph keeps every stored result.
//!
//! The build computes both and writes them into its provenance record ([`seal`]);
//! readers take them from there ([`Container::graph_identity`](crate::container::Container::graph_identity),
//! [`Container::column_digest`](crate::container::Container::column_digest)), and
//! `verify --deep` computes them again and compares.
//!
//! The lists are hashed in **groups** of consecutive nodes. A group starts at node 0, at
//! every multiple of [`GROUP`], and at every node whose list starts in a later run of
//! [`GROUP`] entries than the list of the node before it. So a group holds at most
//! [`GROUP`] nodes and, but for one long list, about [`GROUP`] entries; the groups are
//! a function of the degrees alone, and are hashed in parallel.

use std::alloc::Allocator;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;
use std::ops::Range;

use everygraph_core::{
    ByteSink, ByteSource, InsufficientBudget, MAX_SEGMENT_BYTES, Memory, MemoryError, MemoryKind,
    NodeId, ReadError, Reservation, Rounding, par,
};

use crate::adjacency::{
    AdjacencyEvents, AdjacencyIndex, Decoder, FormatError, InLists, InListsCounter, ListCounts,
    events_section_bytes, index_bytes_bound, record_bound,
};
use crate::columns::{ColumnError, ColumnLayout, ColumnReader, MAX_LAYOUT_BYTES};
use crate::container::layout::small;
use crate::container::{
    ColumnDigest, ContainerError, Entry, GRAPH_ADJACENCY, GraphIdentity, IN_ADJACENCY, Kind,
    Provenance, RESULTS, Section, Writer,
};

/// Nodes, and entries, per group of the lists (module docs).
pub const GROUP: u32 = 1 << 16;

const GRAPH_TAG: &[u8; 8] = b"EGGRAPH\0";
const COLUMN_TAG: &[u8; 8] = b"EGCOLUMN";

/// The most bytes [`compute`] reads into one buffer from a source that is not mapped:
/// one segment (ADR 0002), so any size the budget allows on 64-bit targets and 1 GiB on
/// wasm32. A build checks its index and `.events` section against it before any work.
pub const MAX_READ: u64 = MAX_SEGMENT_BYTES;

/// Bytes gathered before a call of the hash function: 16 of its 1 KiB chunks, which it
/// hashes side by side with SIMD.
pub(crate) const HASH_BUFFER: usize = 1 << 14;

/// Groups of the lists decoded by one task, one after another: the buffers held at once
/// are those of the tasks that run, so few tasks of several groups each keep a pass
/// over a small graph within a small budget, as the blocks of the encoding did.
const GROUPS_PER_TASK: NonZeroUsize = NonZeroUsize::new(8).expect("8 > 0");

/// What the buffers of a pass over the lists are reserved as.
const PURPOSE: &str = "graph digest";

/// The digests [`compute`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Digests {
    /// The graph identity.
    pub graph: GraphIdentity,
    /// What the identity was computed from: BLAKE3 of the hashes of the out-adjacency's
    /// sections (`graph.sections`, spec § 6).
    pub graph_sections: [u8; 32],
    /// The digest of each property column that has one, and the hash of the column
    /// section it was computed from, by the name of that section
    /// (`<scope>/arrow/<column>`).
    pub columns: BTreeMap<String, (ColumnDigest, [u8; 32])>,
}

impl Digests {
    /// The parameters of the graph's provenance record that hold them (spec § 6):
    /// `graph` and `graph.sections`, and `digest.<column section>` for each column.
    pub fn parameters(&self) -> impl Iterator<Item = (String, String)> + '_ {
        let columns = self
            .columns
            .iter()
            .map(|(name, (d, hash))| (ColumnDigest::parameter(name), format!("{d} {}", hex(hash))));
        [
            ("graph".to_owned(), self.graph.to_string()),
            ("graph.sections".to_owned(), hex(&self.graph_sections)),
        ]
        .into_iter()
        .chain(columns)
    }
}

/// 64 lowercase hexadecimal digits.
pub(crate) fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// What a graph identity was computed from (spec § 6): BLAKE3 of the 32-byte hashes of
/// `index`, `data` and, when the adjacency has one, `events`, in this order. A reader
/// takes the identity as the graph's only while this matches its sections.
pub(crate) fn sections_hash(index: &Entry, data: &Entry, events: Option<&Entry>) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    for e in [Some(index), Some(data), events].into_iter().flatten() {
        hasher.update(&e.hash);
    }
    *hasher.finalize().as_bytes()
}

/// Why [`compute`] failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum DigestError {
    /// The source failed.
    Read(ReadError),
    /// The container failed: a record could not be written.
    Container(ContainerError),
    /// A section of the out-adjacency breaks its format.
    Adjacency(FormatError),
    /// A list of the out-adjacency is wrong: at this node, this.
    List(u32, &'static str),
    /// A section of the out-adjacency is missing.
    Missing(String),
    /// A column breaks its format.
    Column(ColumnError),
    /// A buffer does not fit the memory budget.
    Budget(InsufficientBudget),
    /// A buffer of this many bytes would pass the limit on a single allocation.
    TooLarge(u64),
}

impl fmt::Display for DigestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(e) => e.fmt(f),
            Self::Container(e) => e.fmt(f),
            Self::Adjacency(e) => e.fmt(f),
            Self::List(node, what) => write!(f, "node {node} of the graph: {what}"),
            Self::Missing(name) => write!(f, "the graph has no section {name}"),
            Self::Column(e) => e.fmt(f),
            Self::Budget(e) => e.fmt(f),
            Self::TooLarge(bytes) => write!(
                f,
                "a buffer of {bytes} bytes of the graph digest passes the allocation limit"
            ),
        }
    }
}

/// The message of the inner error is part of [`Display`](fmt::Display).
impl Error for DigestError {}

impl From<ReadError> for DigestError {
    fn from(e: ReadError) -> Self {
        Self::Read(e)
    }
}

impl From<ColumnError> for DigestError {
    fn from(e: ColumnError) -> Self {
        Self::Column(e)
    }
}

impl From<FormatError> for DigestError {
    fn from(e: FormatError) -> Self {
        Self::Adjacency(e)
    }
}

impl From<Stop> for DigestError {
    fn from(stop: Stop) -> Self {
        match stop {
            Stop::Bad(node, what) => Self::List(node, what),
            Stop::Budget(refused) => Self::Budget(refused),
            Stop::TooLarge(bytes) => Self::TooLarge(bytes),
            Stop::Read(e) => Self::Read(e),
        }
    }
}

impl From<ContainerError> for DigestError {
    fn from(e: ContainerError) -> Self {
        Self::Container(e)
    }
}

/// Computes the graph identity of the graph whose sections are `entries` of `source`,
/// directed or not, and the digest of each of its property columns but those of the
/// in-adjacency (derived from the out-adjacency) and of results. Buffers are reserved
/// against `memory`: for the lists, at most [`pass_bytes`]; then, one column at a time,
/// twice its layout and the buffers of one read of its values: at most 8,192 rows of
/// its type's width and their validity bits, however long the column and its strings.
///
/// # Errors
///
/// [`DigestError`]: the out-adjacency is missing, a section breaks its format, the
/// source failed, or a buffer did not fit.
pub fn compute<'a, S: ByteSource + Sync>(
    source: &'a S,
    entries: impl IntoIterator<Item = &'a Entry>,
    directed: bool,
    memory: &Memory,
) -> Result<Digests, DigestError> {
    compute_within(source, entries, directed, memory, MAX_READ)
}

/// [`compute`], with `limit` bytes for each buffer read from a source that is not mapped:
/// each part of the index (its header, block directory, block codecs, and each
/// Elias–Fano sequence) and the whole `.events` section are read into one buffer, and
/// one larger than `limit` stops the pass with [`DigestError::TooLarge`].
fn compute_within<'a, S: ByteSource + Sync>(
    source: &'a S,
    entries: impl IntoIterator<Item = &'a Entry>,
    directed: bool,
    memory: &Memory,
    limit: u64,
) -> Result<Digests, DigestError> {
    let entries: BTreeMap<&str, &Entry> = entries.into_iter().map(|e| (&*e.name, e)).collect();
    let section = |suffix: &str| entries.get(&*format!("{GRAPH_ADJACENCY}{suffix}")).copied();
    let missing = |suffix: &str| DigestError::Missing(format!("{GRAPH_ADJACENCY}{suffix}"));
    let index_entry = section(".index").ok_or_else(|| missing(".index"))?;
    let data_entry = section(".data").ok_or_else(|| missing(".data"))?;
    // The index is read a part at a time: the bytes of one part and the sequences
    // already read, at most twice the section. Each reservation is released after what
    // it covers is freed: at the end of the block, in reverse order.
    let (graph, events_entry) = {
        let mut held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
        held.try_grow(index_entry.len.saturating_mul(2))
            .map_err(DigestError::Budget)?;
        let index = AdjacencyIndex::parse_parts(index_entry.len, |at, len| {
            read_part(source, index_entry, at, len, limit)
        })?;
        let events_entry = match (index.has_events(), section(".events")) {
            (false, _) => None,
            (true, None) => return Err(missing(".events")),
            (true, Some(entry)) => Some(entry),
        };
        let events_bytes = match events_entry {
            Some(entry) => {
                held.try_grow(entry.len.saturating_mul(3))
                    .map_err(DigestError::Budget)?;
                Some(read_part(source, entry, 0, small(entry.len), limit)?)
            }
            None => None,
        };
        let events = events_bytes
            .as_deref()
            .map(|b| AdjacencyEvents::parse(b, &index))
            .transpose()?;
        if let Some(events) = &events {
            events.check()?;
        }
        let data = Bytes::of(source, data_entry);
        if data.len != index.data_bytes() {
            return Err(DigestError::Adjacency(FormatError::Length {
                expected: index.data_bytes(),
                actual: data.len,
            }));
        }
        let pass = Pass {
            digest: true,
            sums: false,
        };
        let (found, leaves_held) = scan(&index, &data, events.as_ref(), memory, pass)?;
        let events = events
            .as_ref()
            .map_or(index.entries(), AdjacencyEvents::events);
        let graph = graph_identity(
            u64::from(index.nodes()),
            directed,
            index.entries(),
            events,
            &found.leaves,
        );
        drop((found, leaves_held));
        (graph, events_entry)
    };
    let mut columns = BTreeMap::new();
    for (name, entry) in &entries {
        let Some(layout_name) = digested_column(entry) else {
            continue;
        };
        let layout_entry = entries
            .get(&*layout_name)
            .ok_or_else(|| DigestError::Missing(layout_name.clone()))?;
        if layout_entry.len > MAX_LAYOUT_BYTES {
            return Err(ColumnError::Invalid("a layout section exceeds 16 MiB").into());
        }
        let mut held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
        held.try_grow(layout_entry.len.saturating_mul(2))
            .map_err(DigestError::Budget)?;
        let bytes = read_part(source, layout_entry, 0, small(layout_entry.len), limit)?;
        let layout = ColumnLayout::parse(&bytes)?;
        let column = ColumnReader::open(&layout, Section::of(source, entry))?;
        held.try_grow(column.check_bytes())
            .map_err(DigestError::Budget)?;
        let (_, digest) = column.check_values()?;
        columns.insert((*name).to_owned(), (digest, entry.hash));
    }
    Ok(Digests {
        graph,
        graph_sections: sections_hash(index_entry, data_entry, events_entry),
        columns,
    })
}

/// Bytes `at .. at + len` of section `entry` of `source`: borrowed when it is in memory or
/// mapped, read into a buffer of at most `limit` bytes otherwise.
fn read_part<'f, S: ByteSource>(
    source: &'f S,
    entry: &Entry,
    at: u64,
    len: usize,
    limit: u64,
) -> Result<Cow<'f, [u8]>, DigestError> {
    let start = entry.offset + at;
    let end = start.saturating_add(len as u64);
    if end > entry.offset.saturating_add(entry.len) {
        return Err(FormatError::Truncated.into());
    }
    if let Some(bytes) = source.slice(start..end) {
        return Ok(Cow::Borrowed(bytes));
    }
    if len as u64 > limit {
        return Err(DigestError::TooLarge(len as u64));
    }
    let mut buf = vec![0; len];
    source.read_at(start, &mut buf)?;
    Ok(Cow::Owned(buf))
}

/// The most memory [`compute`] reserves for the lists of a graph of `nodes` nodes and
/// `entries` entries, whose records take `data_bytes`, with `events` stored events when
/// it has a `.events` section, on as many threads as `longest` has lengths: the index
/// read a part at a time (twice its bound), the `.events` section and its parse, the
/// group starts and leaves, and per task that runs one group's records and one list.
/// `longest` bounds the longest lists, one per thread, in any order; a list is also at
/// most `nodes` long. A task's two buffers hold whole pages as `rounding` says. A build
/// checks it before any work, with its other steps. The column digests come after the
/// lists and are not counted here ([`compute`]).
#[must_use]
pub fn pass_bytes(
    nodes: u64,
    entries: u64,
    data_bytes: u64,
    events: Option<u64>,
    longest: &[u64],
    rounding: Rounding,
) -> u64 {
    let index = index_bytes_bound(nodes, entries, data_bytes).unwrap_or(u64::MAX);
    let events = events.map_or(0, |e| {
        events_section_bytes(entries, e).map_or(u64::MAX, |b| b.saturating_mul(3))
    });
    let groups = nodes / u64::from(GROUP) + entries / u64::from(GROUP) + 2;
    // A task's buffers grow to its largest group and its longest list. A group's records
    // are at most a run of GROUP entries and one long list, and no more than the data.
    // The tasks that run at once hold different lists, so the longest lists bound them.
    let per_task = |list: u64| {
        let list = list.min(nodes);
        let group = (u64::from(GROUP) + list).min(entries);
        (record_bound(group) + u64::from(GROUP))
            .min(data_bytes)
            .saturating_add(4 * (list + 3))
            .saturating_add(rounding.most(2))
    };
    let mut longest = longest.to_vec();
    longest.sort_unstable_by(|a, b| b.cmp(a));
    let tasks =
        usize::try_from(groups.div_ceil(GROUPS_PER_TASK.get() as u64)).unwrap_or(usize::MAX);
    let lists = longest
        .into_iter()
        .take(tasks)
        .fold(0, |sum: u64, list| sum.saturating_add(per_task(list)));
    index
        .saturating_mul(2)
        .saturating_add(events)
        .saturating_add(groups * 36)
        .saturating_add(lists)
}

/// Records what a build records (spec § 6): adds `record`, with the graph identity and
/// the column digests of the graph `writer` holds among its parameters, as the
/// provenance record `name`, and makes it the record of every section that has none.
/// The graph is directed or not as `directed` says. Nothing is added when a digest
/// cannot be computed.
///
/// # Errors
///
/// As [`compute`], and [`DigestError::Container`] when the record cannot be added.
pub fn seal<S: ByteSink + Sync>(
    writer: &mut Writer<S>,
    name: &str,
    mut record: Provenance,
    directed: bool,
    memory: &Memory,
) -> Result<(), DigestError> {
    let digests = compute(writer.sink(), writer.entries(), directed, memory)?;
    record.parameters.extend(digests.parameters());
    let bare: Vec<String> = writer
        .entries()
        .filter(|e| e.provenance.is_none() && e.kind != Kind::PROVENANCE)
        .map(|e| e.name.to_string())
        .collect();
    writer.add_provenance(name, &record)?;
    for section in bare {
        writer.set_provenance(&section, Some(name))?;
    }
    Ok(())
}

/// The name of the layout section of `entry` when it is a column with a digest of its
/// own: a column section (kind 7) that holds neither a column of the in-adjacency nor
/// one of a result.
pub(crate) fn digested_column(entry: &Entry) -> Option<String> {
    let name = &*entry.name;
    if entry.kind != Kind::COLUMN || name.starts_with(IN_ADJACENCY) || name.starts_with(RESULTS) {
        return None;
    }
    let (scope, column) = name.split_once("/arrow/")?;
    Some(format!("{scope}/layout/{column}"))
}

/// The graph identity of a graph of `nodes` nodes, directed or not, with `pairs` entries
/// in its out-adjacency and `events` events (`pairs` without a `.events` section),
/// whose groups hash to `leaves`, in order.
pub(crate) fn graph_identity(
    nodes: u64,
    directed: bool,
    pairs: u64,
    events: u64,
    leaves: &[[u8; 32]],
) -> GraphIdentity {
    let mut hasher = blake3::Hasher::new();
    hasher.update(GRAPH_TAG);
    hasher.update(&nodes.to_le_bytes());
    hasher.update(&[u8::from(directed)]);
    hasher.update(&pairs.to_le_bytes());
    hasher.update(&events.to_le_bytes());
    for leaf in leaves {
        hasher.update(leaf);
    }
    GraphIdentity::from_bytes(*hasher.finalize().as_bytes())
}

/// The hash of one group of lists: for each node its degree (`u64`), then each
/// neighbour (`u32`), each followed by its number of events (`u64`) when the graph has
/// more events than pairs. The bytes are gathered on the stack, so that the hash
/// function sees whole runs of its chunks and the pass allocates nothing for them.
struct Leaf {
    hasher: blake3::Hasher,
    buf: [u8; HASH_BUFFER],
    len: usize,
    events: bool,
}

impl Leaf {
    fn new(events: bool) -> Self {
        Self {
            hasher: blake3::Hasher::new(),
            buf: [0; HASH_BUFFER],
            len: 0,
            events,
        }
    }

    fn degree(&mut self, d: u32) {
        self.put(&u64::from(d).to_le_bytes());
    }

    fn entry(&mut self, target: u32, events: u64) {
        self.put(&target.to_le_bytes());
        if self.events {
            self.put(&events.to_le_bytes());
        }
    }

    fn put(&mut self, bytes: &[u8]) {
        if self.len + bytes.len() > HASH_BUFFER {
            self.hasher.update(&self.buf[..self.len]);
            self.len = 0;
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }

    fn finish(mut self) -> [u8; 32] {
        self.hasher.update(&self.buf[..self.len]);
        *self.hasher.finalize().as_bytes()
    }
}

/// The digest of a column's values, fed row by row (spec § 6, "Column digests"). Short
/// values are gathered on the stack, as in [`Leaf`]: the digest allocates nothing.
pub(crate) struct ColumnHasher {
    head: [u8; 25],
    values: blake3::Hasher,
    nulls: blake3::Hasher,
    buf: [u8; HASH_BUFFER],
    len: usize,
}

impl ColumnHasher {
    /// A digest of a column of `rows` rows whose type has the layout code `code` and
    /// parameters `p1`, `p2`.
    pub(crate) fn new(code: u8, p1: u32, p2: u32, rows: u64) -> Self {
        let mut head = [0u8; 25];
        head[..8].copy_from_slice(COLUMN_TAG);
        head[8] = code;
        head[9..13].copy_from_slice(&p1.to_le_bytes());
        head[13..17].copy_from_slice(&p2.to_le_bytes());
        head[17..].copy_from_slice(&rows.to_le_bytes());
        Self {
            head,
            values: blake3::Hasher::new(),
            nulls: blake3::Hasher::new(),
            buf: [0; HASH_BUFFER],
            len: 0,
        }
    }

    /// The bytes of the next values, in row order. The hash function sees the same
    /// bytes in the same order however they are split.
    pub(crate) fn values(&mut self, bytes: &[u8]) {
        if self.len + bytes.len() > HASH_BUFFER {
            self.flush();
        }
        if bytes.len() >= HASH_BUFFER {
            self.values.update(bytes);
            return;
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }

    /// Row `row` is null.
    pub(crate) fn null(&mut self, row: u64) {
        self.nulls.update(&row.to_le_bytes());
    }

    fn flush(&mut self) {
        self.values.update(&self.buf[..self.len]);
        self.len = 0;
    }

    pub(crate) fn finish(mut self) -> ColumnDigest {
        self.flush();
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.head);
        hasher.update(self.values.finalize().as_bytes());
        hasher.update(self.nulls.finalize().as_bytes());
        ColumnDigest::from_bytes(*hasher.finalize().as_bytes())
    }
}

/// What one pass over the lists of an adjacency found.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scan {
    /// The counts of the lists for the `.stats` section.
    pub(crate) lists: ListCounts,
    /// The sum of `pair(v, t)` times its stored events over every entry `t` of the list
    /// of `v`.
    pub(crate) forward: u64,
    /// The sum of `pair(t, v)` over the same entries.
    pub(crate) backward: u64,
    /// The hash of each group, in order, when asked for.
    pub(crate) leaves: Vec<[u8; 32]>,
}

impl Scan {
    fn add(&mut self, other: Self) {
        self.lists.add(other.lists);
        self.forward = self.forward.wrapping_add(other.forward);
        self.backward = self.backward.wrapping_add(other.backward);
        self.leaves.extend(other.leaves);
    }
}

/// What a pass over the lists computes besides its checks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pass {
    /// The hash of each group (the graph identity's leaves).
    pub(crate) digest: bool,
    /// The counts of the lists and the sums of pair hashes of [`Scan`] (`verify`'s
    /// `.stats`, symmetry and transposition checks).
    pub(crate) sums: bool,
}

/// A 64-bit hash of the ordered pair `(u, v)`: the finalizer of `SplitMix64`, a
/// bijection, so two different pairs never share a hash. Damage makes the sums of
/// [`Scan`] of two different sets of pairs equal only by a 2^-64 accident; a file
/// crafted to make them collide can, which the section hashes do not prevent either.
fn pair(u: u32, v: u32) -> u64 {
    let mut z = (u64::from(u) << 32) | u64::from(v);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Why a scan stopped.
pub(crate) enum Stop {
    /// A list is wrong: at this node, this.
    Bad(u32, &'static str),
    /// A buffer does not fit in the memory budget.
    Budget(InsufficientBudget),
    /// A buffer of this many bytes would pass the limit on a single allocation.
    TooLarge(u64),
    /// The source failed.
    Read(ReadError),
}

/// The bytes of one section: borrowed when the source is in memory or mapped, read in
/// pieces otherwise.
pub(crate) struct Bytes<'f, S> {
    source: &'f S,
    pub(crate) mapped: Option<&'f [u8]>,
    offset: u64,
    pub(crate) len: u64,
}

impl<'f, S: ByteSource> Bytes<'f, S> {
    pub(crate) fn of(source: &'f S, entry: &Entry) -> Self {
        Self {
            source,
            mapped: source.slice(entry.offset..entry.offset.saturating_add(entry.len)),
            offset: entry.offset,
            len: entry.len,
        }
    }

    /// Bytes `range` of the section, borrowed or read into `buf` (reserved in `held`).
    pub(crate) fn get<'b, A: Allocator>(
        &self,
        start: u64,
        end: u64,
        buf: &'b mut Vec<u8, A>,
        held: &mut Reservation,
    ) -> Result<&'b [u8], Stop>
    where
        'f: 'b,
    {
        if let Some(all) = self.mapped {
            return Ok(&all[small(start)..small(end)]);
        }
        lengthen(buf, small(end - start), held)?;
        self.source
            .read_at(self.offset + start, buf)
            .map_err(Stop::Read)?;
        Ok(buf)
    }
}

/// The bytes of the section `entry`, whole, borrowed or read into a buffer reserved in
/// `held`.
pub(crate) fn whole<'f, S: ByteSource>(
    source: &'f S,
    entry: &Entry,
    held: &mut Reservation,
) -> Result<Cow<'f, [u8]>, Stop> {
    let bytes = Bytes::of(source, entry);
    if let Some(all) = bytes.mapped {
        return Ok(Cow::Borrowed(all));
    }
    let mut buf = Vec::new();
    bytes.get(0, bytes.len, &mut buf, held)?;
    Ok(Cow::Owned(buf))
}

/// Makes `buf` `len` long, `held` (its own reservation) covering its capacity in whole
/// pages. A buffer that grows gets exactly `len`, in a new block made after the old one
/// is freed: every caller overwrites the whole buffer, so nothing is copied, and the two
/// blocks are never held together. A doubled capacity would be memory no reservation
/// holds, as large as the longest list (a hub's).
fn lengthen<T: Copy + Default, A: Allocator>(
    buf: &mut Vec<T, A>,
    len: usize,
    held: &mut Reservation,
) -> Result<(), Stop> {
    if len > buf.capacity() {
        let new = len as u64 * size_of::<T>() as u64;
        if new > MAX_READ {
            return Err(Stop::TooLarge(new));
        }
        let rounding = held.memory().pages().rounding();
        held.try_resize(held.bytes().max(rounding.block(new)))
            .map_err(Stop::Budget)?;
        buf.clear();
        buf.shrink_to_fit();
        buf.reserve_exact(len);
    }
    buf.resize(len, T::default());
    Ok(())
}

/// The groups of the lists of `index` (module docs), as the node each starts at, then
/// the node count.
fn group_starts(index: &AdjacencyIndex) -> Vec<u32> {
    let nodes = index.nodes();
    let entry = |v: u32| index.entry_offset(NodeId::new(v)).get();
    // The first node at or after `from` whose list starts at entry `at` or later.
    let first_from = |from: u32, at: u64| {
        let (mut lo, mut hi) = (from, nodes);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if entry(mid) < at {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    };
    let mut starts = vec![0];
    let mut v = 0;
    while v < nodes {
        let run = entry(v) / u64::from(GROUP);
        let next_multiple = (v / GROUP + 1).saturating_mul(GROUP).min(nodes);
        let next_run = first_from(v + 1, (run + 1) * u64::from(GROUP));
        v = next_multiple.min(next_run);
        starts.push(v);
    }
    starts
}

/// Decodes every list of an adjacency, in parallel by groups, and checks it: every
/// neighbour below the node count, every list strictly increasing, the events whole.
/// With `digest`, hashes each group too.
pub(crate) fn scan<S: ByteSource + Sync>(
    index: &AdjacencyIndex,
    data: &Bytes<'_, S>,
    events: Option<&AdjacencyEvents<'_>>,
    memory: &Memory,
    Pass { digest, sums }: Pass,
) -> Result<(Scan, Reservation), Stop> {
    let nodes = index.nodes();
    let many_events = events.is_some_and(|e| e.events() > index.entries());
    // The group starts, and the leaves once: at most a group per GROUP nodes and per
    // GROUP entries, and one more.
    let groups = u64::from(nodes / GROUP) + index.entries() / u64::from(GROUP) + 2;
    let mut held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
    held.try_grow(groups * (4 + if digest { 32 } else { 0 }))
        .map_err(Stop::Budget)?;
    let starts = group_starts(index);
    let decoder = Decoder::best();
    let per_task = par::map_ranges(starts.len() - 1, GROUPS_PER_TASK, |groups| {
        // From the budget's pages: a buffer as long as a hub's list goes back to the
        // system when the task ends, not to its thread's heap.
        // The reservations first: each is released after the buffer it covers is freed.
        let mut piece_held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
        let mut list_held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
        let pages = memory.pages().allocator();
        let (mut piece, mut list) = (Vec::new_in(pages), Vec::new_in(pages));
        let mut found = Scan::default();
        for g in groups {
            let group: Range<u32> = starts[g]..starts[g + 1];
            let mut leaf = digest.then(|| Leaf::new(many_events));
            let first = index.entry_offset(NodeId::new(group.start)).get();
            let mut multiplicities = match events {
                Some(e) => Some(
                    e.multiplicities_from(first)
                        .map_err(|_| Stop::Bad(group.start, "its events do not read"))?,
                ),
                None => None,
            };
            // A group holds about GROUP entries but for one long list, as a block of
            // the encoding does: its records are read at once.
            let range = index.data_range(group.clone());
            let bytes = data.get(range.start, range.end, &mut piece, &mut piece_held)?;
            for v in group {
                let d = index.degree(NodeId::new(v));
                if let Some(leaf) = &mut leaf {
                    leaf.degree(d);
                }
                if d == 0 {
                    continue;
                }
                // Room for the SIMD decoders' last group (the codec's `Batch` keeps it).
                let room = usize::try_from(d).map_or(usize::MAX, |d| d.saturating_add(3));
                if list.len() < room {
                    lengthen(&mut list, room, &mut list_held)?;
                }
                let record = index.record_range(NodeId::new(v));
                let corrupt = || Stop::Bad(v, "its record does not decode");
                let rec = &bytes[small(record.start - range.start)..];
                let used = decoder
                    .list(rec, v, small(u64::from(d)), small(u64::from(d)), &mut list)
                    .map_err(|_| corrupt())?;
                if used as u64 != record.end - record.start {
                    return Err(corrupt());
                }
                let mut previous = None;
                for &t in &list[..small(u64::from(d))] {
                    if t >= nodes {
                        return Err(Stop::Bad(v, "a neighbour is not below the number of nodes"));
                    }
                    if previous.is_some_and(|p| t <= p) {
                        return Err(Stop::Bad(v, "its list is not strictly increasing"));
                    }
                    previous = Some(t);
                    let m = match multiplicities.as_mut() {
                        Some(m) => m.next().ok_or(Stop::Bad(v, "its events end early"))?,
                        None => 1,
                    };
                    if let Some(leaf) = &mut leaf {
                        leaf.entry(t, m);
                    }
                    if sums {
                        found.forward = found.forward.wrapping_add(pair(v, t).wrapping_mul(m));
                        found.backward = found.backward.wrapping_add(pair(t, v).wrapping_mul(m));
                    }
                }
                if sums {
                    found
                        .lists
                        .add_list(v, list[..small(u64::from(d))].iter().copied());
                }
            }
            if let Some(leaf) = leaf {
                found.leaves.push(leaf.finish());
            }
        }
        Ok(found)
    });
    let mut all = Scan {
        leaves: Vec::with_capacity(if digest { starts.len() - 1 } else { 0 }),
        ..Scan::default()
    };
    for task in per_task {
        all.add(task?);
    }
    Ok((all, held))
}

/// The size of the in-lists of an adjacency ([`InListsCounter`]): its lists decoded
/// in node order, on one thread, since each in-list grows in that order.
pub(crate) fn in_lists<S: ByteSource>(
    index: &AdjacencyIndex,
    data: &Bytes<'_, S>,
    memory: &Memory,
) -> Result<InLists, Stop> {
    let mut counter = InListsCounter::new(memory, index.nodes()).map_err(|e| match e {
        MemoryError::Budget(b) => Stop::Budget(b),
        _ => Stop::TooLarge(8 * u64::from(index.nodes())),
    })?;
    // The reservations first: each is released after the buffer it covers is freed.
    let mut piece_held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
    let mut list_held = Reservation::empty(memory, PURPOSE, MemoryKind::Anonymous);
    let pages = memory.pages().allocator();
    let (mut piece, mut list) = (Vec::new_in(pages), Vec::new_in(pages));
    let decoder = Decoder::best();
    let starts = group_starts(index);
    for group in starts.windows(2) {
        let range = index.data_range(group[0]..group[1]);
        let bytes = data.get(range.start, range.end, &mut piece, &mut piece_held)?;
        for v in group[0]..group[1] {
            let d = small(u64::from(index.degree(NodeId::new(v))));
            if d == 0 {
                continue;
            }
            if list.len() < d + 3 {
                lengthen(&mut list, d + 3, &mut list_held)?;
            }
            let record = index.record_range(NodeId::new(v));
            decoder
                .list(
                    &bytes[small(record.start - range.start)..],
                    v,
                    d,
                    d,
                    &mut list,
                )
                .map_err(|_| Stop::Bad(v, "its record does not decode"))?;
            for &t in &list[..d] {
                // The data part is read again: a source that changed since the scan must
                // not reach the counter with a target outside it.
                if t >= index.nodes() {
                    return Err(Stop::Bad(v, "a neighbour is not below the number of nodes"));
                }
                counter.add(v, t);
            }
        }
    }
    Ok(counter.finish())
}

#[cfg(test)]
mod tests {
    use everygraph_core::MemorySource;

    use super::*;
    use crate::adjacency::{Encoded, encode};

    /// A source that is never mapped, as a file written through a sink.
    struct Unmapped(MemorySource<Vec<u8>>);

    impl ByteSource for Unmapped {
        fn len(&self) -> u64 {
            self.0.len()
        }

        fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
            self.0.read_at(offset, buf)
        }
    }

    /// A writer holding the adjacency of `n` nodes of up to two neighbours each, and its
    /// encoding.
    fn graph(n: u32) -> (Writer<MemorySource<Vec<u8>>>, Encoded) {
        let mut offsets = vec![0_u64];
        let mut targets = Vec::new();
        for v in 0..n {
            let mut list: Vec<u32> = [(v * 7 + 1) % n, (v * 13 + 5) % n]
                .into_iter()
                .filter(|&t| t != v)
                .collect();
            list.sort_unstable();
            list.dedup();
            targets.extend(list);
            offsets.push(targets.len() as u64);
        }
        let e = encode(&offsets, &targets).unwrap();
        let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
        w.add_section("adjacency.out.index", Kind::ADJACENCY_INDEX, &e.index, None)
            .unwrap();
        w.add_section("adjacency.out.data", Kind::ADJACENCY_DATA, &e.data, None)
            .unwrap();
        (w, e)
    }

    /// An index larger than the limit on one buffer is read a part at a time: the
    /// identity of a graph whose index passes the limit is still computed.
    #[test]
    fn an_index_above_the_buffer_limit_is_read_by_parts() {
        let (w, e) = graph(20_000);
        let entries: Vec<Entry> = w.entries().cloned().collect();
        let mapped = compute(w.sink(), &entries, true, &Memory::unlimited()).unwrap();
        let source = Unmapped(w.into_sink());
        let limit = e.index.len() as u64 - 1;
        let memory = Memory::unlimited();
        let by_parts = compute_within(&source, &entries, true, &memory, limit).unwrap();
        assert_eq!(by_parts, mapped);
        // Read whole, the index would not fit.
        let whole = read_part(&source, &entries[1], 0, e.index.len(), limit);
        assert!(matches!(whole, Err(DigestError::TooLarge(_))));
        // A buffer of exactly the limit is read.
        assert!(read_part(&source, &entries[1], 0, e.index.len(), limit + 1).is_ok());
    }

    /// A scan reserves its group starts and leaves before it makes them: 4 and 32 bytes
    /// a group, for groups of nodes and of entries alike, on graphs of one, two and many
    /// groups.
    #[test]
    fn a_scan_reserves_its_group_starts_and_leaves() {
        let isolated = |n: usize| {
            let e = encode(&vec![0; n + 1], &[]).unwrap();
            let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
            w.add_section("adjacency.out.data", Kind::ADJACENCY_DATA, &e.data, None)
                .unwrap();
            (w, e)
        };
        let pass = Pass {
            digest: true,
            sums: false,
        };
        for (w, e) in [
            isolated(5),
            isolated(GROUP as usize + 5),
            graph((1 << 18) + 5),
        ] {
            let entries: Vec<Entry> = w.entries().cloned().collect();
            let index = AdjacencyIndex::parse(&e.index).unwrap();
            let data = Bytes::of(w.sink(), &entries[0]);
            let Ok((found, held)) = scan(&index, &data, None, &Memory::unlimited(), pass) else {
                panic!("the scan failed");
            };
            let starts = group_starts(&index).len() as u64;
            let need = 4 * starts + 32 * found.leaves.len() as u64;
            assert!(held.bytes() >= need, "{} B held for {need} B", held.bytes());
        }
    }

    /// The leaves of a graph's identity are held in one block of their count, the bytes
    /// their reservation counts: a vector grown leaf by leaf would hold up to twice that.
    #[test]
    fn the_leaves_are_held_in_one_block_of_their_count() {
        // 2^18 + 5 nodes and about twice as many entries: groups for two tasks.
        let (w, e) = graph((1 << 18) + 5);
        let entries: Vec<Entry> = w.entries().cloned().collect();
        let index = AdjacencyIndex::parse(&e.index).unwrap();
        let data = Bytes::of(w.sink(), &entries[0]);
        let pass = Pass {
            digest: true,
            sums: false,
        };
        let Ok((found, _held)) = scan(&index, &data, None, &Memory::unlimited(), pass) else {
            panic!("the scan failed");
        };
        assert_eq!(found.leaves.len(), group_starts(&index).len() - 1);
        assert!(found.leaves.len() > GROUPS_PER_TASK.get());
        assert_eq!(found.leaves.capacity(), found.leaves.len());
    }

    /// A column's digest is that of its bytes in order however they are split: a piece
    /// that fills the buffer, one that does not fit beside what it holds, one that is
    /// larger than it, and single bytes before and after each.
    #[test]
    fn a_column_digest_does_not_depend_on_how_its_bytes_are_split() {
        let bytes: Vec<u8> = (0..4 * HASH_BUFFER + 7)
            .map(|i| u8::try_from(i * 31 % 251).unwrap())
            .collect();
        let digest = |pieces: &[usize]| {
            let mut hasher = ColumnHasher::new(3, 8, 0, 9);
            let mut at = 0;
            for &len in pieces.iter().chain([&usize::MAX]) {
                let end = at + len.min(bytes.len() - at);
                hasher.values(&bytes[at..end]);
                at = end;
            }
            hasher.finish()
        };
        let h = HASH_BUFFER;
        let whole = digest(&[]);
        for pieces in [
            &[1, h, h - 1, 1, 1][..],
            &[h - 1, 1, 1, h + 3, 2],
            &[1; 3],
            &[5, h - 5, h, 7, h - 7],
        ] {
            assert_eq!(digest(pieces), whole, "{pieces:?}");
        }
    }

    /// On 64-bit targets a part of an unmapped source above 1 GiB (the index of about
    /// 1.7·10^9 nodes, a large `.events` section) is read into one buffer: the build's
    /// file sink is not mapped.
    #[test]
    #[cfg(target_pointer_width = "64")]
    #[cfg_attr(miri, ignore = "a buffer of 1 GiB")]
    fn a_part_above_one_gib_of_an_unmapped_source_is_read() {
        /// A source of zeros that is never mapped.
        struct Zeros(u64);

        impl ByteSource for Zeros {
            fn len(&self) -> u64 {
                self.0
            }

            fn read_at(&self, _: u64, buf: &mut [u8]) -> Result<(), ReadError> {
                buf.fill(0);
                Ok(())
            }
        }

        let len = (1 << 30) + 1;
        let entry = Entry {
            name: "adjacency.out.events".into(),
            kind: Kind::ADJACENCY_EVENTS,
            codec: crate::container::Codec::NONE,
            offset: 0,
            len,
            hash: [0; 32],
            provenance: None,
        };
        let source = Zeros(len);
        let part = read_part(&source, &entry, 0, small(len), MAX_READ).unwrap();
        assert_eq!(part.len() as u64, len);
    }
}
