// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Derived representations (ADR 0032): what the engine builds from a graph file for a
//! call that needs it, as `LAGraph` builds the cached properties of a matrix. Each
//! representation the engine keeps ([`Representation`], declared beside the operations) has a
//! [`Builder`] entry, with its counted work and whether it is exact, beside the code
//! that builds it. The planner adds a builder to a plan when the call's needs ask for its
//! representation and the file and the session do not have it; a session keeps what was
//! built for later calls while it fits (`run::Session`).
//!
//! - [`Representation::Raw`]: the raw copy of the out-lists, decoded into the budget (ADR 0004).
//! - [`Representation::InLists`]: the in-lists of a directed graph whose file does not hold them,
//!   transposed from its out-lists and encoded in memory as a graph file stores them.
//! - [`Representation::Projection`]: the undirected projection of a directed graph, merged from its
//!   out- and in-lists (`adjacency::merge`).
//!
//! The others are not kept, and have no builder: [`Representation::Degrees`], each node's degree in
//! the projection, which `projection_degrees` counts from both lists without building
//! the projection (`adjacency::union_degrees`), a column of the call; and the weights of
//! [`Representation::Events`] and [`Representation::Property`], read beside the lists.

use everygraph_core::{
    MAX_SEGMENT_BYTES, Memory, MemoryError, MemoryKind, NodeArray, NodeId, Reservation,
};
use everygraph_format::adjacency::{
    Adjacency, AdjacencyIndex, EncodeError, encode, index_bytes_bound, merge, record_bytes,
    union_degrees,
};
use everygraph_kernels::edge_map::{Error, Raw, one_segment, one_segment_mut};
use everygraph_kernels::operation::Representation;

use crate::planner::{GraphFacts, InLists};

/// The counted work of a build on a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Built {
    /// Bytes the representation holds once built.
    pub held: u64,
    /// The most the build holds, the representation included.
    pub peak: u64,
    /// Whether both are exact; else they are upper bounds.
    pub exact: bool,
    /// Bytes of compressed lists it reads.
    pub bytes_read: u64,
}

/// A derived representation, declared once (ADR 0032).
#[derive(Clone, Copy, Debug)]
pub struct Builder {
    /// What it builds.
    pub rep: Representation,
    /// Its phase, as progress shows it.
    pub phase: &'static str,
    /// What it does, as `explain` writes it.
    pub step: &'static str,
    /// What it holds once built, as a holder of a plan names it.
    pub holds: &'static str,
    /// Its counted work on a graph, on `threads` threads, with the in-lists `inn`.
    pub work: fn(&GraphFacts, usize, InLists) -> Built,
}

/// Every builder, one per representation the engine keeps.
const BUILDERS: [Builder; 3] = [
    Builder {
        rep: Representation::Raw,
        phase: "decoding",
        step: "decode the edges into memory",
        holds: "raw copy of the edges",
        work: raw_work,
    },
    Builder {
        rep: Representation::InLists,
        phase: "transposing",
        step: "transpose the edges into memory",
        holds: "edges turned around",
        work: in_lists_work,
    },
    Builder {
        rep: Representation::Projection,
        phase: "merging",
        step: "merge both directions into memory",
        holds: "edges of both directions merged",
        work: projection_work,
    },
];

/// The builder of `rep`, if the engine builds and keeps it.
#[must_use]
pub fn builder(rep: Representation) -> Option<&'static Builder> {
    BUILDERS.iter().find(|b| b.rep == rep)
}

/// The builder of a representation that has one.
pub(crate) fn built(rep: Representation) -> &'static Builder {
    builder(rep).expect("the raw copy, the in-lists and the projection have builders")
}

/// Nodes per task of a merge and of the union degrees (`adjacency/merge.rs`, `GRAIN`).
const MERGE_GRAIN: u64 = 1 << 12;

/// The offsets and targets of the copy (`edge_map::Raw`).
fn raw_work(g: &GraphFacts, _: usize, _: InLists) -> Built {
    let bytes = 8 * (u64::from(g.nodes) + 1) + 4 * g.entries;
    Built {
        held: bytes,
        peak: bytes,
        exact: true,
        bytes_read: g.data_bytes,
    }
}

