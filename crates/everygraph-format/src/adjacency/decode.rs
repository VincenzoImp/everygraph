// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Decoding: a run of consecutive records, and the batch that holds the lists decoded.

use std::alloc::Allocator;
use std::ops::Range;

use everygraph_core::{NodeId, Pages, Reservation, widen};

#[cfg(doc)]
use super::Adjacency;
use super::ef::EliasFano;
use super::svb::Corrupt;
use super::{DecodeError, ListError};

/// A run of consecutive lists to decode.
pub(super) struct Job<'a, 'f> {
    pub(super) data: &'a [u8],
    /// Offset in the data part of `data[0]`.
    pub(super) base: u64,
    /// Entry offsets.
    pub(super) entries: &'a EliasFano,
    /// Byte offsets.
    pub(super) bytes: &'a EliasFano,
    pub(super) nodes: Range<u32>,
    /// Stop before a list that would take the output past this many entries, unless it
    /// is the first.
    pub(super) limit: usize,
    /// Entries decoded of each list, at most: its prefix.
    pub(super) prefix: usize,
    /// Whether to decode the record of a node; `None`: every record.
    pub(super) select: Option<&'f mut dyn FnMut(u32) -> bool>,
}

/// Where a [`run`] stopped.
pub(super) struct Done {
    /// The first node not decoded.
    pub(super) node: u32,
    /// Entries written.
    pub(super) entries: usize,
}

/// Where each list of a run ends: in the output (`entries`, relative to the run's first
/// entry) and in the data (`bytes`, from the start of the job's data); and, when not every
/// list is decoded whole, the degree of each (`degrees`). Reused from run to run.
#[derive(Clone, Debug)]
pub(super) struct Ends {
    pub(super) entries: Vec<usize, Blocks>,
    pub(super) bytes: Vec<usize, Blocks>,
    pub(super) degrees: Vec<usize, Blocks>,
}

/// Where the buffers of a [`Batch`] come from.
pub(super) type Blocks = &'static (dyn Allocator + Sync);

impl Default for Ends {
    fn default() -> Self {
        Self::new_in(Pages::HEAP.allocator())
    }
}

impl Ends {
    fn new_in(blocks: Blocks) -> Self {
        Self {
            entries: Vec::new_in(blocks),
            bytes: Vec::new_in(blocks),
            degrees: Vec::new_in(blocks),
        }
    }

    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.bytes.clear();
        self.degrees.clear();
    }
}

