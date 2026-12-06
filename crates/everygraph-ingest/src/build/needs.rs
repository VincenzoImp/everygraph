// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a build holds, stage by stage, from a sample of its input, by the rules the build
//! itself applies: the holders the planner plans a build with
//! (`everygraph_engine::planner::build`, `docs/ux-contract.md` § 3.6, `holders`).

use std::cmp::Ordering;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use everygraph_core::{ByteSource, Rounding, widen};

use super::columns::{FromRow, Tagged};
use super::fill::SPILL_BUFFER;
use super::layout::{Costs, Layout, Work};
use super::lists::{INDEX_BYTES, batch_bytes, list_buffers};
use super::rows::{ItemCounts, cache_bytes_per_row, keeps_rows};
use super::{BuildOptions, SLACK_SHIFT, TUNING, Tuning};
use crate::ids::{KeyKind, resident_least};
use crate::text::{Ids, TextError, TextReader};

/// The identifier dictionary's smallest working set: the table of its dense bitmap
/// (65,536 segment slots) and one worker's base, rounded up.
const DICTIONARY_BYTES: u64 = 2 << 20;

/// The input as sampled before the build.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Sample {
    /// Rows of the input (an estimate unless the sample was the whole input).
    pub rows: u64,
    /// Blocks of the input.
    pub blocks: u64,
    /// Bytes the buffers of a block being read hold (`TextReader::block_memory`).
    pub block_memory: u64,
    /// Most rows of a piece of a block (`TextReader::piece_rows`).
    pub piece_rows: u64,
    /// Whether a weight or a time column is read, which makes every item larger.
    pub edge_columns: bool,
    /// Distinct identifiers in the rows sampled: no more than the input's.
    pub distinct: u64,
    /// The largest identifier sampled, when every one is an integer of at least 0.
    pub largest: Option<u64>,
}

impl Sample {
    /// A sample of `rows` rows in `blocks` blocks of the input `reader` reads.
    #[must_use]
    pub fn new<S: ByteSource + Sync>(reader: &TextReader<S>, rows: u64, blocks: u64) -> Self {
        let layout = reader.layout();
        Self {
            rows,
            blocks,
            block_memory: reader.block_memory(),
            piece_rows: widen(reader.piece_rows()),
            edge_columns: layout.weight.is_some() || layout.time.is_some(),
            distinct: 0,
            largest: None,
        }
    }

    /// The sample of a plain-text input: its first block, as the build reads it, and
    /// as many rows in each block. `None` for a compressed input, which has no blocks
    /// until it is decompressed.
    ///
    /// # Errors
    ///
    /// The first block could not be read.
    pub fn of<S: ByteSource + Sync>(reader: &TextReader<S>) -> Result<Option<Self>, TextError> {
        let Some(blocks) = reader.blocks()? else {
            return Ok(None);
        };
        if blocks == 0 {
            return Ok(Some(Self::new(reader, 0, 0)));
        }
        let (mut batch, _) = reader.read_block(0)?;
        let rows = widen(batch.len());
        // The block's own columns are sorted in place; text identifiers are counted by a
        // hash each, as many bytes as the column's own ends, and a collision only lowers
        // the count. Nothing else is allocated beside the block.
        let (distinct, largest) = match (&mut batch.source, &mut batch.target) {
            (Ids::Integer(s), Ids::Integer(t)) => {
                let distinct = count_distinct(s, t);
                (distinct, s.last().max(t.last()).copied())
            }
            (Ids::Signed(s), Ids::Signed(t)) => {
                let distinct = count_distinct(s, t);
                let least = s.first().min(t.first()).copied().unwrap_or(0);
                let largest = s.last().max(t.last()).and_then(|&m| u64::try_from(m).ok());
                (distinct, largest.filter(|_| least >= 0))
            }
            (Ids::String(s), Ids::String(t)) => {
                let hasher = BuildHasherDefault::<DefaultHasher>::default();
                let mut hashes: Vec<u64> = s
                    .iter()
                    .chain(t.iter())
                    .map(|k| hasher.hash_one(k))
                    .collect();
                (count_distinct(&mut hashes, &mut Vec::new()), None)
            }
            _ => (0, None),
        };
        let blocks = widen(blocks);
        Ok(Some(Self {
            distinct: widen(distinct),
            largest,
            ..Self::new(reader, rows.saturating_mul(blocks), blocks)
        }))
    }
}

