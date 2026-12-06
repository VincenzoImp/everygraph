// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The in-adjacency of a directed graph (DESIGN D6, ADR 0006): the transpose of the
//! out-adjacency, stored as `adjacency.in.*` beside it and derived from it alone.
//!
//! It is built by the passes of the out-adjacency (module `lists`) with other items:
//! for each entry `(u, v)` of the out-adjacency, the item `(v, u)`, once per stored
//! event. Blocks of out-lists are decoded in parallel; the counting sort into buckets of
//! target nodes is stable and each list is sorted when its bucket is finished, so the
//! bytes do not depend on the thread count or the budget, and the buckets that do not
//! fit the budget spill as the out-adjacency's do. A pair's events become as many items,
//! so the in-adjacency has a `.events` section exactly when the out-adjacency has one,
//! with the same `events` and, entry by entry, the multiplicity of the reversed pair
//! (`docs/spec/eg-adjacency.md` § 3.1, § 5).
//!
//! The columns stored beside the out-adjacency are stored beside the in-adjacency too,
//! each in its order (`docs/spec/eg-columns.md` § 6): each item carries the values the
//! out-adjacency stores for the event it reverses ([`Copied`]), which are copied, not
//! computed again.
//!
//! [`add_in_adjacency`] adds it to a graph file built without it; [`build`](super::build)
//! makes it for every directed graph unless told not to.

use std::num::NonZeroUsize;
use std::ops::Range;
use std::sync::{Condvar, Mutex, PoisonError};

use everygraph_core::{ByteSink, ByteSource, Memory, MemoryKind, NodeId, Reservation, Rounding};
use everygraph_format::adjacency::{
    Adjacency, AdjacencyEvents, AdjacencyIndex, Batch, FormatError, InLists, InListsCounter,
};
use everygraph_format::columns::{ColumnLayout, SectionNames};
use everygraph_format::container::{Container, ContainerError, Entry, Writer};

use super::columns::{Copied, Item, Out, outputs_of};
use super::lists::{Context, Names, fill_lists, fixed_bytes, write_lists};
use super::rows::{BlockCounts, Items};
use super::{
    BuildError, Duplicates, GraphOptions, IN_DATA, IN_EVENTS, IN_INDEX, IN_STATS, OUT_DATA,
    OUT_EVENTS, OUT_INDEX, PROVENANCE, Phase, Progress, SelfLoops, TUNING, Tuning, buffer,
    read_section, widen,
};
use crate::ids::Scratch;

/// The section names of the in-adjacency.
pub(super) const IN: Names = Names {
    adjacency: "adjacency.in",
    data: IN_DATA,
    index: IN_INDEX,
    events: IN_EVENTS,
    stats: IN_STATS,
};

/// What the transposition wrote.
#[derive(Clone, Copy, Debug)]
pub(super) struct Transposed {
    /// Bytes written to spill files.
    pub(super) spilled_bytes: u64,
    /// Whether every bucket was held in memory.
    pub(super) in_memory: bool,
    /// Buckets of target nodes.
    pub(super) buckets: usize,
}

/// Rows of a column read at a time.
const PIECE_ROWS: usize = 512;

/// Lists decoded at a time, at most: a batch holds where each one ends.
const DECODE_LISTS: u32 = 1 << 12;

/// Bytes the transposition holds for one block of out-lists in flight. It reads them one
/// block of the index at a time: `entries` entries and `lists` lists at most, whose
/// records take `read` bytes when the data section is not in memory, and each of
/// `columns` columns through a piece. Returns the bytes in all, and those in buffers
/// with pages of their own, which go back to the system when the reads end.
pub(super) fn block_bytes(
    entries: u64,
    lists: u64,
    read: u64,
    columns: u64,
    rounding: Rounding,
) -> (u64, u64) {
    let targets = widen(Batch::entries_for(to_usize(entries)) * size_of::<u32>());
    let ends = widen(Batch::bytes_for(
        0,
        to_usize(lists.min(DECODE_LISTS.into())),
    ));
    let pieces = columns * widen(PIECE_ROWS * 8);
    let own = |bytes: u64| {
        if bytes >= rounding.from {
            rounding.block(bytes)
        } else {
            0
        }
    };
    (
        rounding.block(targets) + rounding.block(read) + ends + pieces,
        own(targets) + own(read),
    )
}