/// Decodes the lists of `job.nodes` one after the other into `out`, until the next one
/// would not fit in `job.limit` entries (the first list always does; `out` has room for
/// what can be written), and leaves where each list ends in `ends`. Of each list only the
/// first `job.prefix` entries are decoded, and none of the lists that `job.select`
/// leaves out; a record decoded in full is checked, a prefix is not.
///
/// Two passes: where every list ends, in entries and in bytes, from the two Elias–Fano
/// sequences; then the records, each checked to end exactly where the index says
/// (`docs/spec/eg-adjacency.md` § 5), so that a damaged byte is an error at its own
/// node and every API agrees on the same bytes. Keeping the Elias–Fano iteration out of
/// the decode loop leaves that loop its registers (lj scan, one thread, exploratory,
/// binaries alternated, not recorded: 1.13 → 1.27 G entries/s). Checking every record, not
/// only the batch's end, costs the second sequence: lj 1.28 → 1.10 and orkut 2.37 →
/// 2.17 G entries/s (exploratory, interleaved; `lab/m2-03-codec/results/record-check.jsonl`).
#[inline(always)]
pub(super) fn run(
    kernel: impl Fn(&[u8], u32, usize, usize, &mut [u32]) -> Result<usize, Corrupt>,
    job: Job<'_, '_>,
    out: &mut [u32],
    ends: &mut Ends,
) -> Result<Done, DecodeError> {
    let Job {
        data,
        base: data_base,
        entries,
        bytes,
        nodes,
        limit,
        prefix,
        mut select,
    } = job;
    ends.clear();
    let whole = prefix == usize::MAX && select.is_none();
    let first = to_usize(u64::from(nodes.start));
    let count = nodes.len();
    // Each sequence in a loop of its own, which keeps each loop in registers: the entry
    // ends up to the budget (the first list always), then as many byte ends. Value
    // `first` of each is where the run starts.
    let (mut prev, mut end, mut started) = (0, 0, false);
    entries.scan_from(first, |x| {
        if !started {
            (prev, started) = (x, true);
            return true;
        }
        let lists = ends.entries.len();
        if lists == count {
            return false;
        }
        let v = nodes.start + u32::try_from(lists).expect("at most one list per node");
        let degree = to_usize(x - prev);
        let wanted = select.as_mut().is_none_or(|f| f(v));
        let next = end + if wanted { degree.min(prefix) } else { 0 };
        if lists > 0 && next > limit {
            return false;
        }
        (prev, end) = (x, next);
        ends.entries.push(end);
        if !whole {
            ends.degrees.push(degree);
        }
        true
    });
    let lists = ends.entries.len();
    let (mut at, mut started) = (0, false);
    bytes.scan_from(first, |x| {
        if !started {
            (at, started) = (to_usize(x - data_base), true);
            return true;
        }
        if ends.bytes.len() == lists {
            return false;
        }
        ends.bytes.push(to_usize(x - data_base));
        true
    });
    let stop = nodes.start + u32::try_from(lists).expect("at most one list per node");
    let mut s = 0;
    let lists = ends.entries.iter().zip(&ends.bytes);
    // Decodes the first `end - s` of the `total` entries of the list of `v`.
    let mut record = |v: u32, at: usize, s: usize, end: usize, total: usize, record_end| {
        let corrupt = |_| DecodeError {
            first: v,
            end: v + 1,
        };
        let rec = data.get(at..).ok_or(Corrupt).map_err(corrupt)?;
        let used = kernel(rec, v, total, end - s, &mut out[s..]).map_err(corrupt)?;
        if end - s == total && at + used != record_end {
            return Err(corrupt(Corrupt));
        }
        Ok(())
    };
    if whole {
        for (v, (&end, &record_end)) in (nodes.start..).zip(lists) {
            if end > s {
                record(v, at, s, end, end - s, record_end)?;
                s = end;
            }
            at = record_end;
        }
    } else {
        // A list left out has `end == s`.
        for ((v, (&end, &record_end)), &total) in (nodes.start..).zip(lists).zip(&ends.degrees) {
            if end > s {
                record(v, at, s, end, total, record_end)?;
                s = end;
            }
            at = record_end;
        }
    }
    Ok(Done {
        node: stop,
        entries: s,
    })
}

pub(super) fn to_usize(x: u64) -> usize {
    usize::try_from(x).expect("an offset inside data held in memory")
}

/// Grows `buf` to at least `len` elements; never shrinks it, so a reused buffer is not
/// written twice.
pub(super) fn grow(buf: &mut Vec<u32, Blocks>, len: usize) {
    if buf.len() < len {
        buf.resize(len, 0);
    }
}

/// [`grow`] within `held`, which holds the capacity of `buf`. The old buffer is freed
/// before the new one is allocated, so the two are never live together: its contents
/// are decoded again. On an error `buf` is empty and `held` holds nothing.
pub(super) fn grow_held(
    buf: &mut Vec<u32>,
    len: usize,
    held: &mut Reservation,
) -> Result<(), ListError> {
    if buf.len() >= len {
        return Ok(());
    }
    *buf = Vec::new();
    let bytes = widen(len).saturating_mul(widen(size_of::<u32>()));
    let grown = held
        .try_resize(bytes)
        .map_err(ListError::Budget)
        .and_then(|()| {
            buf.try_reserve_exact(len)
                .map_err(|_| ListError::OutOfMemory { bytes })
        });
    if let Err(e) = grown {
        held.shrink(held.bytes());
        return Err(e);
    }
    buf.resize(len, 0);
    Ok(())
}

/// Entries the SIMD decoders may write past the last list: their last group needs no
/// scalar loop.
pub(super) const SLACK: usize = 3;

/// Decoded lists of consecutive nodes: the caller's reusable buffer for
/// [`Adjacency::decode_nodes`].
///
/// A batch grows as it decodes. A caller that counts its memory sizes it first:
/// [`Adjacency::batch_entries`] says how many entries a call may need, [`reserve`](Self::reserve)
/// makes room for them, and the call then does not allocate.
#[derive(Clone, Debug)]
pub struct Batch {
    pub(super) first: u32,
    pub(super) entries: usize,
    /// At least `entries + SLACK`.
    pub(super) targets: Vec<u32, Blocks>,
    pub(super) ends: Ends,
}

