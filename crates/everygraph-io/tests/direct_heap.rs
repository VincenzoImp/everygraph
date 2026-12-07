// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The bounce buffers of direct reads and writes are not heap: reads and writes that
//! are not aligned, on 1 and on 16 threads, leave what the process allocates beyond its
//! ledger where it was (#416). `Heap` is the global allocator of this test binary, and
//! the binary holds one test, so that no other test allocates meanwhile.

#![forbid(unsafe_code)]
#![allow(
    clippy::disallowed_methods,
    reason = "test code sizes its buffers directly"
)]

#[path = "support/scratch.rs"]
mod scratch_dir;

use everygraph_core::{ByteSource, SEGMENT_ALIGN, untracked};
use everygraph_io::{BlockWriter, FileSource, Heap, LARGE_BLOCK};
use scratch_dir::scratch;

#[global_allocator]
static HEAP: Heap = Heap;

const MIB: usize = 1 << 20;

/// Bytes each thread reads, and writes, per call: more than a bounce buffer holds.
const PIECE: usize = 300 << 10;

/// What a fresh measure sees while one mapped block of `MIB` bytes is held: the bytes
/// allocated now beyond the ledger, plus `MIB` (as in `tests/heap.rs`).
fn now() -> u64 {
    let measure = untracked::Measure::start();
    let block = std::hint::black_box(vec![1_u8; MIB]);
    let seen = measure.peak().expect("Heap counts");
    drop(block);
    seen - MIB as u64
}

fn byte(i: usize) -> u8 {
    u8::try_from(i % 251).unwrap()
}

#[test]
fn direct_reads_and_writes_bounce_without_heap() {
    let dir = scratch("direct-heap");
    let len = 16 * PIECE + 777;
    let data: Vec<u8> = (0..len).map(byte).collect();
    std::fs::write(dir.join("in"), &data).unwrap();
    let source = FileSource::open_direct(dir.join("in")).unwrap();
    if !source.is_direct() {
        // No direct I/O on this file system: no bounce buffer to measure.
        return;
    }
    for threads in [1, 16] {
        let writer = BlockWriter::create(dir.join("out"), (16 * PIECE) as u64, true).unwrap();
        // Each thread's buffer, made before the measure; one byte more, so that its
        // second byte on is not aligned in memory.
        let mut buffers: Vec<Vec<u8>> = (0..threads).map(|_| vec![0; PIECE + 1]).collect();
        let before = now();
        let measure = untracked::Measure::start();
        std::thread::scope(|s| {
            for (t, buffer) in buffers.iter_mut().enumerate() {
                let (source, writer, data) = (&source, &writer, &data);
                s.spawn(move || {
                    let piece = &mut buffer[1..];
                    // An offset that is not aligned, and one whose read ends the file.
                    for at in [t * PIECE + 1 + t, len - PIECE] {
                        source.read_at(at as u64, piece).unwrap();
                        assert!(piece.iter().enumerate().all(|(i, &b)| b == byte(at + i)));
                    }
                    let at = t * PIECE;
                    piece.copy_from_slice(&data[at..at + PIECE]);
                    writer.write_at(at as u64, piece).unwrap();
                });
            }
        });
        let grew = measure.peak().expect("Heap counts").saturating_sub(before);
        drop(measure);
        // The threads' own small blocks: each may hold up to `LARGE_BLOCK` bytes that
        // its count has not added yet. A bounce buffer of 64 KiB on the heap would not
        // be seen under this; one of 1 MiB per thread, as before #416, would.
        let slack = ((threads + 2) * LARGE_BLOCK) as u64;
        assert!(
            grew <= slack,
            "{threads} threads: {grew} bytes beyond the ledger, more than {slack}"
        );
        let written = std::fs::read(dir.join("out")).unwrap();
        writer.finish().unwrap();
        assert!(written.len() >= threads * PIECE);
        assert_eq!(written[..threads * PIECE], data[..threads * PIECE]);
        assert_eq!(SEGMENT_ALIGN, 4096);
    }
}