/// The in-lists a file does not hold, before they are built: their size as the graph's
/// statistics count it ([`GraphFacts::in_size`]); where they do not, no list longer than the
/// graph's nodes or entries, and records of at most
/// [`record_bound`](everygraph_format::adjacency::record_bound) bytes, `⌈d/4⌉ + 4d` for
/// a list of `d` entries.
#[must_use]
pub fn in_lists_bound(g: &GraphFacts) -> InLists {
    let n = u64::from(g.nodes);
    g.in_size.unwrap_or(InLists {
        data_bytes: 4 * g.entries + g.entries.div_ceil(4) + n,
        max_degree: u32::try_from(g.entries.min(n)).unwrap_or(u32::MAX),
    })
}

/// The offsets (8 per node) and targets (4 per entry) of the transposed lists, the out-
/// lists of one index block decoded at a time (a block holds at most 2^16 entries or one
/// list), then their encoding: the records' lengths (8 per node), the data part and the
/// index; then the data part and the index, parsed beside its bytes.
fn in_lists_work(g: &GraphFacts, _: usize, inn: InLists) -> Built {
    let n = u64::from(g.nodes);
    let index = index_bytes_bound(n, g.entries, inn.data_bytes).unwrap_or(u64::MAX);
    let block = 4 * u64::from(g.max_degree).max(1 << 16);
    let held = inn.data_bytes.saturating_add(index.saturating_mul(3));
    let encoding = (16 * (n + 1) + 4 * g.entries + block + inn.data_bytes).saturating_add(index);
    Built {
        held,
        peak: encoding.max(held),
        exact: false,
        // It decodes the out-lists twice: it counts, then it fills.
        bytes_read: 2 * g.data_bytes,
    }
}

/// A list of the projection holds at most the entries of the node's two lists, so at
/// most their entries and their longest lists together. A record codes its first entry
/// from the node and each other entry as a gap from the one before it
/// (`docs/spec/eg-adjacency.md` § 1). In the union every entry keeps a gap no longer than
/// in its own list, but one: the first entry of the list that starts later becomes a gap
/// from an entry of the other list, at most 4 bytes where it took at least 1. So the
/// projection's data is at most both data parts and 3 bytes a node.
#[must_use]
pub(crate) fn projection_graph(g: &GraphFacts, inn: InLists) -> GraphFacts {
    let n = u64::from(g.nodes);
    GraphFacts {
        entries: 2 * g.entries,
        data_bytes: g.data_bytes + inn.data_bytes + 3 * n,
        max_degree: g.max_degree.saturating_add(inn.max_degree),
        directed: false,
        kept: false,
        held: 0,
        opened: 0,
        inn: None,
        in_size: None,
        ..g.clone()
    }
}

/// The entry and byte offsets (16 per node), the data, the index while it is built, and
/// a task's three lists on each thread; then the data, the index, and its parse beside
/// it (`run::project`), which holds more than the merge where the index is most of it.
fn projection_work(g: &GraphFacts, threads: usize, inn: InLists) -> Built {
    let n = u64::from(g.nodes);
    let both = projection_graph(g, inn);
    let index = index_bytes_bound(n, both.entries, both.data_bytes).unwrap_or(u64::MAX);
    let merging =
        (16 * (n + 1) + both.data_bytes + union_buffers(g, threads, inn)).saturating_add(index);
    let held = both.data_bytes.saturating_add(index.saturating_mul(3));
    Built {
        held,
        peak: merging.max(held),
        exact: false,
        // It decodes both lists twice: it counts, then it fills.
        bytes_read: 2 * (g.data_bytes + inn.data_bytes),
    }
}

/// The buffers [`projection_degrees`] holds: a task's lists on each thread. The
/// column is the call's.
#[must_use]
pub(crate) fn projection_degrees_buffers(g: &GraphFacts, threads: usize, inn: InLists) -> u64 {
    union_buffers(g, threads, inn)
}

/// The most the tasks of a merge hold at once: per thread, both lists of a node and their
/// union, with the decoders' slack (`adjacency/merge.rs`, `unions`).
fn union_buffers(g: &GraphFacts, threads: usize, inn: InLists) -> u64 {
    let tasks = u64::from(g.nodes).div_ceil(MERGE_GRAIN).max(1);
    let lists = (u64::from(g.max_degree) + u64::from(inn.max_degree)) * 8 + 32;
    (threads as u64).min(tasks) * lists
}

