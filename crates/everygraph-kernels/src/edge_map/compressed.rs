// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`Compressed`]: a graph in the compressed adjacency format (DESIGN D4). Its index is
//! in memory. Its data part has one of two backings:
//!
//! - **In memory**: a heap buffer or a memory map. Each batch of lists is decoded in
//!   place.
//! - **Read through a [`ByteSource`]** in large positional reads: the semi-external
//!   regime (DESIGN D11, FINDINGS § B1). The kernel's O(n) state and the index are in
//!   memory; the records are not, and no memory map holds them. Each reader holds a
//!   window of the data part, one aligned buffer that a read fills. A stream whose
//!   `ByteSource` holds all its bytes in memory decodes them in place, as the first
//!   backing does: a window copied from memory costs 1.22–1.65× of in memory, a cost per
//!   node of the window path (r11 G1, exploratory; ADR 0011).
//!
//! Both backings hand out the same lists through the same decode batch
//! ([`DecodeReader`]), so a kernel gives the same bits on either.
//!
//! # The stream
//!
//! Each pass of a kernel costs about one sequential read of the data part. So a kernel
//! that is cheap in memory slows down by the ratio of the read time to its compute time:
//! components on Friendster took 0.34 s in memory and 3.55 s streamed under 8 GB, both
//! on raw arrays (FINDINGS § B1, lab). Iterative kernels such as `PageRank` lose less.
//!
//! - **Scans read ahead.** When a task needs a record outside the window, one read fills
//!   the window from that record, up to the window's size or the task's end. The bytes
//!   the window already holds from there on are moved, not read again, unless the
//!   window grows (it starts small and doubles). So a scan reads about the data part
//!   once: at most 1.05 times it at the smallest window, counted at the source in
//!   `tests/stream.rs`.
//! - **Only active lists.** In a block where at most half the nodes pass the filter,
//!   only the records of the nodes that pass are read, merged where they are less than
//!   16 KiB apart. So a kernel whose active set shrinks (bottom-up BFS, the finish of
//!   components) reads less as it goes (on-demand reads through the offsets: Seraph,
//!   FAST 2024). Reads are whole 4 KiB pages, so this saves bytes only where the active
//!   nodes are sparser than about one per page of records.
//! - **Frontiers and random access** read the records asked for, merged in the same way.
//!
//! Whether reads go through the page cache or around it is the [`ByteSource`]'s: a file
//! opened for buffered or for direct reads (the read modes of
//! [`ReadMode`](everygraph_core::ReadMode), which the engine opens as its plan says). The
//! bits never depend on it. Reads start and end at multiples of 4 KiB of the data part,
//! which starts at a multiple of 4 KiB in a `.eg` file, and the window is aligned, so a
//! direct read needs no copy. The stream counts the bytes it reads
//! ([`Compressed::bytes_read`]). It advises
//! [`AccessHint::Sequential`] before scans and [`AccessHint::Normal`] before frontiers:
//! advice per phase (ADR 0029).

use std::fmt;
use std::ops::Range;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed};

use everygraph_core::{
    AccessHint, AlignedBuf, ByteSource, DEFAULT_SEGMENT_SIZE, Memory, MemoryError, MemoryKind,
    NodeId, Reservation, SEGMENT_ALIGN, SegVec,
};
use everygraph_format::adjacency::{Adjacency, AdjacencyIndex, Batch, FormatError, record_bound};

use super::source::{bad_target, in_range};
use super::{Error, FRONTIER_GRAIN, Settings, Source, block_nodes, ix, one_segment};

const ALIGN: u64 = SEGMENT_ALIGN as u64;

/// Largest window: 8 MiB, the lab's per-worker read (FINDINGS § B1).
const MAX_WINDOW: u64 = DEFAULT_SEGMENT_SIZE;

/// Fewest bytes of records in a task of [`Compressed::settings`] for a stream. A task's
/// first read starts at a 4 KiB boundary, so it may read again up to 4 KiB that the task
/// before it read; at 256 KiB a task, that is less than 2%.
const MIN_TASK: u64 = 256 << 10;

/// Byte gap below which two ranges are advised, or read, as one.
const COALESCE_GAP: u64 = 16 << 10;

/// The last advice given to the data part of a stream.
const NONE: u8 = 0;
const SCAN: u8 = 1;
const BY_NODE: u8 = 2;

/// A reader of one backing used with a source of the other.
const OTHER_BACKING: Error = Error::Invalid("a reader of a compressed source of another backing");

/// A graph in the compressed adjacency format (module documentation).
pub struct Compressed<'a> {
    index: &'a AdjacencyIndex,
    n: u32,
    backing: Backing<'a>,
}

enum Backing<'a> {
    /// The data part in memory, decoded in place.
    Memory {
        adjacency: Adjacency<'a>,
        /// The [`ByteSource`] of the data part, for prefetch advice.
        hints: Option<&'a (dyn ByteSource + Sync)>,
    },
    /// The data part read in windows.
    Stream(Stream<'a>),
}

