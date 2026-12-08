// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Segments tile a source in aligned ranges, a reader reads any range of a source with
//! or without a slice of it, and an aligned buffer is zeroed.

use std::ops::Range;

use everygraph_core::{
    AlignedBuf, ByteSource, DEFAULT_SEGMENT_SIZE, MemorySource, ReadError, SEGMENT_ALIGN,
    SegmentReader, Segments, widen,
};

const ALIGN_U64: u64 = SEGMENT_ALIGN as u64;
/// A source without `as_slice`, so that the reader's buffer is used.
struct Copying(Vec<u8>);

impl ByteSource for Copying {
    fn len(&self) -> u64 {
        widen(self.0.len())
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        MemorySource::new(self.0.as_slice()).read_at(offset, buf)
    }
}

fn sample(len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| u8::try_from(i % 251).unwrap().wrapping_mul(7))
        .collect()
}

#[test]
fn sizes_are_rounded_up_to_the_alignment() {
    assert_eq!(Segments::new(10, 0).size(), ALIGN_U64);
    assert_eq!(Segments::new(10, 1).size(), ALIGN_U64);
    assert_eq!(Segments::new(10, ALIGN_U64).size(), ALIGN_U64);
    assert_eq!(Segments::new(10, ALIGN_U64 + 1).size(), 2 * ALIGN_U64);
    assert_eq!(
        Segments::new(10, u64::MAX).size(),
        u64::MAX / ALIGN_U64 * ALIGN_U64
    );
    assert_eq!(Segments::new(10, u64::MAX).size() % ALIGN_U64, 0);
}

/// The segments tile `0..len` exactly, in order, each `size` long but the last,
/// and `get` agrees with the iterator, for lengths around every boundary.
#[test]
fn segments_tile_the_source() {
    for len in [
        0,
        1,
        ALIGN_U64 - 1,
        ALIGN_U64,
        ALIGN_U64 + 1,
        3 * ALIGN_U64,
        5 * ALIGN_U64 + 17,
    ] {
        for size in [1, ALIGN_U64, 2 * ALIGN_U64, 3 * ALIGN_U64 + 5, u64::MAX] {
            let segments = Segments::new(len, size);
            let all: Vec<_> = segments.clone().collect();
            assert_eq!(
                widen(all.len()),
                segments.count_all(),
                "len {len}, size {size}"
            );
            assert_eq!(segments.size_hint(), (all.len(), Some(all.len())));
            let mut expected_start = 0;
            for (i, range) in all.iter().enumerate() {
                assert_eq!(range.start, expected_start);
                assert!(range.end > range.start);
                assert_eq!(range.start % ALIGN_U64, 0);
                if i + 1 < all.len() {
                    assert_eq!(range.end - range.start, segments.size());
                }
                assert_eq!(segments.get(widen(i)).as_ref(), Some(range));
                expected_start = range.end;
            }
            assert_eq!(expected_start, len);
            assert_eq!(segments.get(widen(all.len())), None);
            assert_eq!(segments.get(u64::MAX), None);
        }
    }
}

#[test]
fn segments_of_a_huge_source_do_not_overflow() {
    let segments = Segments::new(u64::MAX, DEFAULT_SEGMENT_SIZE);
    let last = segments.count_all() - 1;
    assert_eq!(segments.get(last).unwrap().end, u64::MAX);
    assert_eq!(segments.get(last + 1), None);
}

/// Reading every segment reassembles the source, through the buffer and in place,
/// and the in-place path really hands out the source's own bytes.
#[test]
fn a_reader_reassembles_the_source_with_and_without_a_slice() {
    let bytes = sample(5 * SEGMENT_ALIGN + 123);
    let copying = Copying(bytes.clone());
    let in_memory = MemorySource::new(bytes.as_slice());
    for size in [1, ALIGN_U64, 2 * ALIGN_U64] {
        for source in [&copying as &dyn ByteSource, &in_memory] {
            let mut reader = SegmentReader::new();
            let mut out = Vec::new();
            for range in Segments::of(source, size) {
                out.extend_from_slice(reader.read(source, range).unwrap());
            }
            assert_eq!(out, bytes, "size {size}");
        }
    }
    let mut reader = SegmentReader::new();
    let inside = reader.read(&in_memory, 10..20).unwrap();
    assert_eq!(inside.as_ptr(), bytes[10..].as_ptr());
}

#[test]
fn a_reader_refuses_ranges_outside_the_source() {
    let bytes = sample(100);
    let copying = Copying(bytes.clone());
    let in_memory = MemorySource::new(bytes);
    for source in [&copying as &dyn ByteSource, &in_memory] {
        let mut reader = SegmentReader::new();
        for (range, len) in [
            (90..101, 11),
            (101..101, 0),
            (Range { start: 50, end: 40 }, 0),
            (u64::MAX - 1..u64::MAX, 1),
        ] {
            match reader.read(source, range.clone()) {
                Err(ReadError::OutOfBounds {
                    offset,
                    len: l,
                    source_len,
                }) => assert_eq!((offset, l, source_len), (range.start, len, 100)),
                other => panic!("{range:?}: expected OutOfBounds, got {other:?}"),
            }
        }
    }
}

#[test]
fn an_aligned_buffer_has_the_length_asked_for_and_is_zeroed() {
    for len in [0, 1, 4095, 4096, 10_000] {
        let mut buf = AlignedBuf::try_zeroed(len).unwrap();
        assert_eq!(buf.len(), len);
        assert_eq!(buf.is_empty(), len == 0);
        assert!(buf.as_slice().iter().all(|&b| b == 0));
        buf.as_mut_slice().fill(3);
        assert!(buf.as_slice().iter().all(|&b| b == 3));
    }
    assert!(AlignedBuf::try_zeroed(usize::MAX).is_err());
    assert!(AlignedBuf::try_zeroed(usize::MAX - SEGMENT_ALIGN).is_err());
}
