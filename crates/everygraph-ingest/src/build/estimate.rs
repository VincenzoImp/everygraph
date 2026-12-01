// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a build will need, from a sample of its input, by the rules the build itself
//! applies (`docs/ux-contract.md` § 3, the plan before any work).

use everygraph_core::{ByteSource, widen};

use super::columns::{FromRow, Tagged};
use super::layout::Costs;
use super::lists::fixed_bytes;
use super::rows::{cache_bytes_per_row, in_flight_bytes};
use super::{BuildOptions, Regime, SLACK_SHIFT, TUNING};
use crate::text::{TextError, TextReader};

/// The identifier dictionary's smallest working set: the table of its dense bitmap
/// (65,536 segment slots) and one worker's base, rounded up.
const DICTIONARY_BYTES: u64 = 2 << 20;
/// Output bytes per adjacency entry. A placeholder of the cost model, not a measurement
/// of this input: `docs/spec/eg-adjacency.md` § 7 gives 2.0–2.9 for four social graphs.
const OUTPUT_BYTES_PER_ENTRY: u64 = 3;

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
        let rows = widen(reader.read_block(0)?.0.len());
        let blocks = widen(blocks);
        Ok(Some(Self::new(reader, rows.saturating_mul(blocks), blocks)))
    }
}

/// What a build of a sampled input will need under a budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Estimate {
    /// In memory, or with spills.
    pub regime: Regime,
    /// The items the build sorts, 6 bytes each, or 30 with edge columns
    /// (`regime.working_bytes`).
    pub working_bytes: u64,
    /// The smallest budget that can hold the blocks in flight, their digests and the fixed
    /// buffers; a budget below it is refused before any work.
    pub smallest_budget: u64,
    /// The most memory the build will hold.
    pub peak_bytes: u64,
    /// Bytes spilled to scratch files.
    pub scratch_bytes: u64,
    /// Bytes of the graph file.
    pub output_bytes: u64,
}

/// What a build of `sample` with `options` will need under `budget` bytes. The
/// per-node state is left out: the number of nodes is not known before the input is
/// read, and the build refuses, before it writes anything, a budget that cannot hold it.
/// So the build holds no more items in memory than this estimate says, and spills no
/// less. The in-adjacency of a directed graph is counted in the output only: its items
/// (one per pair or per event) and the memory left to sort them are not known before
/// the out-adjacency is built, so what it spills may be anything from nothing up.
#[must_use]
pub fn estimate(sample: &Sample, options: &BuildOptions, budget: u64) -> Estimate {
    if sample.edge_columns {
        // At most four stored columns (`duplicates="sum"` with a weight and a time).
        estimate_for::<Tagged>(sample, options, budget, 4)
    } else {
        estimate_for::<u32>(sample, options, budget, 0)
    }
}

fn estimate_for<T: FromRow>(
    sample: &Sample,
    options: &BuildOptions,
    budget: u64,
    columns: usize,
) -> Estimate {
    let (threads, directed) = (options.threads, options.graph.directed);
    // The blocks being read, as the passes after the dictionary hold them: with the rows
    // each piece maps to.
    let in_flight = in_flight_bytes(
        threads.get(),
        usize::try_from(sample.blocks).unwrap_or(usize::MAX),
        sample.block_memory,
        sample.piece_rows.saturating_mul(cache_bytes_per_row::<T>()),
    );
    // The blocks' digests (`rows::Fingerprints`) live through the whole build.
    let digests = sample.blocks.saturating_mul(8);
    let held = in_flight + fixed_bytes::<T>(threads.get(), &TUNING, columns) + digests;
    let smallest_budget = held + DICTIONARY_BYTES;
    let items = sample.rows.saturating_mul(if directed { 1 } else { 2 });
    let adjacencies = if directed && options.in_adjacency {
        2
    } else {
        1
    };
    let working_bytes = items.saturating_mul(Costs::of::<T>(true, columns).item);
    // The dictionary's working set is given back before the items are counted.
    let available = budget.saturating_sub(held);
    let work = available - (available >> SLACK_SHIFT);
    // As `Layout::new`: a quarter of the work finishes a round; the rest holds items.
    let resident = work - work / 4;
    let regime = if working_bytes <= resident {
        Regime::InMemory
    } else {
        Regime::OnDisk
    };
    Estimate {
        regime,
        working_bytes,
        smallest_budget,
        peak_bytes: (held + working_bytes.min(resident) + work / 4).min(budget),
        scratch_bytes: working_bytes.saturating_sub(resident),
        output_bytes: items.saturating_mul(OUTPUT_BYTES_PER_ENTRY * adjacencies),
    }
}