/// The distinct values of `a` and `b` together; sorts both.
fn count_distinct<T: Ord>(a: &mut Vec<T>, b: &mut Vec<T>) -> usize {
    for v in [&mut *a, &mut *b] {
        v.sort_unstable();
        v.dedup();
    }
    let (mut i, mut j, mut both) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            Ordering::Less => i += 1,
            Ordering::Greater => j += 1,
            Ordering::Equal => {
                both += 1;
                (i, j) = (i + 1, j + 1);
            }
        }
    }
    a.len() + b.len() - both
}

/// A holder of a build's memory, as the build reserves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildNeed {
    /// What it holds.
    pub name: &'static str,
    /// The bytes it needs at the least.
    pub least: u64,
    /// The bytes it can reach; `None` when they rest on counts that only the input's
    /// read gives (its distinct identifiers).
    pub most: Option<u64>,
    /// Whether it works in less than `most`: it spills to scratch, or takes what the
    /// budget leaves.
    pub elastic: bool,
}

impl BuildNeed {
    fn exact(name: &'static str, bytes: u64) -> Self {
        Self {
            name,
            least: bytes,
            most: Some(bytes),
            elastic: false,
        }
    }

    /// A holder that grows with the input's distinct identifiers: before the input is
    /// read it has no bound, and at least `bytes`.
    fn per_node(name: &'static str, bytes: u64) -> Self {
        Self {
            name,
            least: bytes,
            most: None,
            elastic: false,
        }
    }
}

/// A stage of a build: a moment of it whose holders are held together.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildStage {
    /// Its name: the phase it is.
    pub name: &'static str,
    /// Its holders.
    pub needs: Vec<BuildNeed>,
    /// The arrays its holders make, at most, that a page backend rounds up to its pages
    /// beyond what they reserve.
    pub arrays: u64,
    /// Whether the build holds it before its cut, the checkpoint where it has counted the
    /// input's distinct identifiers and the items of each node.
    pub before_cut: bool,
}

/// What a build of a sampled input holds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildNeeds {
    /// The stages in the order the build goes through them.
    pub stages: Vec<BuildStage>,
    /// The items the build sorts, 6 bytes each, or 30 with edge columns: the most of
    /// [`ITEMS`].
    pub working_bytes: u64,
    /// Adjacency entries the build writes: one item each, twice with the in-adjacency
    /// of a directed graph.
    pub entries: u64,
}

/// The holder of the items the build sorts.
pub const ITEMS: &str = "edge items";
/// The identifier dictionary's resident part.
const RESIDENT: &str = "identifier dictionary";
const DIGESTS: &str = "block digests";
const READING: &str = "text blocks in flight";
const MAPPED: &str = "mapped rows";
const SPILLS: &str = "spill buffers";
const LISTS: &str = "list buffers";
const COUNTS: &str = "item counts";
const INDEX: &str = "index";

/// The sizes a build's holders take, for its kind of item.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sizes {
    pub(super) costs: Costs,
    /// A mapped row.
    pub(super) row: u64,
    /// A thread's batch of spilled items.
    pub(super) batch: u64,
    /// The stored columns.
    pub(super) columns: usize,
}

impl Sizes {
    fn of<T: FromRow>(events: bool, columns: usize) -> Self {
        Self {
            costs: Costs::of::<T>(events, columns),
            row: cache_bytes_per_row::<T>(),
            batch: batch_bytes::<T>(1, &TUNING),
            columns,
        }
    }
}

/// The input as the build reads it in blocks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub(super) blocks: u64,
    pub(super) block_memory: u64,
    pub(super) piece_rows: u64,
    pub(super) rows: u64,
    /// How the budget's pages round a buffer the build reserves whole pages for.
    pub(super) rounding: Rounding,
    /// Whether the build may keep the mapped rows (`Tuning::cache_rows`).
    pub(super) cache_rows: bool,
}

impl Shape {
    /// The blocks read at once on `threads` threads.
    fn sets(&self, threads: usize) -> u64 {
        widen(threads).min(self.blocks)
    }

    /// The buffers of one block, with `pieces` bytes for the rows a piece maps to
    /// (`rows::InFlight`).
    fn set(&self, pieces: u64) -> u64 {
        self.block_memory + pieces + self.rounding.most(2)
    }

    /// The blocks the counting pass reads at once on `threads` threads, with the rows
    /// their pieces map to.
    fn reading(&self, threads: usize, sizes: Sizes) -> u64 {
        self.sets(threads)
            .saturating_mul(self.set(self.piece_rows * sizes.row))
    }