/// The data part of a [`Compressed`] source read through a [`ByteSource`] in windows.
struct Stream<'a> {
    index: &'a AdjacencyIndex,
    data: &'a (dyn ByteSource + Sync),
    /// Bytes per read ahead, a multiple of 4 KiB.
    window: u64,
    advice: AtomicU8,
    /// Bytes read from `data` so far.
    read: AtomicU64,
}

impl fmt::Debug for Compressed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Compressed");
        d.field("nodes", &self.n);
        match &self.backing {
            Backing::Memory { hints, .. } => d.field("mapped", &hints.is_some()),
            Backing::Stream(s) => d.field("window", &s.window),
        };
        d.finish_non_exhaustive()
    }
}

impl<'a> Compressed<'a> {
    /// Wraps an adjacency whose data part is in memory. Lists are checked as they are
    /// decoded.
    #[must_use]
    pub fn new(adjacency: Adjacency<'a>) -> Self {
        Self::in_memory(adjacency, None)
    }

    /// The adjacency of `index` over the data part held by `source` (a memory map,
    /// typically), which also receives prefetch advice.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] if `source` does not hold its bytes in memory, and
    /// [`Error::Format`] if they are not the data part of `index`.
    pub fn mapped(
        index: &'a AdjacencyIndex,
        source: &'a (dyn ByteSource + Sync),
    ) -> Result<Self, Error> {
        let data = source
            .as_slice()
            .ok_or(Error::Invalid("the data part is not in memory"))?;
        let adjacency = Adjacency::new(index, data).map_err(Error::Format)?;
        Ok(Self::in_memory(adjacency, Some(source)))
    }

    /// The adjacency of `index` whose data part `data` holds, read in windows of
    /// `window` bytes (rounded to a multiple of 4 KiB, between 4 KiB and 8 MiB). A `data`
    /// that holds its bytes in memory is decoded in place, as by
    /// [`mapped`](Self::mapped). Lists are checked as they are decoded.
    ///
    /// # Errors
    ///
    /// [`Error::Format`] if `data` does not have the length of the data part.
    pub fn streamed(
        index: &'a AdjacencyIndex,
        data: &'a (dyn ByteSource + Sync),
        window: usize,
    ) -> Result<Self, Error> {
        if data.len() != index.data_bytes() {
            return Err(Error::Format(FormatError::Length {
                expected: index.data_bytes(),
                actual: data.len(),
            }));
        }
        if data.as_slice().is_some() {
            return Self::mapped(index, data);
        }
        Ok(Self {
            index,
            n: index.nodes(),
            backing: Backing::Stream(Stream {
                index,
                data,
                window: rounded(window),
                advice: AtomicU8::new(NONE),
                read: AtomicU64::new(0),
            }),
        })
    }

    fn in_memory(adjacency: Adjacency<'a>, hints: Option<&'a (dyn ByteSource + Sync)>) -> Self {
        let index = adjacency.index();
        Self {
            index,
            n: index.nodes(),
            backing: Backing::Memory { adjacency, hints },
        }
    }

    /// The bytes a stream has read from its [`ByteSource`] since it was made, counted in
    /// its own read path, so on every platform; 0 for data in memory, which is not read.
    /// The difference across a pass is the bytes of that pass.
    #[must_use]
    pub fn bytes_read(&self) -> u64 {
        match &self.backing {
            Backing::Memory { .. } => 0,
            Backing::Stream(s) => s.read.load(Relaxed),
        }
    }

    /// Settings for this source. A stream runs tasks of about one window of records
    /// (and at least 256 KiB), and every second scan in reverse order
    /// ([`Settings::alternate`]); data in memory runs the default settings.
    #[must_use]
    pub fn settings(&self) -> Settings {
        match &self.backing {
            Backing::Memory { .. } => Settings::default(),
            Backing::Stream(s) => {
                Self::settings_for(self.index.entries(), self.index.data_bytes(), ix(s.window))
            }
        }
    }

    /// The window that gives `readers` readers of a stream at most half of `available`
    /// bytes, between 4 KiB and 8 MiB; the other half is left for their decode batches.
    /// At the 4 KiB floor the readers may need more than half: a planner checks
    /// [`reader_bytes`](Self::reader_bytes) against the budget.
    #[must_use]
    pub fn window_for(available: u64, readers: usize) -> usize {
        let share = available / 2 / (readers.max(1) as u64);
        ix(share.clamp(ALIGN, MAX_WINDOW) / ALIGN * ALIGN)
    }

    /// [`settings`](Self::settings) of a stream, made with `window`, over an adjacency of
    /// `entries` entries and `data_bytes` bytes of records: for a planner, before the
    /// source exists.
    #[must_use]
    pub fn settings_for(entries: u64, data_bytes: u64, window: usize) -> Settings {
        let task = u128::from(rounded(window).max(MIN_TASK));
        let entries = task * u128::from(entries) / u128::from(data_bytes.max(1));
        Settings {
            chunk_entries: u64::try_from(entries).unwrap_or(u64::MAX).max(1),
            alternate: true,
            ..Settings::default()
        }
    }

