// SPDX-License-Identifier: Apache-2.0 OR MIT

/// Sizes that tests shrink to reach many buckets, rounds and segments with small
/// inputs (`crate::hooks`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// `log2` of the rows of a segment of the bucket columns.
    pub segment_bits: u32,
    /// The most nodes of a bucket: at most 2^16, for 16-bit local sources.
    pub bucket_nodes: u32,
    /// Items a block gathers before it writes them to the spill files.
    pub spill_batch: usize,
    /// The most items held in memory, whatever the budget allows.
    pub resident_items: u64,
    /// Whether the mapped rows may be kept between passes.
    pub cache_rows: bool,
    /// Entries of the out-lists the transposition reads at least per block.
    pub transpose_block: u64,
}

/// The sizes of a product build.
pub(crate) const TUNING: Tuning = Tuning {
    segment_bits: 28,
    bucket_nodes: 1 << 16,
    spill_batch: 1 << 16,
    resident_items: u64::MAX,
    cache_rows: true,
    transpose_block: 1 << 18,
};