    /// The mapped rows of `sizes` that the counting pass keeps, when `left` bytes of the
    /// ledger are free beside its other holders (`rows::keeps_rows`).
    fn mapped(&self, sizes: Sizes, left: u64) -> u64 {
        let cache = self.rows.saturating_mul(sizes.row);
        if self.cache_rows && keeps_rows(cache, left) {
            let pieces = self.rows.div_ceil(self.piece_rows.max(1)) + self.blocks;
            cache + self.rounding.most(pieces)
        } else {
            0
        }
    }
}

/// What a build of `sample` with `options` holds within a ledger of `ledger` bytes,
/// stage by stage (`docs/ux-contract.md` § 3.6), before its input is read:
/// - `identifiers`: the dictionary's working set, given back once it is built;
/// - `counting`: the items of each node counted;
/// - `filling`: the counts given back for the index, the items sent to their buckets, in
///   memory or to spill files;
/// - `writing`: the blocks and the mapped rows given back, the lists finished.
///
/// The build holds the first two until its cut ([`Cut`]), where the rest is decided.
/// The built dictionary's resident part lives from the counts to the end, the index from
/// the cut.
/// The rows are kept mapped through the second pass when the ledger has room for them.
/// The holders that grow with the nodes have no bound before the input is read, and at
/// least the identifiers of the sample. The items are elastic: what the budget does not
/// hold goes to spill files, whose rounds only the cut knows: before it, one spill
/// file's buffer and each thread's batch. The in-adjacency of a directed graph is
/// counted in the entries only: its items (one per pair or per event) and the memory
/// left to sort them are not known before the out-adjacency is built.
#[must_use]
pub fn needs(sample: &Sample, options: &BuildOptions, ledger: u64) -> BuildNeeds {
    let sizes = if sample.edge_columns {
        // At most four stored columns (`duplicates="sum"` with a weight and a time).
        Sizes::of::<Tagged>(true, 4)
    } else {
        Sizes::of::<u32>(true, 0)
    };
    let shape = Shape {
        blocks: sample.blocks,
        block_memory: sample.block_memory,
        piece_rows: sample.piece_rows,
        rows: sample.rows,
        // The planner rounds every array of a plan.
        rounding: Rounding::NONE,
        cache_rows: TUNING.cache_rows,
    };
    let (threads, directed) = (options.threads.get(), options.graph.directed);
    let nodes = sample.distinct;
    let integers = options.ids.kind != Some(KeyKind::Bytes);
    let largest = sample.largest.filter(|_| integers);
    // The sample is the input when it is the only block.
    let resident = resident_least(nodes, largest, sample.blocks <= 1);
    let dictionary = BuildNeed::per_node(RESIDENT, resident);
    let digests = sample.blocks.saturating_mul(8);
    let counts = ItemCounts::bytes_for(nodes, directed);
    let index = BuildNeed::per_node(INDEX, nodes.saturating_mul(INDEX_BYTES));
    let beside = digests + resident + shape.reading(threads, sizes) + counts;
    let mapped = shape.mapped(sizes, ledger.saturating_sub(beside));
    let working = BuildNeed {
        name: RESIDENT,
        least: DICTIONARY_BYTES,
        most: None,
        elastic: true,
    };
    let [identifiers, mut counting, mut filling, mut writing] = before(
        &shape,
        sizes,
        threads,
        Through {
            digests,
            read: shape.sets(threads).saturating_mul(shape.set(0)),
            working,
            dictionary,
            mapped: [mapped; 2],
        },
    );
    counting.needs.push(BuildNeed::per_node(COUNTS, counts));
    counting.arrays += 2;
    let items = sample.rows.saturating_mul(if directed { 1 } else { 2 });
    let working_bytes = items.saturating_mul(sizes.costs.item);
    filling.needs.extend([
        index,
        BuildNeed::exact(SPILLS, widen(threads) * sizes.batch + SPILL_BUFFER),
        BuildNeed {
            name: ITEMS,
            least: 0,
            most: Some(working_bytes),
            elastic: true,
        },
    ]);
    filling.arrays += 2 + widen(threads);
    writing
        .needs
        .extend([index, BuildNeed::exact(LISTS, list_buffers(sizes.columns))]);
    writing.arrays += 3;
    BuildNeeds {
        stages: vec![identifiers, counting, filling, writing],
        working_bytes,
        entries: items.saturating_mul(if directed && options.in_adjacency {
            2
        } else {
            1
        }),
    }
}