    /// The most memory one reader of a stream made with `window` reserves, over an
    /// adjacency of `nodes` nodes, `entries` entries, `data_bytes` bytes of records and
    /// a longest list of `longest` entries, with batches of about `batch` entries: its
    /// buffer, the usual window or the longest record, and its decode batch while it
    /// grows from its usual size to the longest list's. A reader of data in memory reserves less: its decode batch only.
    #[must_use]
    pub fn reader_bytes(
        nodes: u32,
        entries: u64,
        data_bytes: u64,
        longest: u32,
        window: usize,
        batch: usize,
    ) -> u64 {
        let lists = ix(block_nodes(nodes).into()).max(FRONTIER_GRAIN);
        // A batch holds no more entries than the graph.
        let most = entries.saturating_add(8);
        let batch = (batch.max(1) as u64).min(most);
        let long = u64::from(longest).max(batch).min(most);
        let targets = |e: u64| (e + 8).saturating_mul(size_of::<u32>() as u64);
        let ends = Batch::bytes_for(0, lists) as u64;
        let decode = 2 * ends + targets(batch) + targets(long);
        let usual = usual(rounded(window), data_bytes, ix(batch)) as u64 + ALIGN;
        let record = record_bound(u64::from(longest)).min(data_bytes) + 3 * ALIGN;
        // One buffer at a time (`Window::shift`).
        usual.max(record) + decode + (lists * size_of::<u32>()) as u64
    }
}

/// The reader of a [`Compressed`] source: its decode batch, and for a stream its read
/// window and the nodes of a piece of a scan that pass its filter.
#[derive(Debug)]
pub struct CompressedReader {
    decode: DecodeReader,
    stream: Option<(Window, SegVec<u32>)>,
}

/// The read window of a stream's reader.
#[derive(Debug)]
struct Window {
    buf: AlignedBuf,
    /// The bytes of the data part that the start of `buf` holds.
    bytes: Range<u64>,
    /// Invariant: `held.bytes()` is the heap of `buf`.
    held: Reservation,
    /// The size `buf` keeps: a window and the records of one batch, so that a batch
    /// needs a larger buffer only when its first list alone does.
    usual: usize,
    /// Where a scan reads ahead to: the end of the records of its task.
    task_end: u64,
}

impl Window {
    /// Makes `buf` at least `len` bytes, and returns how many bytes at its start are
    /// `buf[keep]`, moved there. A larger buffer is twice the old one, up to `usual`, or
    /// `len` if that is more. So a reader that reads a few short lists holds about what
    /// it read, not a window: the number of readers alive at once depends on the
    /// schedule, and their buffers must not make a run's peak depend on it. The old
    /// buffer is freed before the new one is reserved, and keeps nothing: a reader never
    /// holds two buffers, so it holds at most `usual` or the longest record. The kept
    /// bytes are read again, at most one window at each growth.
    fn shift(&mut self, len: usize, keep: Range<usize>) -> Result<usize, Error> {
        self.bytes = 0..0;
        if len <= self.buf.len() {
            let kept = keep.len();
            self.buf.as_mut_slice().copy_within(keep, 0);
            return Ok(kept);
        }
        let want = len.max(self.usual.min(2 * self.buf.len()));
        self.buf = AlignedBuf::default();
        self.held.shrink(self.held.bytes());
        // `AlignedBuf` holds its length and less than `ALIGN` bytes of padding.
        let heap = want as u64 + ALIGN;
        self.held.try_grow(heap)?;
        let pages = self.held.memory().pages().allocator();
        let Ok(buf) = AlignedBuf::try_zeroed_in(want, pages) else {
            self.held.shrink(heap);
            return Err(Error::Memory(MemoryError::AllocationFailed {
                purpose: "edge-map stream window",
                bytes: heap,
            }));
        };
        self.buf = buf;
        Ok(0)
    }

    /// The bytes of the data part `range`, if the window holds them.
    fn get(&self, range: Range<u64>) -> Option<&[u8]> {
        let at = |x: u64| usize::try_from(x.checked_sub(self.bytes.start)?).ok();
        self.buf.as_slice().get(at(range.start)?..at(range.end)?)
    }

    /// Frees a buffer that grew beyond its usual size.
    fn release(&mut self) {
        if self.buf.len() > self.usual {
            self.buf = AlignedBuf::default();
            self.bytes = 0..0;
            self.held.shrink(self.held.bytes());
        }
    }
}