/// A column of the out-adjacency, as the transposition reads it: 8-byte values without
/// nulls (`docs/spec/eg-columns.md` § 3), batch after batch.
struct OutColumn {
    per_event: bool,
    /// Where the column section starts in the container.
    section: u64,
    rows: u64,
    batch_rows: u64,
    /// Where each batch's values start in the section.
    batches: Vec<u64>,
}

impl OutColumn {
    /// Column `column` of the out-adjacency in `writer`, which must have `rows` rows.
    fn open<K: ByteSink>(
        writer: &Writer<K>,
        column: &Out,
        (entries, events): (u64, u64),
        held: &mut Reservation,
    ) -> Result<Self, BuildError> {
        let per_event = column.per_event();
        let scope = if per_event {
            "adjacency.out.event"
        } else {
            "adjacency.out.pair"
        };
        let names = SectionNames::new(scope, &column.name);
        let bytes = read_section(
            writer.sink(),
            writer.get(&names.layout),
            &names.layout,
            held,
        )?;
        let layout = ColumnLayout::parse(&bytes)?;
        let rows = if per_event { events } else { entries };
        let nulls = layout.batches().iter().any(|b| b.null_count > 0);
        if layout.rows() != rows || layout.ty().width() != 8 || nulls {
            return Err(FormatError::Invalid(
                "a column of the out-adjacency that does not fit its scope",
            )
            .into());
        }
        let section = writer
            .get(&names.column)
            .ok_or_else(|| ContainerError::NoSuchSection(names.column.clone()))?
            .offset;
        Ok(Self {
            per_event,
            section,
            rows,
            batch_rows: layout.batch_rows(),
            batches: layout.batches().iter().map(|b| b.values.start).collect(),
        })
    }

    /// The values of the column, read in row order.
    fn values(&self) -> Values<'_> {
        Values {
            column: self,
            piece: Vec::with_capacity(PIECE_ROWS),
            from: 0,
        }
    }
}

/// The values of a column, read a piece at a time: what a block in flight holds of the
/// column does not depend on the block's rows.
struct Values<'c> {
    column: &'c OutColumn,
    /// The values of the rows from [`from`](Self::from).
    piece: Vec<u64>,
    from: u64,
}

impl Values<'_> {
    /// The value of row `row`; rows are asked for in increasing order.
    #[inline]
    fn get<R: ByteSource>(&mut self, source: &R, row: u64) -> Result<u64, BuildError> {
        // A row before `from` wraps to a large offset, which no piece holds.
        match self.piece.get(to_usize(row.wrapping_sub(self.from))) {
            Some(&value) => Ok(value),
            None => self.read(source, row),
        }
    }

    /// Reads the piece that starts at row `row`, and returns that row's value.
    fn read<R: ByteSource>(&mut self, source: &R, row: u64) -> Result<u64, BuildError> {
        let column = self.column;
        // `open` checked that the column has a row for every event or entry.
        assert!(row < column.rows, "row {row} of {}", column.rows);
        let (batch, within) = (row / column.batch_rows, row % column.batch_rows);
        let rows = (column.rows - row)
            .min(column.batch_rows - within)
            .min(widen(PIECE_ROWS));
        let start = column.batches[to_usize(batch)] + within * 8;
        let mut bytes = [0; 8 * PIECE_ROWS];
        let bytes = &mut bytes[..to_usize(rows * 8)];
        source
            .read_at(column.section + start, bytes)
            .map_err(|e| BuildError::Container(ContainerError::Read(e)))?;
        self.piece.clear();
        let (values, _) = bytes.as_chunks::<8>();
        self.piece
            .extend(values.iter().map(|&value| u64::from_le_bytes(value)));
        self.from = row;
        Ok(self.piece[0])
    }
}

