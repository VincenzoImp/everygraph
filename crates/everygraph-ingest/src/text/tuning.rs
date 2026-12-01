// SPDX-License-Identifier: Apache-2.0 OR MIT

/// Sizes that tests shrink to reach every boundary case with small inputs
/// (`crate::hooks`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// Plain-text chunk; a multiple of the page size in production.
    pub chunk: usize,
    /// Read past the end of a chunk in steps of this many bytes.
    pub step: usize,
    /// Decompressed text is parsed this many bytes at a time.
    pub window: usize,
    /// Pieces of a window parsed in parallel.
    pub piece: usize,
    /// Longest valid line.
    pub max_line: usize,
    /// Most rows of a piece of a block ([`TextReader::read_block_into`](super::TextReader::read_block_into)).
    pub piece_rows: usize,
    /// Compressed bytes of zstd frames decoded in parallel at once.
    pub zstd_group: u64,
}

/// The sizes of a product build.
pub(crate) const TUNING: Tuning = Tuning {
    chunk: 4 << 20,
    step: 64 << 10,
    window: 32 << 20,
    piece: 4 << 20,
    max_line: 1 << 20,
    // With two 8-byte ids, the rows of a piece take 512 KiB.
    piece_rows: 1 << 15,
    zstd_group: 16 << 20,
};