impl Stream<'_> {
    /// The offset in the data part of the record of `v`, for `v` in `0..=nodes`.
    fn byte_at(&self, v: u32) -> u64 {
        self.index.data_range(v..v).start
    }

    fn advise(&self, phase: u8, hint: AccessHint) {
        if self.advice.swap(phase, Relaxed) != phase {
            self.data.advise(0..self.data.len(), hint);
        }
    }

    /// A reader's window, for batches of about `batch` entries and calls of at most
    /// `lists` lists.
    fn window(
        &self,
        memory: &Memory,
        batch: usize,
        lists: usize,
    ) -> Result<(Window, SegVec<u32>), Error> {
        let mut active = SegVec::new(memory, "edge-map stream nodes");
        active.try_reserve(lists)?;
        let window = Window {
            buf: AlignedBuf::default(),
            bytes: 0..0,
            held: Reservation::empty(memory, "edge-map stream window", MemoryKind::Anonymous),
            usual: usual(self.window, self.index.data_bytes(), batch),
            task_end: 0,
        };
        Ok((window, active))
    }

    /// The window, or a buffer for the whole record when it is longer (one at a time,
    /// `Window::shift`), and the decode batch of a part.
    fn list_bytes(&self, entries: u64, part: u64, batch: usize) -> u64 {
        let usual = usual(self.window, self.index.data_bytes(), batch) as u64 + ALIGN;
        let record = (record_bound(entries) + 1).min(self.index.data_bytes()) + 3 * ALIGN;
        usual
            .max(record)
            .saturating_add(DecodeReader::batch_bytes(part))
    }

    /// The end of the batch that starts at `at`, as [`Adjacency::decode_nodes`] cuts
    /// it: the first list, then lists while they fit in `max` entries, up to `end`.
    fn batch_end(&self, at: u32, end: u32, max: usize) -> u32 {
        let (mut stop, mut entries) = (at, 0_u64);
        for d in self.index.degrees(at..end) {
            entries += u64::from(d);
            if stop > at && entries > max as u64 {
                break;
            }
            stop += 1;
        }
        stop
    }

    /// Where a read of the records of `nodes[..i]` should end: the end of the records of
    /// `nodes[i - 1]` (`end`), extended over the runs of consecutive nodes that follow
    /// while each starts less than [`COALESCE_GAP`] bytes after the last, up to `cap`.
    fn run_end(&self, nodes: &[u32], mut i: usize, mut end: u64, cap: u64) -> u64 {
        while i < nodes.len() && end < cap && nodes[i] > nodes[i - 1] {
            if self.byte_at(nodes[i]) > end + COALESCE_GAP {
                break;
            }
            let mut e = i + 1;
            while e < nodes.len() && nodes[e] == nodes[e - 1] + 1 {
                e += 1;
            }
            end = self.byte_at(nodes[e - 1] + 1);
            i = e;
        }
        end
    }

    /// Makes the window hold `need`. On a miss, the window becomes `need.start` (rounded
    /// down to 4 KiB) to at least `need.end` and at most one window, or to `limit(cap)`
    /// if that is less, where `cap` is the end of one window. The bytes it already holds
    /// from there on are moved, not read again, unless the window grows.
    fn fill(
        &self,
        w: &mut Window,
        need: Range<u64>,
        limit: impl FnOnce(u64) -> u64,
    ) -> Result<(), Error> {
        if need.is_empty() || (w.bytes.start <= need.start && need.end <= w.bytes.end) {
            return Ok(());
        }
        let start = need.start / ALIGN * ALIGN;
        let cap = start.saturating_add(self.window);
        let end = limit(cap).min(cap).max(need.end);
        let end = end
            .checked_next_multiple_of(ALIGN)
            .unwrap_or(u64::MAX)
            .min(self.data.len());
        let len = ix(end - start);
        let held = w.bytes.clone();
        // On a miss `need.end` is past `held.end`, so `held.end` is not the end of the
        // data part and is a multiple of 4 KiB.
        let keep = if held.contains(&start) {
            ix(start - held.start)..ix(held.end - held.start)
        } else {
            0..0
        };
        let kept = w.shift(len, keep)?;
        let read = &mut w.buf.as_mut_slice()[kept..len];
        self.data.read_at(start + kept as u64, read)?;
        self.read.fetch_add(read.len() as u64, Relaxed);
        w.bytes = start..end;
        Ok(())
    }

    /// The adjacency of the lists of `nodes` over the records the window holds.
    fn records<'w>(&'w self, w: &'w Window, nodes: Range<u32>) -> Result<Adjacency<'w>, Error> {
        let bytes = self.index.data_range(nodes.clone());
        let records = if bytes.is_empty() {
            Some(&[][..])
        } else {
            w.get(bytes)
        };
        let records = records.ok_or(Error::Invalid("records outside the read window"))?;
        Adjacency::window(self.index, nodes, records).map_err(Error::Format)
    }

    /// Calls `f` for each node of `nodes` with its list, in order. Runs of consecutive
    /// nodes are decoded together, a batch at a time. A scan reads ahead (`ahead`) to the
    /// end of its task; other reads end with the nodes they serve. With `prefix`, only
    /// the first `prefix` entries of each list are decoded.
    fn read(
        &self,
        d: &mut DecodeReader,
        w: &mut Window,
        nodes: &[u32],
        ahead: bool,
        prefix: Option<usize>,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) -> Result<(), Error> {
        let mut i = 0;
        while i < nodes.len() {
            let mut e = i + 1;
            while e < nodes.len() && nodes[e] == nodes[e - 1] + 1 {
                e += 1;
            }
            let end = nodes[e - 1] + 1;
            let mut at = nodes[i];
            while at < end {
                let stop = self.batch_end(at, end, d.max_entries());
                let need = self.index.data_range(at..stop);
                let task_end = w.task_end;
                self.fill(w, need, |cap| {
                    if ahead {
                        task_end
                    } else {
                        self.run_end(nodes, e, self.byte_at(end), cap)
                    }
                })?;
                let records = self.records(w, at..stop)?;
                at = match prefix {
                    None => d.decode(&records, at..stop)?,
                    Some(len) => d.decode_some(&records, at..stop, len, &mut |_| true)?,
                };
                d.hand_out_some(self.index, |_| true, &mut f);
            }
            i = e;
        }
        Ok(())
    }

    /// As [`Source::scan_prefixes`], with whole lists for a `prefix` of `None`: the
    /// nodes of each piece of `nodes` that pass `filter` are read (their list buffered in
    /// `active`), ahead to the task's end where at least half of them pass.
    fn scan(
        &self,
        d: &mut DecodeReader,
        (w, active): &mut (Window, SegVec<u32>),
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        prefix: Option<usize>,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) -> Result<(), Error> {
        let piece = u32::try_from(d.lists().max(1)).unwrap_or(u32::MAX);
        let mut at = nodes.start;
        while at < nodes.end {
            let stop = at.saturating_add(piece).min(nodes.end);
            active.clear();
            for v in (at..stop).filter(|&v| filter(v)) {
                active.try_push(v)?;
            }
            let list = one_segment(active)?;
            let dense = 2 * list.len() >= ix((stop - at).into());
            self.read(d, w, list, dense, prefix, &mut f)?;
            at = stop;
        }
        Ok(())
    }

    /// The record of `v` in the window.
    fn record<'w>(&'w self, w: &'w mut Window, v: u32) -> Result<Adjacency<'w>, Error> {
        let need = self.index.record_range(NodeId::new(v));
        self.fill(w, need, |_| 0)?;
        self.records(w, v..v + 1)
    }
}

