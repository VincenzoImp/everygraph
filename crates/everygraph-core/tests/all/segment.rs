// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Segments tile a source in aligned ranges, a reader reads any range of a source with
//! or without a slice of it, and an aligned buffer is zeroed.

use std::ops::Range;

use everygraph_core::{
    AlignedBuf, ByteSource, DEFAULT_SEGMENT_SIZE, MemorySource, ReadError, SEGMENT_ALIGN,
    SegmentReader, Segments, widen,
};
use proptest::prelude::*;

use crate::support::config;

const ALIGN_U64: u64 = widen(SEGMENT_ALIGN);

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

/// Zero, values up to a few alignments, near the top of `u64`, and any other.
fn edges(align: u64) -> impl Strategy<Value = u64> {
    prop_oneof![
        Just(0),
        0..6 * align,
        u64::MAX - 2 * align..=u64::MAX,
        any::<u64>(),
    ]
}

proptest! {
    #![proptest_config(config())]

    /// The size is the asked size rounded up to the alignment (one unit for 0, the
    /// largest multiple when rounding up overflows). The segments tile `0..len` in
    /// order, each of that size but the last, and random access agrees with the
    /// iterator; a source of any length counts and reaches its last segment without
    /// overflow.
    #[test]
    fn segments_tile_the_source_in_aligned_ranges(len in edges(ALIGN_U64), size in edges(ALIGN_U64)) {
        let largest = u64::MAX / ALIGN_U64 * ALIGN_U64;
        let expected_size = match size {
            0 => ALIGN_U64,
            s if s > largest => largest,
            s => s.div_ceil(ALIGN_U64) * ALIGN_U64,
        };
        let segments = Segments::new(len, size);
        prop_assert_eq!(segments.size(), expected_size);
        let count = len.div_ceil(expected_size);
        prop_assert_eq!(segments.count_all(), count);
        prop_assert_eq!(segments.get(count), None);
        prop_assert_eq!(segments.get(u64::MAX), None);
        if count > 0 {
            let last = (count - 1) * expected_size;
            prop_assert_eq!(segments.get(count - 1), Some(last..len));
            prop_assert_eq!(segments.get(0), Some(0..len.min(expected_size)));
        }
        if count <= 64 {
            let all: Vec<_> = segments.clone().collect();
            prop_assert_eq!(widen(all.len()), count);
            prop_assert_eq!(segments.size_hint(), (all.len(), Some(all.len())));
            let mut start = 0;
            for (i, range) in all.iter().enumerate() {
                prop_assert_eq!(range.start, start);
                prop_assert!(range.end > range.start && range.start % ALIGN_U64 == 0);
                prop_assert!(range.end - range.start == expected_size || i + 1 == all.len());
                prop_assert_eq!(segments.get(widen(i)), Some(range.clone()));
                start = range.end;
            }
            prop_assert_eq!(start, len);
        }
    }
}

#[test]
fn a_reader_reassembles_the_source_with_and_without_a_slice() {
    let bytes = sample(5 * SEGMENT_ALIGN + 123);
    let copying = Copying(bytes.clone());
    let in_memory = MemorySource::new(bytes.as_slice());
    let default = Segments::new(0, DEFAULT_SEGMENT_SIZE).size();
    assert_eq!(default, DEFAULT_SEGMENT_SIZE, "whole alignment units");
    for size in [1, ALIGN_U64, 2 * ALIGN_U64, default] {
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
        assert_eq!(buf.as_slice().len(), len);
        assert_eq!(buf.as_slice().as_ptr().addr() % SEGMENT_ALIGN, 0, "aligned");
        assert!(buf.as_slice().iter().all(|&b| b == 0));
        buf.as_mut_slice().fill(3);
        assert!(buf.as_slice().iter().all(|&b| b == 3));
    }
    assert!(AlignedBuf::try_zeroed(usize::MAX).is_err());
    assert!(AlignedBuf::try_zeroed(usize::MAX - SEGMENT_ALIGN).is_err());
}