/// What a build holds through its first stages: the digests, the blocks the dictionary
/// reads, its working set while it is built and its resident part once it is, and the
/// mapped rows while the items are counted and while they are sent to their buckets.
struct Through {
    digests: u64,
    read: u64,
    working: BuildNeed,
    dictionary: BuildNeed,
    mapped: [u64; 2],
}

/// The stages of a build of `shape` on `threads` threads with what it holds `through`
/// them; each of the last three to be completed with the holders of the items.
fn before(shape: &Shape, sizes: Sizes, threads: usize, through: Through) -> [BuildStage; 4] {
    let Through {
        digests,
        read,
        working,
        dictionary,
        mapped,
    } = through;
    let sets = shape.sets(threads);
    let digests = BuildNeed::exact(DIGESTS, digests);
    let reading = BuildNeed::exact(READING, shape.reading(threads, sizes));
    // A block of mapped rows for each piece and each block (`Rows::new`), and the
    // digests and the dictionary: the arrays a page backend rounds.
    let maps = |mapped| {
        if mapped > 0 {
            shape.rows.div_ceil(shape.piece_rows.max(1)) + shape.blocks
        } else {
            0
        }
    };
    let stage = |name, needs, arrays, before_cut| BuildStage {
        name,
        needs,
        arrays,
        before_cut,
    };
    let [counted, filled] = mapped;
    [
        stage(
            "identifiers",
            vec![BuildNeed::exact(READING, read), digests, working],
            sets + 1,
            true,
        ),
        stage(
            "counting",
            vec![
                reading,
                digests,
                dictionary,
                BuildNeed::exact(MAPPED, counted),
            ],
            sets + maps(counted) + 3,
            true,
        ),
        stage(
            "filling",
            vec![
                reading,
                digests,
                dictionary,
                BuildNeed::exact(MAPPED, filled),
            ],
            sets + maps(filled) + 1,
            false,
        ),
        stage("writing", vec![digests, dictionary], 1, false),
    ]
}

/// What a build counted at its cut, its checkpoint (`docs/ux-contract.md` P-22): the
/// input's distinct identifiers, its rows and the items of each node, and what its
/// ledger held then. From these its holders are known exactly, as its own rules give
/// them for any budget ([`needs`](Self::needs)).
pub struct Cut<'a> {
    pub(super) counts: &'a ItemCounts,
    pub(super) nodes: u32,
    pub(super) shape: Shape,
    pub(super) sizes: Sizes,
    pub(super) text_bytes: u64,
    pub(super) events: bool,
    pub(super) directed: bool,
    pub(super) in_adjacency: bool,
    /// The columns the transposition reads, when the in-adjacency follows.
    pub(super) transposition: Option<u64>,
    pub(super) tuning: Tuning,
    /// What the ledger held at the cut for the digests, the dictionary's resident part
    /// and the item counts; what was free; and the ledger in all.
    pub(super) held: Held,
}

/// What a build does at its cut with the rows its counting pass mapped and kept
/// ([`Progress::checkpoint`](super::Progress::checkpoint)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappedRows {
    /// It keeps them, if it kept them, for the pass that sends the items to their
    /// buckets.
    Keep,
    /// It gives them back: that pass reads the text again, and the room goes to the
    /// items.
    GiveBack,
}

/// What a build's ledger holds at its cut that does not depend on its budget or its
/// threads, what was free, and the ledger in all.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    pub(super) ledger: u64,
    pub(super) digests: u64,
    pub(super) dictionary: u64,
    pub(super) counts: u64,
    pub(super) available: u64,
}

impl std::fmt::Debug for Cut<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cut")
            .field("nodes", &self.nodes)
            .field("rows", &self.shape.rows)
            .field("held", &self.held)
            .finish_non_exhaustive()
    }
}