/// Whether the in-lists of `g` can be built: their offsets and targets each in one
/// segment, which only wasm32 limits (ADR 0002).
#[must_use]
pub(crate) fn transposable(g: &GraphFacts) -> bool {
    8 * (u64::from(g.nodes) + 1) <= MAX_SEGMENT_BYTES
        && g.entries.saturating_mul(4) <= MAX_SEGMENT_BYTES
}

/// An adjacency encoded in memory: its index, parsed, its data part, and the reservation
/// that holds both.
#[derive(Debug)]
pub(crate) struct Encoded {
    index: AdjacencyIndex,
    data: Vec<u8>,
    held: Reservation,
}

impl Encoded {
    /// The lists.
    ///
    /// # Errors
    ///
    /// [`Error::Format`] if the data part is not of the index: it was made from it.
    pub(crate) fn adjacency(&self) -> Result<Adjacency<'_>, Error> {
        Adjacency::new(&self.index, &self.data).map_err(Error::Format)
    }

    /// Bytes it holds of its budget.
    #[must_use]
    pub(crate) fn held(&self) -> u64 {
        self.held.bytes()
    }
}

/// `merge`'s and `encode`'s errors, as the kernels' errors.
pub(crate) fn encode_error(e: EncodeError) -> Error {
    match e {
        EncodeError::Budget(refused) => Error::Memory(refused.into()),
        EncodeError::OutOfMemory { bytes } => Error::Memory(MemoryError::AllocationFailed {
            purpose: "derived lists",
            bytes,
        }),
        EncodeError::Decode(e) => Error::Decode(e),
        EncodeError::Offsets(what) => Error::Invalid(what),
        _ => Error::Invalid("the in-adjacency is not of the same graph"),
    }
}

/// The adjacency whose encoding is `index` and `data`, held by `held`, with its index
/// parsed beside its bytes, then alone.
fn parsed(index: &[u8], data: Vec<u8>, mut held: Reservation) -> Result<Encoded, Error> {
    let bytes = index.len() as u64;
    held.try_grow(2 * bytes)
        .map_err(|e| Error::Memory(e.into()))?;
    let index = AdjacencyIndex::parse(index).map_err(Error::Format)?;
    held.shrink((2 * bytes).saturating_sub(index.heap_bytes() as u64));
    Ok(Encoded { index, data, held })
}