impl Default for Batch {
    fn default() -> Self {
        Self::new_in(Pages::HEAP)
    }
}

impl Batch {
    /// An empty batch whose buffers come from `pages`: a caller that counts its memory
    /// in a budget gives the budget's pages, so that a large buffer goes back to the
    /// system when the batch is dropped.
    #[must_use]
    pub fn new_in(pages: Pages) -> Self {
        Self {
            first: 0,
            entries: 0,
            targets: Vec::new_in(pages.allocator()),
            ends: Ends::new_in(pages.allocator()),
        }
    }

    /// The most [`Adjacency::batch_entries`] gives for lists of `entries` entries in all:
    /// what a caller that has no adjacency yet counts for them.
    #[must_use]
    pub const fn entries_for(entries: usize) -> usize {
        entries.saturating_add(SLACK)
    }

    /// Heap bytes a batch holds after [`reserve`](Self::reserve) of `entries` and
    /// `lists` from empty.
    #[must_use]
    pub const fn bytes_for(entries: usize, lists: usize) -> usize {
        entries * size_of::<u32>() + lists * 3 * size_of::<usize>()
    }

    /// Entries and lists the batch has room for without allocating.
    #[must_use]
    pub fn capacity(&self) -> (usize, usize) {
        let ends = &self.ends;
        let lists = ends.entries.capacity().min(ends.bytes.capacity());
        (self.targets.capacity(), lists.min(ends.degrees.capacity()))
    }

    /// Heap bytes the batch holds.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        let ends = &self.ends;
        let lists = ends.entries.capacity() + ends.bytes.capacity() + ends.degrees.capacity();
        self.targets.capacity() * size_of::<u32>() + lists * size_of::<usize>()
    }

    /// Makes room, without spare capacity, for a decode of `entries` entries (the value
    /// of [`Adjacency::batch_entries`]) into at most `lists` lists, so that the decode
    /// does not allocate.
    pub fn reserve(&mut self, entries: usize, lists: usize) {
        self.targets
            .reserve_exact(entries.saturating_sub(self.targets.len()));
        let ends = &mut self.ends;
        for ends in [&mut ends.entries, &mut ends.bytes, &mut ends.degrees] {
            ends.reserve_exact(lists.saturating_sub(ends.len()));
        }
    }

    /// Empties the batch and frees memory beyond `entries` entries and `lists` lists.
    pub fn shrink_to(&mut self, entries: usize, lists: usize) {
        self.clear();
        self.targets.truncate(entries);
        self.targets.shrink_to(entries);
        self.ends.entries.shrink_to(lists);
        self.ends.bytes.shrink_to(lists);
        self.ends.degrees.shrink_to(lists);
    }

    /// Empties the batch: no lists. The memory is kept.
    pub fn clear(&mut self) {
        self.entries = 0;
        self.ends.clear();
    }

    /// The first node decoded.
    #[must_use]
    pub fn first(&self) -> u32 {
        self.first
    }

    /// Number of lists.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ends.entries.len()
    }

    /// Whether there are no lists.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ends.entries.is_empty()
    }

    /// List `i` of the batch, that of node `first() + i`.
    ///
    /// # Panics
    ///
    /// If `i` is not below [`len`](Self::len).
    #[must_use]
    pub fn list(&self, i: usize) -> &[u32] {
        let ends = &self.ends.entries;
        let start = if i == 0 { 0 } else { ends[i - 1] };
        &self.targets[start..ends[i]]
    }

    /// The degree of the node of list `i`: the length of the list, or more if the batch
    /// holds a prefix of it or left it out ([`Adjacency::decode_prefixes`]).
    ///
    /// # Panics
    ///
    /// If `i` is not below [`len`](Self::len).
    #[must_use]
    pub fn degree(&self, i: usize) -> usize {
        match self.ends.degrees.get(i) {
            Some(&d) => d,
            None => self.list(i).len(),
        }
    }

    /// All entries, list after list.
    #[must_use]
    pub fn targets(&self) -> &[u32] {
        &self.targets[..self.entries]
    }

    /// The lists with their nodes.
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &[u32])> + '_ {
        (self.first..)
            .zip(0..self.len())
            .map(|(v, i)| (NodeId::new(v), self.list(i)))
    }
}