impl Cut<'_> {
    /// The input's distinct identifiers.
    #[must_use]
    pub fn nodes(&self) -> u32 {
        self.nodes
    }

    /// Whether the in-adjacency follows: a transposition whose own cut (its items, one per
    /// pair of the out-adjacency) is made once the out-adjacency is written.
    #[must_use]
    pub fn in_adjacency(&self) -> bool {
        self.directed && self.in_adjacency
    }

    /// Bytes free in the build's ledger at the cut.
    #[must_use]
    pub fn available(&self) -> u64 {
        self.held.available
    }

    /// What the build of this input holds on `threads` threads within a ledger of
    /// `ledger` bytes, stage by stage, as [`needs`](crate::build::needs()) but from what
    /// was counted: every holder is exact, and the cut of the items is the one the build
    /// makes in that ledger, with the spill buffers it reserves, once it has done with
    /// the mapped rows what `rows` says. The dictionary's working set is the room it was
    /// built in, the ledger less the digests: it splits its work by what that room
    /// leaves, so it is known to work in it, also on fewer threads, but not in less.
    ///
    /// # Panics
    ///
    /// Never: the build made its own cut of these counts before it gave them, and a cut
    /// fails only on counts, never on a budget.
    #[must_use]
    pub fn needs(&self, threads: usize, ledger: u64, rows: MappedRows) -> BuildNeeds {
        let (shape, sizes, held) = (&self.shape, self.sizes, self.held);
        let counts = ItemCounts::bytes_for(u64::from(self.nodes), self.directed);
        let beside = held.digests + held.dictionary + shape.reading(threads, sizes) + counts;
        let counted = shape.mapped(sizes, ledger.saturating_sub(beside));
        let mapped = match rows {
            MappedRows::Keep => counted,
            MappedRows::GiveBack => 0,
        };
        // The blocks the dictionary reads are given back before it builds its parts.
        let working = held.ledger.saturating_sub(held.digests);
        let [identifiers, mut counting, mut filling, mut writing] = before(
            shape,
            sizes,
            threads,
            Through {
                digests: held.digests,
                read: 0,
                working: BuildNeed::exact(RESIDENT, working),
                dictionary: BuildNeed::exact(RESIDENT, held.dictionary),
                mapped: [counted, mapped],
            },
        );
        let index = BuildNeed::exact(INDEX, INDEX_BYTES * u64::from(self.nodes));
        counting.needs.push(BuildNeed::exact(COUNTS, held.counts));
        // The cut, in what the ledger has left once the item counts are given back.
        let sets = shape.sets(threads);
        let pieces = shape.piece_rows * sizes.row;
        let reading = ledger.saturating_sub(
            held.digests + held.dictionary + index.least + mapped + shape.reading(threads, sizes),
        );
        let pages = self.text_bytes + pieces + shape.rounding.most(2);
        let work = Work {
            reading,
            after: reading + sets * pages + mapped,
            batches: widen(threads) * sizes.batch,
            lists: list_buffers(sizes.columns),
            transposition: self.transposition,
            rounding: shape.rounding,
        };
        let cut = Layout::cut(
            self.counts.values().into_iter().flatten(),
            self.nodes,
            usize::try_from(shape.blocks).unwrap_or(usize::MAX),
            work,
            (self.events, sizes.costs),
            &self.tuning,
            threads,
        )
        .expect("the build made a cut of these counts")
        .holders();
        filling.needs.extend([
            index,
            BuildNeed::exact(SPILLS, cut.spill),
            BuildNeed::exact(ITEMS, cut.items),
        ]);
        writing.needs.extend([
            index,
            // The heap of the blocks' rows, which the cut does not count as given back.
            BuildNeed::exact(READING, sets * (shape.set(pieces) - pages)),
            BuildNeed::exact(LISTS, cut.lists),
            BuildNeed::exact("lists being finished", cut.finishing),
        ]);
        // The dictionary's room is a part of the ledger, and what the ledger held at the
        // cut, the blocks in flight and the mapped rows have their pages already: the
        // arrays left are the resident items, each thread's batch, and the reader of a
        // spill file.
        let mut stages = [identifiers, counting, filling, writing];
        for (stage, arrays) in stages.iter_mut().zip([0, 0, 2 + widen(threads), 3]) {
            stage.arrays = arrays;
        }
        let items = self.counts_total();
        BuildNeeds {
            stages: stages.into(),
            working_bytes: items.saturating_mul(sizes.costs.item),
            entries: items.saturating_mul(if self.directed && self.in_adjacency {
                2
            } else {
                1
            }),
        }
    }

    /// The items of every node together.
    fn counts_total(&self) -> u64 {
        self.counts
            .values()
            .into_iter()
            .flatten()
            .map(u64::from)
            .sum()
    }
}

/// The items a build holds in memory when `room` bytes of its ledger are left beside
/// the other holders of `filling`, as `Layout::cut` cuts them: a sixteenth is kept free
/// of every plan, a quarter of the rest finishes a round, and the rest holds items.
#[must_use]
pub fn resident_bytes(room: u64) -> u64 {
    let work = room - (room >> SLACK_SHIFT);
    work - work / 4
}