/// The decode batch of a [`CompressedReader`], and the reservation that covers its heap.
#[derive(Debug)]
struct DecodeReader {
    batch: Batch,
    max_entries: usize,
    /// Lists per call at most, the usual size of the batch's list ends.
    lists: usize,
    /// Invariant: `held.bytes() >= batch.heap_bytes()`.
    held: Reservation,
}

impl DecodeReader {
    fn new(memory: &Memory, batch: usize, lists: usize) -> Result<Self, Error> {
        let mut r = Self {
            batch: Batch::default(),
            max_entries: batch,
            lists,
            held: Reservation::empty(memory, "edge-map decode batch", MemoryKind::Anonymous),
        };
        r.make_room(0, lists)?;
        Ok(r)
    }

    /// Decodes from `nodes.start` of `adjacency`, as far as the batch size allows, and
    /// checks what the batch hands out; returns the first node not decoded. A batch that
    /// fails a check is emptied.
    fn decode(&mut self, adjacency: &Adjacency<'_>, nodes: Range<u32>) -> Result<u32, Error> {
        let entries = adjacency.batch_entries(nodes.clone(), self.max_entries);
        self.make_room(entries, nodes.len())?;
        let n = adjacency.index().nodes();
        let checked = adjacency
            .decode_nodes(nodes.clone(), self.max_entries, &mut self.batch)
            .map_err(Error::from)
            .and_then(|end| check(&self.batch, nodes.start, end, n).map(|()| end));
        if checked.is_err() {
            self.batch.clear();
        }
        #[cfg(feature = "frontier-counters")]
        super::counters::decoded(self.batch.targets().len());
        checked
    }

    /// As [`decode`](Self::decode), but only the first `prefix` entries of the lists that
    /// `select` passes ([`Adjacency::decode_prefixes`]).
    fn decode_some(
        &mut self,
        adjacency: &Adjacency<'_>,
        nodes: Range<u32>,
        prefix: usize,
        select: &mut dyn FnMut(u32) -> bool,
    ) -> Result<u32, Error> {
        let entries = adjacency.prefix_entries(nodes.clone(), prefix, self.max_entries);
        self.make_room(entries, nodes.len())?;
        let n = adjacency.index().nodes();
        let checked = adjacency
            .decode_prefixes(
                nodes.clone(),
                prefix,
                select,
                self.max_entries,
                &mut self.batch,
            )
            .map_err(Error::from)
            .and_then(|end| check(&self.batch, nodes.start, end, n).map(|()| end));
        if checked.is_err() {
            self.batch.clear();
        }
        #[cfg(feature = "frontier-counters")]
        super::counters::decoded(self.batch.targets().len());
        checked
    }

