// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a build holds, stage by stage, from a sample of its input, by the rules the build
//! itself applies: the holders the planner plans a build with
//! (`everygraph_engine::planner::build`, `docs/ux-contract.md` § 3.6, `holders`).

use std::cmp::Ordering;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use everygraph_core::{ByteSource, widen};

use super::columns::{FromRow, Tagged};
use super::layout::Costs;
use super::lists::{list_buffers, spill_buffers};
use super::rows::{cache_bytes_per_row, in_flight_bytes, keeps_rows};
use super::{BuildOptions, SLACK_SHIFT, TUNING};
use crate::ids::{KeyKind, resident_least};
use crate::text::{Ids, TextError, TextReader};

/// The identifier dictionary: its working set while it is built, then its resident part.
const DICTIONARY: &str = "identifier dictionary";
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
}

/// A stage of a build: a moment of it whose holders are held together.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildStage {
    /// Its name: the phase it is.
    pub name: &'static str,
    /// Its holders.
    pub needs: Vec<BuildNeed>,
    /// The arrays its holders make, at most: a page backend rounds each up to its pages.
    pub arrays: u64,
}

/// What a build of a sampled input holds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildNeeds {
    /// The stages in the order the build goes through them.
    pub stages: Vec<BuildStage>,
    /// The items the build sorts, 6 bytes each, or 30 with edge columns: the most of
    /// [`ITEMS`], which spills what the budget does not hold.
    pub working_bytes: u64,
    /// Adjacency entries the build writes: one item each, twice with the in-adjacency
    /// of a directed graph.
    pub entries: u64,
}

/// The holder of the items the build sorts.
pub const ITEMS: &str = "edge items";

/// What a build of `sample` with `options` holds within a ledger of `ledger` bytes,
/// stage by stage (`docs/ux-contract.md` § 3.6):
/// - `identifiers`: the dictionary's working set, given back once it is built;
/// - `counting`: the items of each node counted, and the index made beside the counts;
/// - `filling`: the counts given back, the items sent to their buckets, in memory or to
///   spill files;
/// - `writing`: the blocks and the mapped rows given back, the lists finished.
///
/// The built dictionary's resident part and the index live from the counts to the end.
/// The rows are kept mapped through the second pass when the ledger has room for them.
/// The holders that grow with the nodes have no bound before the input is read, and at
/// least the identifiers of the sample; the build refuses, before it writes anything, a
/// budget that cannot hold them. The items are elastic: what the budget does not hold
/// goes to spill files. The in-adjacency of a directed graph is counted in the entries
/// only: its items (one per pair or per event) and the memory left to sort them are not
/// known before the out-adjacency is built.
#[must_use]
pub fn needs(sample: &Sample, options: &BuildOptions, ledger: u64) -> BuildNeeds {
    if sample.edge_columns {
        // At most four stored columns (`duplicates="sum"` with a weight and a time).
        needs_for::<Tagged>(sample, options, ledger, 4)
    } else {
        needs_for::<u32>(sample, options, ledger, 0)
    }
}

fn needs_for<T: FromRow>(
    sample: &Sample,
    options: &BuildOptions,
    ledger: u64,
    columns: usize,
) -> BuildNeeds {
    let (threads, directed) = (options.threads.get(), options.graph.directed);
    let blocks = usize::try_from(sample.blocks).unwrap_or(usize::MAX);
    let in_flight =
        |piece_bytes| in_flight_bytes(threads, blocks, sample.block_memory, piece_bytes);
    // The blocks' digests (`rows::Fingerprints`) live through the whole build.
    let digests = BuildNeed::exact("block digests", sample.blocks.saturating_mul(8));
    let items = sample.rows.saturating_mul(if directed { 1 } else { 2 });
    let working_bytes = items.saturating_mul(Costs::of::<T>(true, columns).item);
    // A node of the sample at least, each.
    let nodes = sample.distinct;
    let per_node = |name, bytes: u64| BuildNeed {
        name,
        least: bytes,
        most: None,
        elastic: false,
    };
    // The sample is the input when it is the only block.
    let integers = options.ids.kind != Some(KeyKind::Bytes);
    let largest = sample.largest.filter(|_| integers);
    let dictionary = per_node(
        DICTIONARY,
        resident_least(nodes, largest, sample.blocks <= 1),
    );
    // A count (`rows::ItemCounts`), and on a directed graph a bit for the isolates.
    let counts = nodes.saturating_mul(4) + if directed { nodes.div_ceil(64) * 8 } else { 0 };
    // A degree and a record end (`IndexBuilder`).
    let index = nodes.saturating_mul(12);
    // The blocks being read, with the rows each piece maps to.
    let pieces = sample.piece_rows.saturating_mul(cache_bytes_per_row::<T>());
    let reading = BuildNeed::exact("text blocks in flight", in_flight(pieces));
    // The rows mapped once are kept for the next passes when the ledger leaves room for
    // them beside the dictionary (`rows::keeps_rows`).
    let cache = sample.rows.saturating_mul(cache_bytes_per_row::<T>());
    let left = ledger.saturating_sub(digests.least + dictionary.least);
    let kept = TUNING.cache_rows && keeps_rows(cache, left);
    let mapped = BuildNeed::exact("mapped rows", if kept { cache } else { 0 });
    // Arrays: a text buffer for each block in flight; a block of mapped rows for each
    // piece and each block (`Rows::new`); one for the dictionary's resident part, the
    // counts and the isolates, each part of the index, each thread's batch of spilled
    // items, and the reader of a spill file. Smaller buffers are never rounded.
    let sets = widen(threads).min(sample.blocks);
    let maps = if kept {
        sample.rows.div_ceil(sample.piece_rows.max(1)) + sample.blocks
    } else {
        0
    };
    BuildNeeds {
        stages: vec![
            BuildStage {
                name: "identifiers",
                needs: vec![
                    BuildNeed::exact("text blocks in flight", in_flight(0)),
                    digests,
                    BuildNeed {
                        name: DICTIONARY,
                        least: DICTIONARY_BYTES,
                        most: None,
                        elastic: true,
                    },
                ],
                arrays: sets + 1,
            },
            BuildStage {
                name: "counting",
                needs: vec![
                    reading,
                    digests,
                    dictionary,
                    mapped,
                    per_node("item counts and index", counts + index),
                ],
                arrays: sets + maps + 5,
            },
            BuildStage {
                name: "filling",
                needs: vec![
                    reading,
                    digests,
                    dictionary,
                    mapped,
                    per_node("index", index),
                    BuildNeed::exact("spill buffers", spill_buffers::<T>(threads, &TUNING)),
                    BuildNeed {
                        name: ITEMS,
                        least: 0,
                        most: Some(working_bytes),
                        elastic: true,
                    },
                ],
                arrays: sets + maps + 3 + widen(threads),
            },
            BuildStage {
                name: "writing",
                needs: vec![
                    digests,
                    dictionary,
                    per_node("index", index),
                    BuildNeed::exact("list buffers", list_buffers(columns)),
                ],
                arrays: 4,
            },
        ],
        working_bytes,
        entries: items.saturating_mul(if directed && options.in_adjacency {
            2
        } else {
            1
        }),
    }
}

/// The items a build holds in memory when `room` bytes of its ledger are left beside
/// the other holders of `filling`, as `Layout::new` cuts them: a sixteenth is kept free
/// of every plan, a quarter of the rest finishes a round, and the rest holds items.
#[must_use]
pub fn resident_bytes(room: u64) -> u64 {
    let work = room - (room >> SLACK_SHIFT);
    work - work / 4
}
