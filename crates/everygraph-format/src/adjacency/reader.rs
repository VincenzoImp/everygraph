// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Reading: the decoders, single lists, batches of consecutive lists, the whole graph.

use std::num::NonZeroUsize;
use std::ops::Range;

use everygraph_core::{NodeId, Reservation, par};

use super::decode::{Batch, Done, Ends, Job, SLACK, grow, grow_held, to_usize};
use super::index::AdjacencyIndex;
use super::simd::Decoder;
use super::{DecodeError, FormatError, ListError};

/// Nodes per task when offsets are written in parallel.
const OFFSET_GRAIN: NonZeroUsize = NonZeroUsize::new(1 << 16).expect("non-zero");

/// A compressed adjacency: its index and its data part, in memory (a heap buffer or a
/// memory map). Cheap to create and to copy; every method takes `&self`, so one value
/// can be shared by many threads.
///
/// A [`window`](Self::window) holds the records of a range of nodes only, for a data
/// part that is read piece by piece.
#[derive(Clone, Copy, Debug)]
pub struct Adjacency<'a> {
    index: &'a AdjacencyIndex,
    data: &'a [u8],
    /// The nodes whose records `data` holds: `first..end`.
    first: u32,
    end: u32,
    /// Offset in the data part of `data[0]`.
    base: u64,
    decoder: Decoder,
}

impl<'a> Adjacency<'a> {
    /// Pairs an index with its data part, using [`Decoder::best`].
    ///
    /// # Errors
    ///
    /// [`FormatError::Length`] if `data` is not as long as the index says.
    pub fn new(index: &'a AdjacencyIndex, data: &'a [u8]) -> Result<Self, FormatError> {
        let actual = u64::try_from(data.len()).unwrap_or(u64::MAX);
        if actual != index.data_bytes() {
            return Err(FormatError::Length {
                expected: index.data_bytes(),
                actual,
            });
        }
        Ok(Self {
            index,
            data,
            first: 0,
            end: index.nodes(),
            base: 0,
            decoder: Decoder::best(),
        })
    }

    /// The lists of `nodes` alone, from `records`: the bytes of the data part from the
    /// start of the record of `nodes.start` to the end of the record of `nodes.end − 1`.
    /// Only nodes of the window may be decoded.
    ///
    /// # Errors
    ///
    /// [`FormatError::Length`] if `records` is not as long as the index says.
    ///
    /// # Panics
    ///
    /// If `nodes` is not a range within `0..nodes()`.
    pub fn window(
        index: &'a AdjacencyIndex,
        nodes: Range<u32>,
        records: &'a [u8],
    ) -> Result<Self, FormatError> {
        assert!(
            nodes.start <= nodes.end && nodes.end <= index.nodes(),
            "nodes {nodes:?} outside 0..{}",
            index.nodes()
        );
        let bytes = index.data_range(nodes.clone());
        let actual = u64::try_from(records.len()).unwrap_or(u64::MAX);
        if actual != bytes.end - bytes.start {
            return Err(FormatError::Length {
                expected: bytes.end - bytes.start,
                actual,
            });
        }
        Ok(Self {
            index,
            data: records,
            first: nodes.start,
            end: nodes.end,
            base: bytes.start,
            decoder: Decoder::best(),
        })
    }

    /// The same adjacency read with another decoder.
    #[must_use]
    pub fn with_decoder(self, decoder: Decoder) -> Self {
        Self { decoder, ..self }
    }

    /// The nodes whose lists can be decoded: all of them, or those of a
    /// [`window`](Self::window).
    #[must_use]
    pub fn nodes(&self) -> Range<u32> {
        self.first..self.end
    }

    /// The decoder in use.
    #[must_use]
    pub fn decoder(&self) -> Decoder {
        self.decoder
    }