    /// Calls `f(v, first_entry, list, degree)` for each list of a batch of
    /// [`decode_some`](Self::decode_some) that `select` passed, or that is empty and
    /// `filter` passes: a list left out is empty in the batch, and an empty list is the
    /// list of a node of degree 0, whatever `filter` says now.
    fn hand_out_some(
        &self,
        index: &AdjacencyIndex,
        filter: impl Fn(u32) -> bool,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) {
        let mut entry = index.entry_offset(NodeId::new(self.batch.first())).get();
        for (i, (v, list)) in self.batch.iter().enumerate() {
            let d = self.batch.degree(i);
            let taken = if d == 0 {
                filter(v.get())
            } else {
                !list.is_empty()
            };
            if taken {
                f(
                    v.get(),
                    entry,
                    list,
                    u32::try_from(d).expect("a degree below 2^32"),
                );
            }
            entry += d as u64;
        }
    }

    /// Entries `from.0..to` of the list of `v` of `adjacency`, given entry `from.0 − 1`
    /// (`from.1`), checked: a prefix for `from.0 == 0`
    /// ([`Adjacency::decode_prefixes`]), else [`Adjacency::decode_part`].
    fn part(
        &mut self,
        adjacency: &Adjacency<'_>,
        v: u32,
        from: (usize, u32),
        to: usize,
    ) -> Result<&[u32], Error> {
        // Both decodes grow the batch to this.
        self.make_room(adjacency.part_entries(from.0, to), 1)?;
        let n = adjacency.index().nodes();
        let decoded = if from.0 == 0 {
            adjacency
                .decode_prefixes(v..v + 1, to, |_| true, to, &mut self.batch)
                .map(|_| ())
        } else {
            adjacency.decode_part(NodeId::new(v), from, to, &mut self.batch)
        };
        let checked = decoded
            .map_err(Error::from)
            .and_then(|()| check(&self.batch, v, v + 1, n));
        if checked.is_err() {
            self.batch.clear();
        }
        #[cfg(feature = "frontier-counters")]
        super::counters::decoded(self.batch.targets().len());
        checked.map(|()| self.batch.list(0))
    }

    /// Calls `f` for each list of the batch, with its node and first entry.
    fn hand_out(&self, index: &AdjacencyIndex, mut f: impl FnMut(u32, u64, &[u32])) {
        let mut entry = index.entry_offset(NodeId::new(self.batch.first())).get();
        for (v, list) in self.batch.iter() {
            f(v.get(), entry, list);
            entry += list.len() as u64;
        }
    }

    /// The most a reader's batch holds for one list, or part of a list, of `entries`
    /// entries: its targets with the decoders' slack, and the ends of one list. A batch
    /// that grows gives its old buffers back first (`make_room`).
    fn batch_bytes(entries: u64) -> u64 {
        const SLACK: u64 = 3;
        let entries = usize::try_from(entries.saturating_add(SLACK)).unwrap_or(usize::MAX);
        u64::try_from(Batch::bytes_for(entries, 1)).unwrap_or(u64::MAX)
    }

    /// Entries per batch, about.
    fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// Lists per call at most.
    fn lists(&self) -> usize {
        self.lists
    }

    /// The only list of the batch, after a decode of one node.
    fn only(&self) -> &[u32] {
        self.batch.list(0)
    }

    /// Makes room in the batch for `entries` entries in `lists` lists, reserved first.
    fn make_room(&mut self, entries: usize, lists: usize) -> Result<(), Error> {
        let (have_entries, have_lists) = self.batch.capacity();
        if entries <= have_entries && lists <= have_lists {
            return Ok(());
        }
        // A decode overwrites the batch, so the old buffers go first: a reader never
        // holds two grown batches at once.
        self.batch.shrink_to(0, 0);
        self.held.shrink(self.held.bytes());
        self.held
            .try_grow(Batch::bytes_for(entries, lists) as u64)?;
        self.batch.reserve(entries, lists);
        let held = self.batch.heap_bytes() as u64;
        if let Err(e) = self.held.try_resize(held) {
            self.batch.shrink_to(0, 0);
            self.held.shrink(self.held.bytes());
            return Err(e.into());
        }
        Ok(())
    }

    /// Frees a batch that grew beyond its usual size, and makes room as a new reader
    /// does. It is freed, not shrunk: a shrinking reallocation may hold the old and the
    /// new buffer at once, and only the old one is reserved.
    fn release(&mut self) {
        let usual = self.max_entries.saturating_add(8);
        let (entries, lists) = self.batch.capacity();
        if entries > usual || lists > self.lists {
            self.batch.shrink_to(0, 0);
            self.held.shrink(self.held.bytes());
            // Refused, the batch stays empty, and the next decode reserves its room.
            let _ = self.make_room(0, self.lists);
        }
    }
}

