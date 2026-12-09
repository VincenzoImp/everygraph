// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The text reader on untrusted bytes: it must never panic, and a frame's
//! declared size must not become an allocation (`docs/research/sota-testing.md`,
//! challenge 10). Run with `-malloc_limit_mb=64` (tools/fuzz.sh does), so that one
//! allocation of a zstd frame's 128 MiB window fails the run.
//!
//! The first byte picks the mode:
//! - 0: the rest is the input, plain or compressed as its magic says;
//! - 1: the rest is wrapped in a gzip member;
//! - 2: the rest is cut into up to four zstd frames of raw blocks, each declaring the
//!   window that the next byte encodes (`0x88` is 128 MiB, the largest the decoder
//!   accepts).

use std::io::Write;

use everygraph_core::{MemorySource, Pages};
use everygraph_fuzz_harness::{Linear, Outcome, Target};
use everygraph_ingest::text::{TextOptions, TextReader};

pub const TARGET: Target = Target {
    name: "text",
    run,
    // Work: lines read, over both passes. A zstd block of 4 bytes (an RLE block) may
    // decode to 128 KiB, a line per byte (RFC 8878 § 3.1.1.2), and DEFLATE expands less.
    // Heap: at most the reader's tuned buffers whatever the input (`TUNING` in
    // `text/tuning.rs`: a 32 MiB window, 4 MiB chunks), plus what a parallel group decodes
    // to, up to 16 × the compressed size and 64 KiB per frame of 9 bytes or more
    // (`expansion_cap` in `text/decompress.rs`). A frame whose blocks declare more
    // literals than a block holds gets no decoder (corpus entry 89775e72…, three such
    // frames), nor one that declares more sequences (corpus entry 9dbf6a76…). The bound
    // has no term for what the decoder of a frame holds while it runs, one decoder per
    // thread: about 1.05 MB for the 43,690 sequences that a block of a few bytes may
    // declare (3 bytes or more each in 128 KiB; `ruzstd`'s list of them grows by
    // doubling), whatever the frame decodes to. An input of many such frames stays under
    // it only while the threads are few.
    work: Linear {
        per_byte: 1 << 16,
        fixed: 1 << 16,
    },
    heap: Linear {
        per_byte: 8192,
        fixed: 40 << 20,
    },
    file: None,
};

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// zstd frames (RFC 8878 § 3.1.1): magic, a frame header with a window descriptor and
/// no content size, then raw blocks of at most 255 bytes, the last one marked.
fn zstd(bytes: &[u8]) -> Vec<u8> {
    let Some((&shape, rest)) = bytes.split_first() else {
        return Vec::new();
    };
    let frames = usize::from(shape % 4) + 1;
    let mut out = Vec::new();
    for (i, piece) in rest.chunks(rest.len().div_ceil(frames).max(1)).enumerate() {
        let Some((&window, content)) = piece.split_first() else {
            continue;
        };
        out.extend_from_slice(&[0x28, 0xb5, 0x2f, 0xfd, 0x00, window]);
        let blocks: Vec<&[u8]> = content.chunks(255).collect();
        for (j, block) in blocks.iter().enumerate() {
            let last = u32::from(j + 1 == blocks.len());
            let header = last | (block.len() as u32) << 3;
            out.extend_from_slice(&header.to_le_bytes()[..3]);
            out.extend_from_slice(block);
        }
        if blocks.is_empty() {
            out.extend_from_slice(&[1, 0, 0]);
        }
        // A skippable frame between some frames, as `pzstd` writes.
        if i % 2 == 1 {
            out.extend_from_slice(&[0x50, 0x2a, 0x4d, 0x18, 0, 0, 0, 0]);
        }
    }
    out
}

fn run(bytes: &[u8], seen: &mut Outcome) {
    let Some((&mode, rest)) = bytes.split_first() else {
        return;
    };
    let input = match mode % 3 {
        0 => rest.to_vec(),
        1 => gzip(rest),
        _ => zstd(rest),
    };
    let Ok(reader) = TextReader::open(MemorySource::new(input), &TextOptions::default()) else {
        return;
    };
    // A second pass must give the same rows: a `ByteSource` is re-readable.
    let first = reader.read(|batch| batch.len()).map(|o| o.summary);
    let second = reader.read(|batch| batch.len()).map(|o| o.summary);
    for summary in [&first, &second].into_iter().flatten() {
        seen.work(usize::try_from(summary.lines).unwrap_or(usize::MAX));
    }
    seen.see(&first);
    assert_eq!(first.as_ref().ok(), second.as_ref().ok());
    // Plain text block by block, piece by piece, as a build reads it: the same counts.
    if let Ok(Some(blocks)) = reader.blocks() {
        let mut buffers = reader.block_buffers(Pages::HEAP);
        let tallies: Option<Vec<_>> = (0..blocks)
            .map(|b| {
                reader
                    .read_block_into(b, &mut buffers)
                    .ok()
                    .map(|p| p.tally())
            })
            .collect();
        let by_blocks = tallies.map(|t| reader.summarize(t));
        if let (Some(Ok(by_blocks)), Ok(first)) = (by_blocks, &first) {
            assert_eq!(&by_blocks, first);
        }
    }
}