/// What the blocks of out-lists in flight reserve.
const IN_FLIGHT: &str = "out-lists in flight";

/// Room for one block of out-lists in flight ([`Reversed::room`]).
struct Room<'r>(&'r Mutex<usize>, &'r Condvar);

impl Drop for Room<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        self.1.notify_one();
    }
}

/// The items of the in-adjacency, read from the out-adjacency.
struct Reversed<'a, R> {
    index: &'a AdjacencyIndex,
    events: Option<&'a AdjacencyEvents<'a>>,
    /// The container's bytes, and where the data section starts in them.
    source: &'a R,
    data_at: u64,
    /// The data section, when the source holds it in memory.
    mapped: Option<&'a [u8]>,
    /// The out-adjacency's columns, carried by [`Copied`] items.
    columns: Vec<OutColumn>,
    /// First block of the index of each block read, then the index's block count.
    runs: Vec<usize>,
    /// The buffers of the blocks in flight.
    buffers: Reservation,
    /// Of [`buffers`](Self::buffers), the bytes in buffers with pages of their own.
    pages: u64,
    /// Blocks that may still be read at once: as many as the reservation holds.
    idle: Mutex<usize>,
    returned: Condvar,
}

/// The entries, lists and record bytes of the largest of `blocks` of `index`, each taken
/// on its own.
fn largest(index: &AdjacencyIndex, blocks: Range<usize>) -> (u64, u64, u64) {
    let entry = |v: u32| index.entry_offset(NodeId::new(v)).get();
    blocks.fold((0, 0, 0), |(entries, lists, records), b| {
        let nodes = index.block_nodes(b);
        let data = index.data_range(nodes.clone());
        (
            entries.max(entry(nodes.end) - entry(nodes.start)),
            lists.max(u64::from(nodes.end - nodes.start)),
            records.max(data.end - data.start),
        )
    })
}

impl<'a, R: ByteSource + Sync> Reversed<'a, R> {
    #[expect(clippy::too_many_arguments, reason = "the parts of the out-adjacency")]
    fn new(
        index: &'a AdjacencyIndex,
        events: Option<&'a AdjacencyEvents<'a>>,
        source: &'a R,
        data: &Entry,
        columns: Vec<OutColumn>,
        memory: &Memory,
        (threads, left): (usize, u64),
        block_entries: u64,
    ) -> Result<Self, BuildError> {
        let runs = block_runs(index, block_entries);
        let mapped = source.slice(data.offset..data.offset + data.len);
        let (entries, lists, records) = largest(index, 0..index.blocks());
        let read = if mapped.is_some() { 0 } else { records };
        let rounding = memory.pages().rounding();
        let (most, most_pages) = block_bytes(entries, lists, read, widen(columns.len()), rounding);
        // As many blocks at once as the threads, if the budget holds them beside `left`,
        // else fewer: one at least.
        let blocks = runs.len() - 1;
        let room = memory.available().saturating_sub(left);
        let fit = usize::try_from(room / most.max(1)).unwrap_or(usize::MAX);
        let sets = threads.min(blocks).min(fit).max(1);
        let buffers = memory.reserve(
            IN_FLIGHT,
            MemoryKind::Anonymous,
            most.saturating_mul(widen(sets)),
        )?;
        Ok(Self {
            index,
            events,
            source,
            data_at: data.offset,
            mapped,
            columns,
            runs,
            buffers,
            pages: most_pages.saturating_mul(widen(sets)),
            idle: Mutex::new(sets),
            returned: Condvar::new(),
        })
    }