/// The in-lists of the directed graph whose out-lists are `out`, transposed and encoded
/// within `memory` (`in_lists_work`). A node's in-list holds the nodes with an entry for
/// it, in increasing order, as a graph file's in-adjacency does.
///
/// # Errors
///
/// [`Error::Memory`] when they do not fit; [`Error::Decode`] for damaged out-lists;
/// [`Error::Invalid`] for more entries than one segment holds.
pub(crate) fn transpose(out: &Adjacency<'_>, memory: &Memory) -> Result<Encoded, Error> {
    let index = out.index();
    let n = index.nodes();
    let nodes = everygraph_core::usize_of(n);
    let entries = usize::try_from(index.entries())
        .map_err(|_| Error::Invalid("more entries than the address space"))?;
    let mut offsets = NodeArray::try_from_fn(memory, "in-lists offsets", nodes + 1, |_| 0_u64)?;
    let mut targets = NodeArray::try_from_fn(memory, "in-lists targets", entries, |_| 0_u32)?;
    let longest = (0..index.blocks())
        .map(|b| {
            let r = index.block_nodes(b);
            index.entry_offset(NodeId::new(r.end)).get()
                - index.entry_offset(NodeId::new(r.start)).get()
        })
        .max()
        .unwrap_or(0);
    let longest = usize::try_from(longest).map_err(|_| Error::Invalid("a block above memory"))?;
    let mut scratch = NodeArray::try_from_fn(memory, "in-lists scratch", longest, |_| 0_u32)?;
    let at = |v: u32| index.entry_offset(NodeId::new(v)).get();
    // Each out-list is read twice: once to count the in-degrees, once to place every
    // entry. Nodes come in increasing order, so each in-list is sorted as it is filled.
    for fill in [false, true] {
        let offsets = one_segment_mut(&mut offsets)?;
        let targets = one_segment_mut(&mut targets)?;
        for b in 0..index.blocks() {
            let block = index.block_nodes(b);
            let first = at(block.start);
            let len = usize::try_from(at(block.end) - first).unwrap_or(usize::MAX);
            let lists = &mut one_segment_mut(&mut scratch)?[..len];
            out.decode_lists(block.clone(), lists)?;
            for v in block {
                let from = usize::try_from(at(v) - first).unwrap_or(usize::MAX);
                let to = usize::try_from(at(v + 1) - first).unwrap_or(usize::MAX);
                for &target in &lists[from..to] {
                    let u = everygraph_core::usize_of(target);
                    if u >= nodes {
                        return Err(Error::Target { node: v, target });
                    }
                    if fill {
                        let slot = &mut offsets[u];
                        targets[usize::try_from(*slot).unwrap_or(usize::MAX)] = v;
                        *slot += 1;
                    } else {
                        offsets[u + 1] += 1;
                    }
                }
            }
        }
        if fill {
            // Each slot now holds the end of its list: the start of the next.
            offsets.copy_within(0..nodes, 1);
            offsets[0] = 0;
        } else {
            for v in 0..nodes {
                offsets[v + 1] += offsets[v];
            }
        }
    }
    drop(scratch);
    let offsets_slice = one_segment(&offsets)?;
    let targets_slice = one_segment(&targets)?;
    // The exact data part, as the plan counts it from the statistics: one pass over the
    // sorted in-lists.
    let mut data_bytes = 0;
    for (t, w) in (0..n).zip(offsets_slice.windows(2)) {
        let list = &targets_slice[usize::try_from(w[0]).unwrap_or(usize::MAX)
            ..usize::try_from(w[1]).unwrap_or(usize::MAX)];
        data_bytes +=
            record_bytes(t, list).ok_or(Error::Invalid("an in-list that is not increasing"))?;
    }
    let index_bound =
        index_bytes_bound(u64::from(n), index.entries(), data_bytes).unwrap_or(u64::MAX);
    // `encode` writes the records' lengths, the data part and the index outside the
    // budget: they are reserved beside it first, and the reservation then shrinks to
    // what it made.
    let mut held = memory.reserve(
        "in-lists",
        MemoryKind::Anonymous,
        (8 * (u64::from(n) + 1) + data_bytes).saturating_add(index_bound),
    )?;
    let encoded = encode(offsets_slice, targets_slice).map_err(encode_error)?;
    drop((offsets, targets));
    held.shrink(
        held.bytes()
            .saturating_sub((encoded.data.len() + encoded.index.len()) as u64),
    );
    parsed(&encoded.index, encoded.data, held)
}

/// The undirected projection of a directed graph, merged in memory from its out-lists
/// `out` and its in-lists `inn` (`projection_work`).
///
/// # Errors
///
/// [`Error::Memory`] when it does not fit; the errors of a damaged adjacency.
pub(crate) fn project(
    out: &Adjacency<'_>,
    inn: &Adjacency<'_>,
    memory: &Memory,
) -> Result<Encoded, Error> {
    let (merged, held) = merge(out, inn, memory).map_err(encode_error)?;
    parsed(&merged.index, merged.data, held)
}

/// The degree of each node of a directed graph in its undirected projection, from its
/// out-lists `out` and its in-lists `inn`, without building the projection.
///
/// # Errors
///
/// As [`project`].
pub(crate) fn projection_degrees(
    out: &Adjacency<'_>,
    inn: &Adjacency<'_>,
    memory: &Memory,
) -> Result<NodeArray<u32>, Error> {
    let n = everygraph_core::usize_of(out.index().nodes());
    let mut values = NodeArray::try_from_fn(memory, "degrees", n, |_| 0_u32)?;
    union_degrees(out, inn, memory, one_segment_mut(&mut values)?).map_err(encode_error)?;
    Ok(values)
}

/// The raw copy of `out` (`raw_work`).
///
/// # Errors
///
/// As `Raw::decode`.
pub(crate) fn decode(out: &Adjacency<'_>, memory: &Memory) -> Result<Raw<'static>, Error> {
    Raw::decode(out, memory)
}
