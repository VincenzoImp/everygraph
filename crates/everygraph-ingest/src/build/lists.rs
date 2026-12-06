// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Passes 2 to 4 for any source of items ([`Items`]) of any kind ([`Item`]): the counts,
//! the buckets and the lists of one adjacency, written as its sections, with the
//! columns stored beside it. The out-adjacency reads the rows; the in-adjacency reads
//! the out-adjacency and its columns (module `transpose`).

use std::sync::{Mutex, PoisonError};

use everygraph_core::{ByteSink, MAX_ALLOCATION_BYTES, Memory, MemoryKind, Reservation};
use everygraph_format::adjacency::{
    AdjacencyStats, InLists, IndexBuilder, ListCounts, STATS_HEAP_BYTES, encode_events,
    events_section_bytes,
};
use everygraph_format::container::{Kind, Writer};

use super::columns::{self, Item, Out, Stored};
use super::fill::{self, Resident};
use super::finish::{Finish, Multiplicities, Output, PairCounts, finish_round, multiplicities};
use super::layout::{Costs, Layout, Work};
use super::rows::{BlockCounts, ItemCounts, Items, each_block};
use super::{BuildError, Duplicates, GraphOptions, Phase, Progress, SLACK_SHIFT, Tuning, widen};
use crate::ids::Scratch;

/// The section names of one adjacency, and the prefix of its column scopes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Names {
    pub(super) adjacency: &'static str,
    pub(super) data: &'static str,
    pub(super) index: &'static str,
    pub(super) events: &'static str,
    pub(super) stats: &'static str,
}

/// What the build of one adjacency needs besides its items.
pub(super) struct Context<'a, Sc> {
    pub(super) graph: GraphOptions,
    pub(super) memory: &'a Memory,
    pub(super) scratch: &'a Sc,
    pub(super) tuning: &'a Tuning,
    pub(super) threads: usize,
    pub(super) progress: &'a dyn Progress,
}

/// The items of an adjacency in their buckets: in memory, or spilled.
pub(super) struct Filled<T: Copy, R> {
    layout: Layout,
    resident: Resident<T>,
    spills: Vec<R>,
    index: IndexBuilder,
    /// What the counting pass counted.
    pub(super) pass: BlockCounts,
    /// Nodes that no item starts at or, with `ends`, ends at.
    pub(super) isolates: u64,
    /// Bytes written to spill files.
    pub(super) spilled_bytes: u64,
}

impl<T: Copy, R> Filled<T, R> {
    /// The cut of the items.
    pub(super) fn layout(&self) -> &Layout {
        &self.layout
    }
}

/// What [`write_lists`] wrote.
pub(super) struct Written {
    pub(super) pairs: PairCounts,
    /// Bytes of the `.events` section; 0 when there is none.
    pub(super) events_bytes: u64,
    /// The statistics, written once the size of the in-lists is known.
    pub(super) stats: Counted,
}

/// The `.stats` record of an adjacency whose lists are written, but for the size of its
/// in-lists, which the transposition or a count gives (`docs/spec/eg-adjacency.md`
/// § 3.3).
pub(super) struct Counted {
    name: &'static str,
    stats: AdjacencyStats,
    binding: [u8; 32],
    /// The size of these lists: the in-lists of their transpose.
    pub(super) size: InLists,
    _held: Reservation,
}

impl Counted {
    /// Writes the record, with the size of the in-lists `in_lists`.
    pub(super) fn write<K: ByteSink>(
        self,
        writer: &mut Writer<K>,
        in_lists: InLists,
    ) -> Result<(), BuildError> {
        let bytes = self.stats.with_in_lists(in_lists).to_bytes(&self.binding);
        writer.add_section(self.name, Kind::ADJACENCY_STATS, &bytes, None)?;
        Ok(())
    }
}

/// Buffers of the spill files, the multiplicities, the column files and the
/// statistics, held whatever the input, for items `T` and `columns` stored columns.
pub(super) fn fixed_bytes<T: Item>(threads: usize, tuning: &Tuning, columns: usize) -> u64 {
    spill_buffers::<T>(threads, tuning) + list_buffers(columns)
}