    /// The index.
    #[must_use]
    pub fn index(&self) -> &'a AdjacencyIndex {
        self.index
    }

    /// The neighbours of `v`, decoded into `buf`, whose memory `held` holds: `buf`
    /// grows as needed, with `held`, and is never shrunk, so reusing it costs nothing.
    ///
    /// # Untrusted input
    ///
    /// Every record is checked to end where the index says, but a damaged or hostile
    /// file can still hold records that decode to lists that are not increasing or that
    /// name targets `>= nodes()`. Code that indexes arrays with decoded targets checks
    /// them first (#44).
    ///
    /// # Errors
    ///
    /// [`ListError::Decode`] if the record of `v` is corrupt; [`ListError::Budget`] or
    /// [`ListError::OutOfMemory`] if `buf` has to grow beyond what the budget of `held`
    /// or the allocator gives.
    ///
    /// # Panics
    ///
    /// If `v` is not a node of [`nodes`](Self::nodes).
    pub fn neighbors<'b>(
        &self,
        v: NodeId,
        buf: &'b mut Vec<u32>,
        held: &mut Reservation,
    ) -> Result<&'b [u32], ListError> {
        let d = self.index.degree(v);
        let d = usize::try_from(d).expect("usize has at least 32 bits");
        let k = self.prefix(v, d, d, buf, held)?;
        Ok(&buf[..k])
    }

    /// The first `k` neighbours of `v` (all of them if it has fewer), decoded into
    /// `buf` as by [`neighbors`](Self::neighbors), without decoding the rest of the
    /// list. The degree is [`AdjacencyIndex::degree`].
    ///
    /// # Errors
    ///
    /// As [`neighbors`](Self::neighbors), where the record of `v` was read.
    ///
    /// # Panics
    ///
    /// If `v` is not a node of [`nodes`](Self::nodes).
    pub fn neighbors_prefix<'b>(
        &self,
        v: NodeId,
        k: usize,
        buf: &'b mut Vec<u32>,
        held: &mut Reservation,
    ) -> Result<&'b [u32], ListError> {
        let d = usize::try_from(self.index.degree(v)).expect("usize has at least 32 bits");
        let k = self.prefix(v, d, k.min(d), buf, held)?;
        Ok(&buf[..k])
    }

    fn prefix(
        &self,
        v: NodeId,
        d: usize,
        k: usize,
        buf: &mut Vec<u32>,
        held: &mut Reservation,
    ) -> Result<usize, ListError> {
        if k == 0 {
            return Ok(0);
        }
        let corrupt = DecodeError {
            first: v.get(),
            end: v.get() + 1,
        };
        assert!(
            (self.first..self.end).contains(&v.get()),
            "node {v} outside the window"
        );
        let range = self.index.record_range(v);
        grow_held(buf, k + SLACK, held)?;
        let used = self
            .decoder
            .list(
                &self.data[to_usize(range.start - self.base)..],
                v.get(),
                d,
                k,
                buf,
            )
            .map_err(|_| corrupt)?;
        if k == d && used as u64 != range.end - range.start {
            return Err(corrupt.into());
        }
        Ok(k)
    }

    /// Decodes from `nodes.start` into `out` while the lists fit in `limit` entries,
    /// each record checked against the index; returns where it stopped.
    fn decode_into(
        &self,
        nodes: Range<u32>,
        limit: usize,
        (prefix, select): (usize, Option<&mut dyn FnMut(u32) -> bool>),
        out: &mut [u32],
        ends: &mut Ends,
    ) -> Result<Done, DecodeError> {
        let job = Job {
            data: self.data,
            base: self.base,
            entries: self.index.entry_offsets(),
            bytes: self.index.byte_offsets(),
            nodes,
            limit,
            prefix,
            select,
        };
        self.decoder.run(job, out, ends)
    }

    /// Decodes consecutive lists into `batch`, replacing what it held: from
    /// `nodes.start`, while the next list still fits in `max_entries` entries (the
    /// first list always goes in, whatever its length), up to `nodes.end`. Returns the
    /// first node not decoded, where the next batch starts.
    ///
    /// This is how sequential access decodes: a batch at a time, before the work on it
    /// (ADR 0004, condition 2); batches of a few thousand entries stay in the L1 cache
    /// (the lab used 8,192). A block (see [`AdjacencyIndex::block_nodes`]) with
    /// `usize::MAX` is a batch too.
    ///
    /// # Untrusted input
    ///
    /// Every record is checked to end where the index says, but a damaged or hostile
    /// file can still hold records that decode to lists that are not increasing or that
    /// name targets `>= nodes()`. Code that indexes arrays with decoded targets checks
    /// them first (#44).
    ///
    /// # Errors
    ///
    /// [`DecodeError`] if a record in the range is corrupt; the batch is then empty.
    ///
    /// # Panics
    ///
    /// If `nodes` is not a range within [`nodes`](Self::nodes), or the batch does not fit in
    /// memory on this target.
    pub fn decode_nodes(
        &self,
        nodes: Range<u32>,
        max_entries: usize,
        batch: &mut Batch,
    ) -> Result<u32, DecodeError> {
        self.decode_into_batch(nodes, (usize::MAX, None), max_entries, batch)
    }

    /// As [`decode_nodes`](Self::decode_nodes), but only of the lists of the nodes that
    /// `select` passes, and of each only its first `prefix` entries (all of them if it
    /// has fewer): list `i` of the batch is then that prefix, empty for a node left out,
    /// and `max_entries` counts the entries decoded. The record of a node left out is
    /// not read. A reader that needs only some lists, or only the start of each, does
    /// not decode the rest (bottom-up BFS skips the nodes it reached and stops at the
    /// first parent).
    ///
    /// `select` is called once for each node of the batch, in order, and once more for
    /// the node a batch stops before. A record decoded in full is checked to end where
    /// the index says; a prefix is not, so a damaged byte after it goes unseen. On
    /// damaged input, a prefix may also read past its own record, into the records
    /// after it, but never past the bytes this adjacency holds.
    ///
    /// # Errors
    ///
    /// As [`decode_nodes`](Self::decode_nodes).
    ///
    /// # Panics
    ///
    /// As [`decode_nodes`](Self::decode_nodes).
    pub fn decode_prefixes(
        &self,
        nodes: Range<u32>,
        prefix: usize,
        mut select: impl FnMut(u32) -> bool,
        max_entries: usize,
        batch: &mut Batch,
    ) -> Result<u32, DecodeError> {
        self.decode_into_batch(nodes, (prefix, Some(&mut select)), max_entries, batch)
    }

    fn decode_into_batch(
        &self,
        nodes: Range<u32>,
        (prefix, select): (usize, Option<&mut dyn FnMut(u32) -> bool>),
        max_entries: usize,
        batch: &mut Batch,
    ) -> Result<u32, DecodeError> {
        assert!(
            self.first <= nodes.start && nodes.start <= nodes.end && nodes.end <= self.end,
            "nodes {nodes:?} outside {:?}",
            self.first..self.end
        );
        batch.first = nodes.start;
        batch.clear();
        if nodes.is_empty() {
            return Ok(nodes.end);
        }
        grow(
            &mut batch.targets,
            self.prefix_entries(nodes.clone(), prefix, max_entries),
        );
        let (targets, ends) = (&mut batch.targets, &mut batch.ends);
        match self.decode_into(nodes, max_entries, (prefix, select), targets, ends) {
            Ok(done) => {
                batch.entries = done.entries;
                Ok(done.node)
            }
            Err(e) => {
                batch.ends.clear();
                Err(e)
            }
        }
    }

    /// The length [`decode_nodes`](Self::decode_nodes) with these arguments grows a
    /// batch's buffer to, at most: the entries it may decode (the first list always, then
    /// lists up to `max_entries`), and the decoders' slack. For [`Batch::reserve`].
    ///
    /// # Panics
    ///
    /// If `nodes` is not a range within `0..nodes()`.
    #[must_use]
    pub fn batch_entries(&self, nodes: Range<u32>, max_entries: usize) -> usize {
        if nodes.is_empty() {
            return 0;
        }
        let ef = self.index.entry_offsets();
        let (start, end) = (to_usize(nodes.start.into()), to_usize(nodes.end.into()));
        let (first, second) = ef.get_pair(start);
        let span = to_usize(ef.get(end) - first);
        max_entries.max(to_usize(second - first)).min(span) + SLACK
    }

    /// As [`batch_entries`](Self::batch_entries), for
    /// [`decode_prefixes`](Self::decode_prefixes) with `prefix`: no more than the first
    /// list's prefix or `max_entries`.
    ///
    /// # Panics
    ///
    /// If `nodes` is not a range within `0..nodes()`.
    #[must_use]
    pub fn prefix_entries(&self, nodes: Range<u32>, prefix: usize, max_entries: usize) -> usize {
        let all = self.batch_entries(nodes, max_entries);
        all.min(max_entries.max(prefix).saturating_add(SLACK))
    }

    /// Entries `from..to` of the list of `v`, decoded into `batch` as its one list,
    /// without the entries before or after them: the later pieces of a list that a
    /// reader decodes until it has what it needs. `prev` is entry `from − 1` as an
    /// earlier decode returned it; `from` is a multiple of four with `4 ≤ from < to`, and
    /// `to` is at most the degree. A part that ends the list is checked to end where the
    /// index says.
    ///
    /// # Untrusted input
    ///
    /// As [`decode_nodes`](Self::decode_nodes). A wrong `prev` gives wrong targets. A
    /// part that does not end the list is not checked against the record's end: on
    /// damaged input it may read past the record, but never past the bytes this
    /// adjacency holds.
    ///
    /// # Errors
    ///
    /// [`DecodeError`] if the record of `v` is corrupt where it was read; the batch is
    /// then empty.
    ///
    /// # Panics
    ///
    /// If `v` is not a node of [`nodes`](Self::nodes), or `from` and `to` are not as
    /// above.
    pub fn decode_part(
        &self,
        v: NodeId,
        (from, prev): (usize, u32),
        to: usize,
        batch: &mut Batch,
    ) -> Result<(), DecodeError> {
        let d = to_usize(self.index.degree(v).into());
        assert!(
            from.is_multiple_of(4) && 4 <= from && from < to && to <= d,
            "entries {from}..{to} of a list of {d}"
        );
        assert!(
            (self.first..self.end).contains(&v.get()),
            "node {v} outside the window"
        );
        batch.first = v.get();
        batch.clear();
        let corrupt = DecodeError {
            first: v.get(),
            end: v.get() + 1,
        };
        let range = self.index.record_range(v);
        let rec = &self.data[to_usize(range.start - self.base)..];
        grow(&mut batch.targets, self.part_entries(from, to));
        let used = self
            .decoder
            .resume(rec, d, (from, prev), to, &mut batch.targets)
            .map_err(|_| corrupt)?;
        if to == d && used as u64 != range.end - range.start {
            return Err(corrupt);
        }
        batch.entries = to - from;
        batch.ends.entries.push(to - from);
        batch.ends.bytes.push(to_usize(range.end - self.base));
        Ok(())
    }

    /// The length [`decode_part`](Self::decode_part) of entries `from..to` grows a
    /// batch's buffer to: for [`Batch::reserve`].
    #[must_use]
    pub fn part_entries(&self, from: usize, to: usize) -> usize {
        to.saturating_sub(from) + SLACK
    }

    /// Decodes the whole adjacency into a raw CSR: `offsets` (`nodes + 1` entries) and
    /// `targets` (`entries`), which the caller allocates (against its memory budget).
    /// Runs in parallel over blocks.
    ///
    /// # Untrusted input
    ///
    /// Every record is checked to end where the index says, but a damaged or hostile
    /// file can still hold records that decode to lists that are not increasing or that
    /// name targets `>= nodes()`. Code that indexes arrays with decoded targets checks
    /// them first (#44).
    ///
    /// # Errors
    ///
    /// [`DecodeError`] for the first corrupt block, in node order.
    ///
    /// # Panics
    ///
    /// If the two slices do not have those lengths, or the adjacency is a
    /// [`window`](Self::window) of some of the nodes.
    pub fn decode_all(&self, offsets: &mut [u64], targets: &mut [u32]) -> Result<(), DecodeError> {
        let index = self.index;
        assert!(
            self.first == 0 && self.end == index.nodes(),
            "decode_all of a window"
        );
        assert_eq!(
            offsets.len() as u64,
            u64::from(index.nodes()) + 1,
            "offsets length"
        );
        assert_eq!(targets.len() as u64, index.entries(), "targets length");
        par::for_each_chunk_mut(offsets, OFFSET_GRAIN, |start, chunk| {
            let mut values = index.entry_offsets().iter_from(start);
            for o in chunk {
                *o = values.next().expect("an entry offset per node");
            }
        });
        self.decode_lists(0..index.nodes(), targets)
    }

    /// Decodes the lists of `nodes` into `targets`, which holds exactly their entries:
    /// one part of a raw copy decoded part by part. Runs in parallel over the blocks the
    /// range meets. The untrusted-input rule of [`decode_all`](Self::decode_all) holds.
    ///
    /// # Errors
    ///
    /// [`DecodeError`] for the first corrupt block, in node order.
    ///
    /// # Panics
    ///
    /// If `nodes` is not a range within [`nodes`](Self::nodes), or `targets` does not
    /// have the length of its lists.
    pub fn decode_lists(&self, nodes: Range<u32>, targets: &mut [u32]) -> Result<(), DecodeError> {
        let index = self.index;
        assert!(
            self.first <= nodes.start && nodes.start <= nodes.end && nodes.end <= self.end,
            "nodes {nodes:?} outside {:?}",
            self.first..self.end
        );
        let at = |v: u32| index.entry_offset(NodeId::new(v)).get();
        let total = to_usize(at(nodes.end) - at(nodes.start));
        assert_eq!(targets.len(), total, "targets length");
        let mut pieces = Vec::with_capacity(index.blocks());
        let mut rest = targets;
        for b in 0..index.blocks() {
            let block = index.block_nodes(b);
            let piece = block.start.max(nodes.start)..block.end.min(nodes.end);
            if piece.is_empty() {
                continue;
            }
            let (out, tail) = rest.split_at_mut(to_usize(at(piece.end) - at(piece.start)));
            pieces.push((piece, out, Ok(())));
            rest = tail;
        }
        par::for_each_chunk_mut(&mut pieces, NonZeroUsize::MIN, |_, chunk| {
            for (nodes, out, result) in chunk.iter_mut() {
                *result = self
                    .decode_into(
                        nodes.clone(),
                        usize::MAX,
                        (usize::MAX, None),
                        out,
                        &mut Ends::default(),
                    )
                    .map(|_| ());
            }
        });
        pieces.into_iter().try_for_each(|p| p.2)
    }
}
