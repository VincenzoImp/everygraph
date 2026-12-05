// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a build holds, stage by stage, from a sample of its input, by the rules the build
//! itself applies: the holders the planner plans a build with
//! (`everygraph_engine::planner::build`, `docs/ux-contract.md` § 3.6, `holders`).

use std::collections::HashSet;

use everygraph_core::{ByteSource, widen};

use super::columns::{FromRow, Tagged};
use super::layout::Costs;
use super::lists::fixed_bytes;
use super::rows::{cache_bytes_per_row, in_flight_bytes};
use super::{BuildOptions, SLACK_SHIFT, TUNING};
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
        let (batch, _) = reader.read_block(0)?;
        let rows = widen(batch.len());
        let distinct = match (&batch.source, &batch.target) {
            (Ids::Integer(s), Ids::Integer(t)) => s.iter().chain(t).collect::<HashSet<_>>().len(),
            (Ids::Signed(s), Ids::Signed(t)) => s.iter().chain(t).collect::<HashSet<_>>().len(),
            (Ids::String(s), Ids::String(t)) => {
                s.iter().chain(t.iter()).collect::<HashSet<_>>().len()
            }
            _ => 0,
        };
        let blocks = widen(blocks);
        Ok(Some(Self {
            distinct: widen(distinct),
            ..Self::new(reader, rows.saturating_mul(blocks), blocks)
        }))
    }
}

/// A holder of a build's memory, as the build reserves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Need {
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

impl Need {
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
pub struct Stage {
    /// Its name: the phase it is.
    pub name: &'static str,
    /// Its holders.
    pub needs: Vec<Need>,
}

/// What a build of a sampled input holds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Needs {
    /// The stages in the order the build goes through them.
    pub stages: Vec<Stage>,
    /// The items the build sorts, 6 bytes each, or 30 with edge columns: the most of
    /// [`ITEMS`], which spills what the budget does not hold.
    pub working_bytes: u64,
    /// Adjacency entries the build writes: one item each, twice with the in-adjacency
    /// of a directed graph.
    pub entries: u64,
}

/// The holder of the items the build sorts.
pub const ITEMS: &str = "edge items";
/// The holder of the per-node state, whose size the distinct identifiers give.
pub const PER_NODE: &str = "item counts and index";

/// What a build of `sample` with `options` holds, stage by stage (`docs/ux-contract.md`
/// § 3.6): the dictionary (phases `reading` and `identifiers`), whose working set is
/// given back before the items are counted, then the lists (`building`). The items are
/// elastic: what the budget does not hold goes to spill files. The per-node state has no
/// bound before the input is read, and at least the identifiers of the sample; the build
/// refuses, before it writes anything, a budget that cannot hold it. The in-adjacency of a directed graph is counted in the entries
/// only: its items (one per pair or per event) and the memory left to sort them are not
/// known before the out-adjacency is built.
#[must_use]
pub fn needs(sample: &Sample, options: &BuildOptions) -> Needs {
    if sample.edge_columns {
        // At most four stored columns (`duplicates="sum"` with a weight and a time).
        needs_for::<Tagged>(sample, options, 4)
    } else {
        needs_for::<u32>(sample, options, 0)
    }
}

fn needs_for<T: FromRow>(sample: &Sample, options: &BuildOptions, columns: usize) -> Needs {
    let (threads, directed) = (options.threads.get(), options.graph.directed);
    let blocks = usize::try_from(sample.blocks).unwrap_or(usize::MAX);
    let in_flight =
        |piece_bytes| in_flight_bytes(threads, blocks, sample.block_memory, piece_bytes);
    // The blocks' digests (`rows::Fingerprints`) live through the whole build.
    let digests = Need::exact("block digests", sample.blocks.saturating_mul(8));
    let items = sample.rows.saturating_mul(if directed { 1 } else { 2 });
    let working_bytes = items.saturating_mul(Costs::of::<T>(true, columns).item);
    let dictionary = Need {
        name: "identifier dictionary",
        least: DICTIONARY_BYTES,
        most: None,
        elastic: true,
    };
    // While the items are counted and cut: a count and an index entry (a degree and a
    // record end) per node, and on a directed graph a bit per node for the isolates. The
    // nodes are at least the identifiers the sample holds.
    let per_node = Need {
        name: PER_NODE,
        least: sample.distinct.saturating_mul(4 + 12)
            + if directed {
                sample.distinct.div_ceil(64) * 8
            } else {
                0
            },
        most: None,
        elastic: false,
    };
    let sorted = Need {
        name: ITEMS,
        least: 0,
        most: Some(working_bytes),
        elastic: true,
    };
    let pieces = sample.piece_rows.saturating_mul(cache_bytes_per_row::<T>());
    Needs {
        stages: vec![
            Stage {
                name: "identifiers",
                needs: vec![
                    Need::exact("text blocks in flight", in_flight(0)),
                    digests,
                    dictionary,
                ],
            },
            Stage {
                name: "building",
                needs: vec![
                    // The blocks being read, with the rows each piece maps to.
                    Need::exact("text blocks in flight", in_flight(pieces)),
                    digests,
                    Need::exact(
                        "spill and list buffers",
                        fixed_bytes::<T>(threads, &TUNING, columns),
                    ),
                    per_node,
                    sorted,
                ],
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
/// the other holders of `building`, as `Layout::new` cuts them: a sixteenth is kept free
/// of every plan, a quarter of the rest finishes a round, and the rest holds items.
#[must_use]
pub fn resident_bytes(room: u64) -> u64 {
    let work = room - (room >> SLACK_SHIFT);
    work - work / 4
}