/// Checks that `batch` holds the lists of `first..end`, that together they are exactly
/// `batch.targets()`, and that those name only nodes below `n`.
fn check(batch: &Batch, first: u32, end: u32, n: u32) -> Result<(), Error> {
    let lists = batch.len();
    let targets = batch.targets().as_ptr_range();
    let shape = batch.first() == first
        && lists == ix((end - first).into())
        && lists > 0
        && batch.list(0).as_ptr_range().start == targets.start
        && batch.list(lists - 1).as_ptr_range().end == targets.end;
    if !shape {
        return Err(Error::Invalid(
            "a decoded batch does not hold the lists asked for",
        ));
    }
    if !in_range(batch.targets(), n) {
        return Err(bad_target(first, (0..lists).map(|i| batch.list(i)), n));
    }
    Ok(())
}

/// Passes [`AccessHint::WillNeed`] to `source` for the byte ranges of `nodes`, merged
/// where one starts less than [`COALESCE_GAP`] after the last; a range before the last
/// starts a run of its own, so that no range of a frontier in any order is lost.
fn advise_runs(source: &dyn ByteSource, nodes: &[u32], range: impl Fn(u32) -> Range<u64>) {
    let mut run: Option<Range<u64>> = None;
    for &v in nodes {
        let r = range(v);
        if r.is_empty() {
            continue;
        }
        run = match run {
            Some(cur) if (cur.start..=cur.end + COALESCE_GAP).contains(&r.start) => {
                Some(cur.start..r.end.max(cur.end))
            }
            Some(cur) => {
                source.advise(cur, AccessHint::WillNeed);
                Some(r)
            }
            None => Some(r),
        };
    }
    if let Some(cur) = run {
        source.advise(cur, AccessHint::WillNeed);
    }
}

/// `window` as a stream uses it: between 4 KiB and 8 MiB, a multiple of 4 KiB.
fn rounded(window: usize) -> u64 {
    (window as u64)
        .clamp(ALIGN, MAX_WINDOW)
        .next_multiple_of(ALIGN)
}

/// The buffer a reader keeps for batches of about `batch` entries: one window and the
/// records of one batch (at most `⌈e/4⌉ + 4e` bytes for `e` entries, and one more control
/// byte for each list, and no more than the `data_bytes` of the data part), across 4 KiB
/// boundaries on both sides.
fn usual(window: u64, data_bytes: u64, batch: usize) -> usize {
    let entries = batch as u64;
    let records = record_bound(entries)
        .saturating_add(entries)
        .min(data_bytes);
    let bytes = window.saturating_add(records).saturating_add(2 * ALIGN);
    let bytes = bytes.checked_next_multiple_of(ALIGN).unwrap_or(u64::MAX);
    usize::try_from(bytes).unwrap_or(usize::MAX)
}

impl super::source::sealed::Sealed for Compressed<'_> {}