/// The buffers of [`fixed_bytes`] held while the items are read: each thread's batch of
/// spilled items, and the write buffers of eight spill files.
pub(super) fn spill_buffers<T: Item>(threads: usize, tuning: &Tuning) -> u64 {
    widen(threads) * widen(tuning.spill_batch) * widen(size_of::<(u32, T)>())
        + 8 * fill::SPILL_BUFFER
}

/// The buffers of [`fixed_bytes`] still held after the items are read: the
/// multiplicities, the column files, the statistics, and the reader of a spill file.
pub(super) fn list_buffers(columns: usize) -> u64 {
    widen(super::finish::MULTIPLICITY_BUFFER)
        + widen(columns * columns::COLUMN_BUFFER)
        + widen(STATS_HEAP_BYTES)
        + widen(fill::READ_BUFFER)
}

/// `tuning` for items `T`: a segment of the bucket columns is one allocation.
fn tuned<T: Item>(tuning: &Tuning) -> Tuning {
    let most_bits = (MAX_ALLOCATION_BYTES / widen(size_of::<T>())).ilog2();
    Tuning {
        segment_bits: tuning.segment_bits.min(most_bits),
        ..*tuning
    }
}

/// Passes 2 and 3: the items of each of `nodes` nodes counted, cut into buckets within
/// the budget, and sent to them. With `ends`, the nodes items end at are marked too, for
/// the isolates of a directed graph. `columns` is the number of columns stored beside
/// the lists.
pub(super) fn fill_lists<T: Item, I: Items<T>, Sc: Scratch>(
    items: &I,
    nodes: u32,
    ends: bool,
    (columns, transposition): (usize, Option<u64>),
    cx: &Context<'_, Sc>,
) -> Result<Filled<T, Sc::Source>, BuildError> {
    let (graph, memory) = (cx.graph, cx.memory);
    let tuning = &tuned::<T>(cx.tuning);
    let counts = ItemCounts::new(memory, nodes, ends)?;
    let pass = each_block(items.blocks(), |block| {
        items.items(block, |u, v: T| {
            counts.add(u);
            if ends {
                counts.target(v.target());
            }
        })
    })?;
    let isolates = counts.isolates();
    let index = IndexBuilder::new(memory, nodes)?;

    let events = graph.duplicates == Duplicates::Events;
    let available = memory.available() + counts.bytes();
    // What the reads hold is given back before the lists are finished.
    let after = available.saturating_add(items.held());
    let work = Work {
        reading: (available - (available >> SLACK_SHIFT))
            .saturating_sub(fixed_bytes::<T>(cx.threads, tuning, columns)),
        after: (after - (after >> SLACK_SHIFT)).saturating_sub(list_buffers(columns)),
        transposition,
        rounding: memory.pages().rounding(),
    };
    let values = counts
        .values()
        .ok_or(BuildError::TooLarge("a node with 2^32 items or more"))?;
    let costs = Costs::of::<T>(events, columns);
    let layout = Layout::new(
        values,
        nodes,
        items.blocks(),
        work,
        (events, costs),
        tuning,
        cx.threads,
    )?;
    drop(counts);

    let (resident, spills, spilled_bytes) =
        fill::fill(items, &layout, memory, cx.scratch, tuning, cx.threads)?;
    Ok(Filled {
        layout,
        resident,
        spills,
        index,
        pass,
        isolates,
        spilled_bytes,
    })
}