    /// Waits for room for one more block in flight; the room is given back when the
    /// guard is dropped.
    fn room(&self) -> Room<'_> {
        let mut idle = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        while *idle == 0 {
            idle = self
                .returned
                .wait(idle)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *idle -= 1;
        Room(&self.idle, &self.returned)
    }

    /// The offset of the first event of out-entry `entry` (`entries` gives `events`).
    fn event_of(&self, entry: u64) -> Result<u64, FormatError> {
        match self.events {
            Some(events) if entry == events.entries() => Ok(events.events()),
            Some(events) => events.event_range(entry).map(|r| r.start),
            None => Ok(entry),
        }
    }

    /// Calls `f(source, target, out event, out entry)` for each event of the out-lists
    /// of block `block`, reversed: in out-adjacency order. The lists are read one block
    /// of the index at a time and decoded at most [`DECODE_LISTS`] at a time, into
    /// buffers made once, of the sizes [`block_bytes`] counts.
    fn each(
        &self,
        block: usize,
        mut f: impl FnMut(u32, u32, u64, u64) -> Result<(), BuildError>,
    ) -> Result<(), BuildError> {
        let blocks = self.runs[block]..self.runs[block + 1];
        let memory = self.buffers.memory();
        let (entries, lists, records) = largest(self.index, blocks.clone());
        let mut batch = Batch::new_in(memory.pages());
        batch.reserve(
            Batch::entries_for(to_usize(entries)),
            to_usize(lists.min(DECODE_LISTS.into())),
        );
        let reserved = batch.capacity();
        let mut read = match self.mapped {
            Some(_) => Vec::new_in(memory.pages().allocator()),
            None => buffer(memory, to_usize(records), IN_FLIGHT)?,
        };
        let first = self.index.block_nodes(blocks.start).start;
        let mut entry = self.index.entry_offset(NodeId::new(first)).get();
        let mut event = self.event_of(entry)?;
        let mut multiplicities = match self.events {
            Some(events) => Some(events.multiplicities_from(entry)?),
            None => None,
        };
        let n = self.index.nodes();
        for b in blocks {
            let nodes = self.index.block_nodes(b);
            let range = self.index.data_range(nodes.clone());
            let records = match self.mapped {
                Some(all) => &all[to_usize(range.start)..to_usize(range.end)],
                None => {
                    read.resize(to_usize(range.end - range.start), 0);
                    self.source
                        .read_at(self.data_at + range.start, &mut read)
                        .map_err(|e| BuildError::Container(ContainerError::Read(e)))?;
                    &read[..]
                }
            };
            let window = Adjacency::window(self.index, nodes.clone(), records)?;
            let mut next = nodes.start;
            while next < nodes.end {
                let part = next..nodes.end.min(next.saturating_add(DECODE_LISTS));
                next = window
                    .decode_nodes(part, usize::MAX, &mut batch)
                    .map_err(|_| {
                        FormatError::Invalid("out-adjacency records that do not decode")
                    })?;
                debug_assert_eq!(batch.capacity(), reserved, "a decode grew the batch");
                for (v, list) in batch.iter() {
                    let increasing = list.windows(2).all(|w| w[0] < w[1]);
                    if !increasing || list.last().is_some_and(|&t| t >= n) {
                        return Err(FormatError::Invalid(
                            "an out-list that is not strictly increasing or names a node beyond the graph",
                        )
                        .into());
                    }
                    for &t in list {
                        let m = multiplicities.as_mut().map_or(Some(1), Iterator::next);
                        let m = m.ok_or(FormatError::Invalid(".events ends before the entries"))?;
                        for _ in 0..m {
                            f(t, v.get(), event, entry)?;
                            event += 1;
                        }
                        entry += 1;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The first block of the index of each block of out-lists the transposition reads,
/// then the index's block count: runs of the index's blocks of at least `block_entries`
/// entries, the last one shorter.
pub(crate) fn block_runs(index: &AdjacencyIndex, block_entries: u64) -> Vec<usize> {
    let entry = |b: usize| {
        let v = index.block_nodes(b).start;
        index.entry_offset(NodeId::new(v)).get()
    };
    let blocks = index.blocks();
    let mut runs = vec![0];
    for end in 1..=blocks {
        let first = *runs.last().expect("a start");
        let entries = if end == blocks {
            index.entries()
        } else {
            entry(end)
        };
        if end == blocks || entries - entry(first) >= block_entries {
            runs.push(end);
        }
    }
    runs
}

impl<R: ByteSource + Sync> Items<u32> for Reversed<'_, R> {
    fn blocks(&self) -> usize {
        self.runs.len() - 1
    }

    fn items(&self, block: usize, mut f: impl FnMut(u32, u32)) -> Result<BlockCounts, BuildError> {
        let _room = self.room();
        self.each(block, |t, v, _, _| {
            f(t, v);
            Ok(())
        })?;
        Ok(BlockCounts::default())
    }

    fn held(&self) -> u64 {
        self.pages
    }
}

impl<R: ByteSource + Sync, const N: usize> Items<Copied<N>> for Reversed<'_, R> {
    fn blocks(&self) -> usize {
        self.runs.len() - 1
    }

    fn held(&self) -> u64 {
        self.pages
    }

    fn items(
        &self,
        block: usize,
        mut f: impl FnMut(u32, Copied<N>),
    ) -> Result<BlockCounts, BuildError> {
        let _room = self.room();
        let mut values: Vec<Values<'_>> = self.columns.iter().map(OutColumn::values).collect();
        self.each(block, |t, v, event, entry| {
            let mut item = [0; N];
            for (value, column) in item.iter_mut().zip(&mut values) {
                let row = if column.column.per_event {
                    event
                } else {
                    entry
                };
                *value = column.get(self.source, row)?;
            }
            f(
                t,
                Copied {
                    target: v,
                    at: event,
                    values: item,
                },
            );
            Ok(())
        })?;
        Ok(BlockCounts::default())
    }
}

/// The index of the out-adjacency that `writer` holds, held in `held`, and its data
/// section.
fn out_adjacency<K: ByteSink>(
    writer: &Writer<K>,
    held: &mut Reservation,
) -> Result<(AdjacencyIndex, Entry), BuildError> {
    let bytes = read_section(writer.sink(), writer.get(OUT_INDEX), OUT_INDEX, held)?;
    let index = AdjacencyIndex::parse(&bytes)?;
    drop(bytes);
    held.try_resize(widen(index.heap_bytes()))?;
    let data = writer
        .get(OUT_DATA)
        .ok_or_else(|| ContainerError::NoSuchSection(OUT_DATA.into()))?
        .clone();
    if data.len != index.data_bytes() {
        return Err(FormatError::Length {
            expected: index.data_bytes(),
            actual: data.len,
        }
        .into());
    }
    Ok((index, data))
}

/// The size of the in-lists of the out-adjacency that `writer` holds, for a directed
/// graph built without them: its lists read in node order, on one thread
/// ([`InListsCounter`]).
pub(super) fn count_in_lists<K: ByteSink + Sync, Sc: Scratch>(
    writer: &Writer<K>,
    cx: &Context<'_, Sc>,
) -> Result<InLists, BuildError> {
    let memory = cx.memory;
    let mut held = Reservation::empty(memory, "out-adjacency", MemoryKind::Anonymous);
    let (index, data) = out_adjacency(writer, &mut held)?;
    let mut counter = InListsCounter::new(memory, index.nodes())?;
    let lists = Reversed::new(
        &index,
        None,
        writer.sink(),
        &data,
        Vec::new(),
        memory,
        (1, 0),
        cx.tuning.transpose_block,
    )?;
    for block in 0..Items::<u32>::blocks(&lists) {
        lists.items(block, |target, source| counter.add(source, target))?;
    }
    Ok(counter.finish())
}

/// Writes the in-adjacency of the directed graph whose out-adjacency `writer` holds
/// into `writer`, with the columns `columns` the out-adjacency stores, without
/// committing. Returns what the transposition wrote, and the size of the in-lists.
pub(super) fn transpose_into<K: ByteSink + Sync, Sc: Scratch>(
    writer: &mut Writer<K>,
    columns: &[Out],
    cx: &Context<'_, Sc>,
) -> Result<(Transposed, InLists), BuildError> {
    let memory = cx.memory;
    let mut held = Reservation::empty(memory, "out-adjacency", MemoryKind::Anonymous);
    let (index, data) = out_adjacency(writer, &mut held)?;
    let events_bytes = if index.has_events() {
        Some(read_section(
            writer.sink(),
            writer.get(OUT_EVENTS),
            OUT_EVENTS,
            &mut held,
        )?)
    } else {
        None
    };
    let events = match &events_bytes {
        Some(bytes) => {
            let events = AdjacencyEvents::parse(bytes, &index)?;
            events.check()?;
            Some(events)
        }
        None => None,
    };
    let cx = Context {
        graph: GraphOptions {
            directed: true,
            self_loops: SelfLoops::Keep,
            duplicates: if events.is_some() {
                Duplicates::Events
            } else {
                Duplicates::Collapse
            },
        },
        ..*cx
    };
    let shape = (
        index.entries(),
        events
            .as_ref()
            .map_or(index.entries(), AdjacencyEvents::events),
    );
    let read = columns
        .iter()
        .map(|c| OutColumn::open(writer, c, shape, &mut held))
        .collect::<Result<Vec<_>, _>>()?;
    let out = Source {
        index: &index,
        events: events.as_ref(),
        data: &data,
        columns: read,
    };
    // An item carries as many values as there are columns (at most four, § 6).
    let (transposed, written) = match columns.len() {
        0 => write_in::<u32, _, _>(out, writer, columns, &cx)?,
        1 => write_in::<Copied<1>, _, _>(out, writer, columns, &cx)?,
        2 => write_in::<Copied<2>, _, _>(out, writer, columns, &cx)?,
        3 => write_in::<Copied<3>, _, _>(out, writer, columns, &cx)?,
        4 => write_in::<Copied<4>, _, _>(out, writer, columns, &cx)?,
        _ => return Err(FormatError::Invalid("more columns than an item carries").into()),
    };
    let out_events = events
        .as_ref()
        .map_or(index.entries(), AdjacencyEvents::events);
    if written.pairs.entries != index.entries() || written.pairs.events != out_events {
        return Err(FormatError::Invalid(
            "the in-adjacency does not hold the out-adjacency's pairs",
        )
        .into());
    }
    // The in-lists of the in-adjacency are the out-lists.
    let out_size = InLists {
        data_bytes: index.data_bytes(),
        max_degree: index.degrees(0..index.nodes()).max().unwrap_or(0),
    };
    let in_size = written.stats.size;
    written.stats.write(writer, out_size)?;
    Ok((transposed, in_size))
}

/// What the transposition reads of the out-adjacency.
struct Source<'a> {
    index: &'a AdjacencyIndex,
    events: Option<&'a AdjacencyEvents<'a>>,
    data: &'a Entry,
    columns: Vec<OutColumn>,
}

/// Passes 2 to 4 of the in-adjacency, with items `T`, from the out-adjacency `out` that
/// `writer` holds.
fn write_in<T, K, Sc>(
    out: Source<'_>,
    writer: &mut Writer<K>,
    columns: &[Out],
    cx: &Context<'_, Sc>,
) -> Result<(Transposed, super::lists::Written), BuildError>
where
    T: Item,
    K: ByteSink + Sync,
    Sc: Scratch,
    for<'x> Reversed<'x, K>: Items<T>,
{
    let filled = {
        // What the passes need beside the blocks in flight (`fill_lists`): the item
        // counts, the index builder and the fixed buffers.
        let nodes = u64::from(out.index.nodes());
        let left = nodes * (4 + 4 + 8)
            + cx.memory.pages().rounding().most(3)
            + fixed_bytes::<T>(cx.threads, cx.tuning, columns.len());
        let mut items = Reversed::new(
            out.index,
            out.events,
            writer.sink(),
            out.data,
            out.columns,
            cx.memory,
            (cx.threads, left),
            cx.tuning.transpose_block,
        )?;
        fill_lists(
            &mut items,
            out.index.nodes(),
            false,
            (columns.len(), None),
            None,
            cx,
        )?
    };
    let transposed = Transposed {
        spilled_bytes: filled.spilled_bytes,
        in_memory: filled.layout().resident() == filled.layout().buckets(),
        buckets: filled.layout().buckets(),
    };
    let written = write_lists(filled, writer, IN, columns, cx)?;
    Ok((transposed, written))
}

/// Adds the in-adjacency to the directed graph in `sink`, a graph file that
/// [`build`](super::build) wrote without one, and commits. The new sections point to the
/// build's provenance record: they are the bytes the build would have written.
/// `threads` is the size of the thread pool the call runs in, as for
/// [`BuildOptions::threads`](super::BuildOptions::threads). Returns the sink and whether
/// the sections were added: a file that holds them already is left as it is.
///
/// # Errors
///
/// [`BuildError::Undirected`] for an undirected graph; [`BuildError::Container`] for a
/// file that is not a graph or whose out-adjacency sections fail their hash;
/// [`BuildError::Budget`] when a step cannot fit the budget; the build's errors.
pub fn add_in_adjacency<K, Sc>(
    sink: K,
    memory: &Memory,
    scratch: &Sc,
    threads: NonZeroUsize,
    progress: &dyn Progress,
) -> Result<(K, bool), BuildError>
where
    K: ByteSink + Sync,
    Sc: Scratch,
{
    add_tuned(sink, memory, scratch, threads, progress, &TUNING)
}

pub(crate) fn add_tuned<K, Sc>(
    sink: K,
    memory: &Memory,
    scratch: &Sc,
    threads: NonZeroUsize,
    progress: &dyn Progress,
    tuning: &Tuning,
) -> Result<(K, bool), BuildError>
where
    K: ByteSink + Sync,
    Sc: Scratch,
{
    let columns = {
        let file = Container::open(&sink)?;
        let parameters = file.read_provenance(PROVENANCE)?.parameters;
        let get = |key: &str| parameters.get(key).map(String::as_str);
        if get("directed") != Some("true") {
            return Err(BuildError::Undirected);
        }
        if file.get(IN_INDEX).is_some() {
            return Ok((sink, false));
        }
        let duplicates = match get("duplicates") {
            Some("sum") => Duplicates::Sum,
            Some("collapse") => Duplicates::Collapse,
            _ => Duplicates::Events,
        };
        let columns = outputs_of(get("weight"), get("time"), duplicates);
        for e in file.entries() {
            if e.name.starts_with("adjacency.out.") {
                file.verify(&e.name)?;
            }
        }
        columns
    };
    let mut writer = Writer::update(sink)?;
    let cx = Context {
        graph: GraphOptions::default(),
        memory,
        scratch,
        tuning,
        threads: threads.get(),
        progress,
    };
    progress.begin(Phase::Building, None);
    let (transposed, _) = transpose_into(&mut writer, &columns, &cx)?;
    progress.end(Phase::Building, widen(transposed.buckets));
    let added: Vec<String> = writer
        .entries()
        .filter(|e| e.name.starts_with("adjacency.in."))
        .map(|e| e.name.to_string())
        .collect();
    for name in added {
        writer.set_provenance(&name, Some(PROVENANCE))?;
    }
    writer.commit()?;
    Ok((writer.into_sink(), true))
}

fn to_usize(x: u64) -> usize {
    usize::try_from(x).expect("a range of bytes held in memory")
}