// SAFETY: every list handed out comes from the reader's decode batch after `check`
// accepted it in the same call (`DecodeReader::decode`, `decode_some` or `part`): the
// batch holds the lists asked for, they lie inside `batch.targets()`, and every target
// there is below `n`. The index is borrowed, so `n` does not change. `scan` and
// `scan_prefixes` call `filter` and `f` only with nodes of `nodes`; `lists` hands out
// runs of consecutive elements of `nodes`; `list` and `list_part` decode only `v`, and
// the index refuses a `v` that is not a node.
unsafe impl Source for Compressed<'_> {
    type Reader = CompressedReader;

    fn nodes(&self) -> u32 {
        self.n
    }

    fn entries(&self) -> u64 {
        self.index.entries()
    }

    fn entry_offset(&self, v: u32) -> u64 {
        self.index.entry_offset(NodeId::new(v)).get()
    }

    fn degree(&self, v: u32) -> u32 {
        self.index.degree(NodeId::new(v))
    }

    #[inline]
    fn degrees(&self, nodes: Range<u32>, mut f: impl FnMut(u32, u32)) {
        for (v, d) in nodes.clone().zip(self.index.degrees(nodes)) {
            f(v, d);
        }
    }

    fn list_bytes(&self, entries: u64, part: u64, batch: usize) -> u64 {
        match &self.backing {
            Backing::Memory { .. } => DecodeReader::batch_bytes(part),
            Backing::Stream(s) => s.list_bytes(entries, part, batch),
        }
    }

    fn reader(
        &self,
        memory: &Memory,
        batch: usize,
        lists: usize,
    ) -> Result<CompressedReader, Error> {
        Ok(CompressedReader {
            decode: DecodeReader::new(memory, batch, lists)?,
            stream: match &self.backing {
                Backing::Memory { .. } => None,
                Backing::Stream(s) => Some(s.window(memory, batch, lists)?),
            },
        })
    }

    fn begin_task(&self, r: &mut CompressedReader, nodes: Range<u32>) {
        if let (Backing::Stream(s), Some((w, _))) = (&self.backing, &mut r.stream) {
            s.advise(SCAN, AccessHint::Sequential);
            w.task_end = s.byte_at(nodes.end);
        }
    }

    #[inline]
    fn scan(
        &self,
        r: &mut CompressedReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        match &self.backing {
            // A block where every node passes (a full scan) decodes its lists whole,
            // without a selection per node.
            Backing::Memory { adjacency, .. } if nodes.clone().all(&filter) => {
                let mut at = nodes.start;
                while at < nodes.end {
                    at = r.decode.decode(adjacency, at..nodes.end)?;
                    r.decode.hand_out(self.index, &mut f);
                }
                Ok(())
            }
            Backing::Memory { .. } => {
                self.scan_prefixes(r, nodes, filter, usize::MAX, |v, entry, list, _| {
                    f(v, entry, list);
                })
            }
            Backing::Stream(s) => {
                let w = r.stream.as_mut().ok_or(OTHER_BACKING)?;
                s.scan(
                    &mut r.decode,
                    w,
                    nodes,
                    filter,
                    None,
                    |v, entry, list, _| {
                        f(v, entry, list);
                    },
                )
            }
        }
    }

    fn scan_prefixes(
        &self,
        r: &mut CompressedReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        len: usize,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) -> Result<(), Error> {
        let d = &mut r.decode;
        match (&self.backing, &mut r.stream) {
            (Backing::Memory { adjacency, .. }, _) => {
                if !nodes.clone().any(&filter) {
                    return Ok(());
                }
                let mut at = nodes.start;
                while at < nodes.end {
                    at = d.decode_some(adjacency, at..nodes.end, len.max(1), &mut |v| filter(v))?;
                    d.hand_out_some(self.index, &filter, &mut f);
                }
                Ok(())
            }
            (Backing::Stream(s), Some(w)) => s.scan(d, w, nodes, filter, Some(len.max(1)), f),
            (Backing::Stream(_), None) => Err(OTHER_BACKING),
        }
    }

    fn lists(
        &self,
        r: &mut CompressedReader,
        nodes: &[u32],
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        let d = &mut r.decode;
        match (&self.backing, &mut r.stream) {
            (Backing::Memory { adjacency, .. }, _) => {
                let mut i = 0;
                while i < nodes.len() {
                    // A run of consecutive nodes is one decode.
                    let start = nodes[i];
                    let mut end = i + 1;
                    while end < nodes.len() && nodes[end] == nodes[end - 1] + 1 {
                        end += 1;
                    }
                    let stop = d.decode(adjacency, start..nodes[end - 1] + 1)?;
                    d.hand_out(self.index, &mut f);
                    i += ix(u64::from(stop - start));
                }
                Ok(())
            }
            (Backing::Stream(s), Some((w, _))) => {
                s.advise(BY_NODE, AccessHint::Normal);
                s.read(d, w, nodes, false, None, |v, e, l, _| f(v, e, l))
            }
            (Backing::Stream(_), None) => Err(OTHER_BACKING),
        }
    }

    fn list<'r>(&'r self, r: &'r mut CompressedReader, v: u32) -> Result<(u64, &'r [u32]), Error> {
        let d = &mut r.decode;
        match (&self.backing, &mut r.stream) {
            (Backing::Memory { adjacency, .. }, _) => {
                d.decode(adjacency, v..v + 1)?;
            }
            (Backing::Stream(s), Some((w, _))) => {
                assert!(v < self.n, "node {v} outside the graph");
                d.decode(&s.record(w, v)?, v..v + 1)?;
            }
            (Backing::Stream(_), None) => return Err(OTHER_BACKING),
        }
        Ok((self.entry_offset(v), d.only()))
    }

    fn list_part<'r>(
        &'r self,
        r: &'r mut CompressedReader,
        v: u32,
        from: (usize, u32),
        to: usize,
    ) -> Result<&'r [u32], Error> {
        let d = &mut r.decode;
        match (&self.backing, &mut r.stream) {
            (Backing::Memory { adjacency, .. }, _) => d.part(adjacency, v, from, to),
            (Backing::Stream(s), Some((w, _))) => {
                assert!(v < self.n, "node {v} outside the graph");
                d.part(&s.record(w, v)?, v, from, to)
            }
            (Backing::Stream(_), None) => Err(OTHER_BACKING),
        }
    }

    fn prefetch(&self, nodes: &[u32]) {
        let index = self.index;
        let source = match &self.backing {
            Backing::Memory { hints, .. } => *hints,
            Backing::Stream(s) => Some(s.data),
        };
        if let Some(source) = source {
            advise_runs(source, nodes, |v| index.record_range(NodeId::new(v)));
        }
    }

    fn idle(&self, r: &mut CompressedReader) {
        r.decode.release();
        if let Some((w, _)) = &mut r.stream {
            w.release();
        }
    }
}