/// Pass 4: the buckets finished in node order, their records written to the data
/// section, then the index, when some pair repeats the `.events` section, and the
/// columns of `columns` under the scopes of `names`. The statistics (bound to the index
/// and the data) are counted on the way; the caller writes them.
pub(super) fn write_lists<T: Item, K: ByteSink, Sc: Scratch>(
    filled: Filled<T, Sc::Source>,
    writer: &mut Writer<K>,
    names: Names,
    columns: &[Out],
    cx: &Context<'_, Sc>,
) -> Result<Written, BuildError> {
    let Filled {
        layout,
        mut resident,
        spills,
        index,
        ..
    } = filled;
    let (memory, scratch) = (cx.memory, cx.scratch);
    let tuning = &tuned::<T>(cx.tuning);
    // The statistics are counted on the way: their memory is held from the start, so
    // that a budget without room fails before any work.
    let mut stats_held = memory.reserve(
        "adjacency statistics",
        MemoryKind::Anonymous,
        widen(STATS_HEAP_BYTES),
    )?;
    let mut output = Output {
        data: writer.begin_section(names.data, Kind::ADJACENCY_DATA, None)?,
        index,
        multiplicities: Multiplicities::new(memory),
        columns: Stored::new(columns, scratch, memory)?,
        counts: PairCounts::default(),
        lists: ListCounts::default(),
    };
    let how = Finish {
        graph: cx.graph,
        columns,
    };
    for round in 0..layout.resident_rounds {
        super::go_on(cx.progress)?;
        for bucket in finish_round(&mut resident, 0, &layout, round, how, memory)? {
            output.take(bucket, scratch)?;
        }
        cx.progress.advance(Phase::Building, 1);
    }
    drop(resident);
    // What `Layout::new` checked the steps after the reads against is there: the reads,
    // the resident buckets and the spill writers are given back.
    debug_assert!(
        memory.available() >= layout.after,
        "{} available, {} expected",
        memory.available(),
        layout.after
    );
    for (round, spill) in (layout.resident_rounds..layout.round_count()).zip(&spills) {
        super::go_on(cx.progress)?;
        let mut items = fill::load_round::<T, _>(spill, &layout, round, memory, tuning)?;
        let held_from = layout.offsets[layout.rounds[round]];
        for bucket in finish_round(&mut items, held_from, &layout, round, how, memory)? {
            output.take(bucket, scratch)?;
        }
        cx.progress.advance(Phase::Building, 1);
    }
    drop(spills);

    let Output {
        data,
        index,
        multiplicities: stored,
        columns: values,
        counts: pairs,
        lists,
    } = output;
    data.finish()?;
    let stored = stored.finish(scratch)?;
    let stats = AdjacencyStats::new(index.profile(), lists);
    let size = InLists {
        data_bytes: index.data_bytes(),
        max_degree: stats.degrees().max_degree(),
    };
    let index = index.finish(stored.is_some())?;
    writer.add_section(names.index, Kind::ADJACENCY_INDEX, &index, None)?;
    drop(index);
    let hash = |name| writer.get(name).map_or([0; 32], |e| e.hash);
    let binding = AdjacencyStats::binding(&hash(names.index), &hash(names.data));
    // What the record keeps until it is written: its profile, then its bytes.
    let nodes = stats.degrees().nodes();
    stats_held.try_resize(widen(
        stats.degrees().heap_bytes() + AdjacencyStats::section_bytes(nodes),
    ))?;
    let stats = Counted {
        name: names.stats,
        stats,
        binding,
        size,
        _held: stats_held,
    };
    let mut events_bytes = 0;
    if let Some((ones, file)) = &stored {
        let section_bytes = events_section_bytes(pairs.entries, pairs.events)
            .ok_or(BuildError::TooLarge("the .events section"))?;
        // The sequence, then its bytes beside it.
        let mut held = memory.reserve(
            "events section",
            MemoryKind::Anonymous,
            section_bytes.saturating_mul(2),
        )?;
        let error = Mutex::new(None);
        let sequence = multiplicities(*ones, file, memory, &error)?;
        let section = encode_events(pairs.entries, pairs.events, sequence);
        if let Some(e) = error.into_inner().unwrap_or_else(PoisonError::into_inner) {
            return Err(e);
        }
        let section = section?;
        held.shrink(section_bytes);
        events_bytes = widen(section.len());
        writer.add_section(names.events, Kind::ADJACENCY_EVENTS, &section, None)?;
    }
    let shape = (pairs.entries, pairs.events);
    values.write(columns, names.adjacency, shape, scratch, writer, memory)?;
    Ok(Written {
        pairs,
        events_bytes,
        stats,
    })
}
