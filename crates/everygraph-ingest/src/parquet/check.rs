// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A page's levels and values, checked before `parquet` decodes them (`Encodings.md` of
//! Apache Parquet). `parquet` trusts what it decodes: it allocates from the value counts
//! that delta headers declare, copies each value of `DELTA_BYTE_ARRAY` into a buffer of
//! a length the page declares, and panics on a plain byte array cut short. So the
//! definition levels are counted here, and the values walked: a delta run holds exactly
//! the values present, its blocks lie inside the page, its lengths are not negative and
//! use exactly the bytes that follow, and each prefix is at most the value before it;
//! plain byte arrays, and values of a fixed width, fill their bytes exactly with the
//! values present.
//!
//! A delta run is decoded as `parquet` decodes it, so that both see the same values:
//! lengths, prefixes and `INT32` values as 32-bit integers whose sums wrap, `INT64`
//! values as 64-bit ones (`DeltaBitPackDecoder`). Every sum of lengths is checked.

use everygraph_core::widen;

use super::meta::Physical;
use super::{ParquetError, invalid};

/// The encodings checked (`Encoding` in `parquet.thrift`).
const PLAIN: i32 = 0;
const PLAIN_DICTIONARY: i32 = 2;
const BINARY_PACKED: i32 = 5;
const LENGTH_BYTE_ARRAY: i32 = 6;
const BYTE_ARRAY: i32 = 7;
const BYTE_STREAM_SPLIT: i32 = 9;

fn bad() -> ParquetError {
    invalid("a delta-encoded run is damaged")
}

/// What decoding a page's values makes, beside the page itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Checked {
    /// The bytes of its values once decoded, for a column of bytes: the strings a step
    /// of the page holds at most. 0 for dictionary indices, which [`indexed_bytes`]
    /// counts.
    pub(super) bytes: u64,
    /// The bytes `parquet` copies the values into: their total length for
    /// `DELTA_BYTE_ARRAY`, else 0.
    pub(super) copies: u64,
    /// Miniblocks per block of its delta runs, summed over the runs: `parquet` keeps
    /// the bit widths of a block in a vector of a byte each.
    pub(super) miniblocks: u64,
}

/// The values present among the `values` definition levels of an optional flat column
/// (bit width 1) in `levels`.
pub(super) fn present(levels: &[u8], values: u32) -> Result<u32, ParquetError> {
    let mut present = 0_u32;
    hybrid(levels, 1, values, |level, run| {
        if level > 1 {
            return Err(bad_levels());
        }
        if level == 1 {
            present = present.checked_add(run).ok_or_else(bad_levels)?;
        }
        Ok(())
    })?;
    Ok(present)
}

/// Checks the `count` dictionary indices of a data page in `data` (a bit width, then
/// runs): each is below `dictionary`, the number of values in the dictionary.
pub(super) fn indices(data: &[u8], count: u32, dictionary: u32) -> Result<(), ParquetError> {
    each_index(data, count, u64::from(dictionary), |_, _| Ok(()))
}

/// The bytes of the `count` values that the dictionary indices in `data` refer to, the
/// dictionary's values being `lengths` bytes long.
pub(super) fn indexed_bytes(data: &[u8], count: u32, lengths: &[u32]) -> Result<u64, ParquetError> {
    let mut total = 0_u64;
    each_index(data, count, widen(lengths.len()), |index, run| {
        let len = u64::from(lengths[usize::try_from(index).expect("below the dictionary")]);
        total = len
            .checked_mul(u64::from(run))
            .and_then(|b| total.checked_add(b))
            .ok_or_else(bad_levels)?;
        Ok(())
    })?;
    Ok(total)
}

fn each_index(
    data: &[u8],
    count: u32,
    dictionary: u64,
    mut f: impl FnMut(u64, u32) -> Result<(), ParquetError>,
) -> Result<(), ParquetError> {
    let Some((&width, runs)) = data.split_first() else {
        return if count == 0 {
            Ok(())
        } else {
            Err(bad_levels())
        };
    };
    if width > 32 {
        return Err(bad_levels());
    }
    hybrid(runs, width, count, |index, run| {
        if index < dictionary {
            f(index, run)
        } else {
            Err(invalid(
                "a dictionary index is past the end of the dictionary",
            ))
        }
    })
}

fn bad_levels() -> ParquetError {
    invalid("a page's levels or dictionary indices are damaged")
}

/// Walks the first `values` values of `width` bits in `data`, a run-length and
/// bit-packed hybrid, and calls `f(value, repeats)` for each run of equal values (a
/// bit-packed value is a run of 1). Every run lies inside `data`.
fn hybrid(
    data: &[u8],
    width: u8,
    values: u32,
    mut f: impl FnMut(u64, u32) -> Result<(), ParquetError>,
) -> Result<(), ParquetError> {
    let (mut pos, mut seen) = (0_usize, 0_u32);
    let value_bytes = usize::from(width).div_ceil(8);
    let within = |pos: usize, len: usize| {
        pos.checked_add(len)
            .filter(|&e| e <= data.len())
            .ok_or_else(bad_levels)
    };
    while seen < values {
        let mut header = 0_u64;
        for shift in (0..64).step_by(7) {
            let b = *data.get(pos).ok_or_else(bad_levels)?;
            pos += 1;
            header |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                break;
            }
        }
        let left = values - seen;
        if header & 1 == 0 {
            let run = u32::try_from(header >> 1).unwrap_or(u32::MAX).min(left);
            let end = within(pos, value_bytes)?;
            let value = data[pos..end]
                .iter()
                .rev()
                .fold(0_u64, |v, &b| (v << 8) | u64::from(b));
            pos = end;
            f(value, run)?;
            seen += run;
        } else {
            let groups = header >> 1;
            let len = usize::try_from(groups)
                .ok()
                .and_then(|g| g.checked_mul(usize::from(width)))
                .ok_or_else(bad_levels)?;
            let end = within(pos, len)?;
            let run = u32::try_from(groups.saturating_mul(8))
                .unwrap_or(u32::MAX)
                .min(left);
            for i in 0..u64::from(run) {
                f(bits(&data[pos..end], i * u64::from(width), width), 1)?;
            }
            pos = end;
            seen += run;
        }
    }
    Ok(())
}

/// Checks the `count` values of type `physical` in `encoding` at the start of `data` (a
/// page's values, or a dictionary), and returns what decoding them makes.
pub(super) fn values(
    encoding: i32,
    physical: Physical,
    data: &[u8],
    count: u32,
) -> Result<Checked, ParquetError> {
    let exact = |run: &Run<'_>| {
        if run.total == u64::from(count) {
            Ok(())
        } else {
            Err(invalid(
                "a delta-encoded run does not hold the values of its page",
            ))
        }
    };
    let sum = |total: u64, len: i64| {
        u64::try_from(len)
            .ok()
            .and_then(|len| total.checked_add(len))
            .ok_or_else(bad)
    };
    let mut out = Checked::default();
    match encoding {
        PLAIN | PLAIN_DICTIONARY if physical == Physical::ByteArray => {
            plain_strings(data, count, |len| {
                out.bytes += widen(len);
                Ok(())
            })?;
        }
        PLAIN | PLAIN_DICTIONARY | BYTE_STREAM_SPLIT => {
            // Values of a fixed width, end to end, or split into one stream per byte.
            let width = physical.plain_bytes().unwrap_or(0);
            if width.checked_mul(count as usize) != Some(data.len()) {
                return Err(invalid("a page's values do not fill it"));
            }
            if matches!(physical, Physical::Fixed(_)) {
                out.bytes = widen(data.len());
            }
        }
        BINARY_PACKED => {
            let bits = if physical == Physical::Int32 { 32 } else { 64 };
            let run = Run::new(data, count, bits)?;
            exact(&run)?;
            out.miniblocks = run.miniblocks();
            run.end()?;
        }
        LENGTH_BYTE_ARRAY => {
            let mut lengths = Run::new(data, count, 32)?;
            exact(&lengths)?;
            out.miniblocks = lengths.miniblocks();
            while let Some(len) = lengths.next()? {
                out.bytes = sum(out.bytes, len)?;
            }
            if out.bytes != widen(data.len() - lengths.pos) {
                return Err(bad());
            }
        }
        BYTE_ARRAY => {
            let prefixes_end = Run::new(data, count, 32)?.end()?;
            let mut prefixes = Run::new(data, count, 32)?;
            let mut suffixes = Run::new(&data[prefixes_end..], count, 32)?;
            exact(&prefixes)?;
            exact(&suffixes)?;
            out.miniblocks = prefixes.miniblocks() + suffixes.miniblocks();
            let (mut previous, mut suffix_bytes) = (0_u64, 0_u64);
            while let (Some(prefix), Some(suffix)) = (prefixes.next()?, suffixes.next()?) {
                let prefix = sum(0, prefix)?;
                if prefix > previous {
                    return Err(bad());
                }
                previous = sum(prefix, suffix)?;
                out.copies = out.copies.checked_add(previous).ok_or_else(bad)?;
                suffix_bytes = sum(suffix_bytes, suffix)?;
            }
            if suffix_bytes != widen(data.len() - prefixes_end - suffixes.pos) {
                return Err(bad());
            }
            out.bytes = out.copies;
        }
        _ => {}
    }
    Ok(out)
}

/// Checks that `data` holds exactly `count` plain byte arrays, each a 4-byte length then
/// that many bytes, and calls `f` on each length.
pub(super) fn plain_strings(
    data: &[u8],
    count: u32,
    mut f: impl FnMut(usize) -> Result<(), ParquetError>,
) -> Result<(), ParquetError> {
    let past = || invalid("plain byte arrays run past their page");
    let mut pos = 0_usize;
    for _ in 0..count {
        let body = pos.checked_add(4).ok_or_else(past)?;
        let len = data
            .get(pos..body)
            .map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")) as usize)
            .ok_or_else(past)?;
        pos = body
            .checked_add(len)
            .filter(|&end| end <= data.len())
            .ok_or_else(past)?;
        f(len)?;
    }
    if pos != data.len() {
        return Err(invalid("plain byte arrays do not fill their page"));
    }
    Ok(())
}

/// One `DELTA_BINARY_PACKED` run, value by value, in integers of 32 or 64 bits.
struct Run<'a> {
    data: &'a [u8],
    /// The next byte to read: past the run once its values are read.
    pos: usize,
    total: u64,
    /// Values not read yet.
    left: u64,
    per_miniblock: u64,
    miniblocks: usize,
    /// 32 or 64: the width of the integers, in which the sums wrap.
    bits: u8,
    last: i64,
    min_delta: i64,
    /// Miniblocks left in the block, and the bit widths of the block.
    widths: &'a [u8],
    /// The current miniblock: its first byte, width, and the values read of it.
    start: usize,
    width: u8,
    read: u64,
}

impl<'a> Run<'a> {
    /// The run at the start of `data`, whose count is checked against `values`, of
    /// integers of `bits` bits.
    fn new(data: &'a [u8], values: u32, bits: u8) -> Result<Self, ParquetError> {
        let mut run = Self {
            data,
            pos: 0,
            total: 0,
            left: 0,
            per_miniblock: 0,
            miniblocks: 0,
            bits,
            last: 0,
            min_delta: 0,
            widths: &[],
            start: 0,
            width: 0,
            read: 0,
        };
        let block = run.varint()?;
        let miniblocks = run.varint()?;
        run.total = run.varint()?;
        run.last = run.integer()?;
        if run.total > u64::from(values) {
            return Err(invalid(
                "a delta-encoded run declares more values than its page",
            ));
        }
        if block == 0
            || !block.is_multiple_of(128)
            || miniblocks == 0
            || !block.is_multiple_of(miniblocks)
        {
            return Err(bad());
        }
        run.per_miniblock = block / miniblocks;
        if !run.per_miniblock.is_multiple_of(32) {
            return Err(bad());
        }
        run.miniblocks = usize::try_from(miniblocks).map_err(|_| bad())?;
        run.left = run.total;
        // The first value is in the header; the miniblock of no values ends at once.
        run.read = run.per_miniblock;
        Ok(run)
    }

    fn miniblocks(&self) -> u64 {
        widen(self.miniblocks)
    }

    fn varint(&mut self) -> Result<u64, ParquetError> {
        let mut value = 0_u64;
        for shift in (0..64).step_by(7) {
            let b = *self.data.get(self.pos).ok_or_else(bad)?;
            self.pos += 1;
            value |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(bad())
    }

    /// A zigzag integer of the run's width: a first value or a block's least delta,
    /// which `parquet` refuses outside it.
    fn integer(&mut self) -> Result<i64, ParquetError> {
        let v = zigzag(self.varint()?);
        if self.bits == 32 && i32::try_from(v).is_err() {
            return Err(bad());
        }
        Ok(v)
    }

    /// Starts a block: its least delta and the bit widths of its miniblocks.
    fn block(&mut self) -> Result<(), ParquetError> {
        self.min_delta = self.integer()?;
        self.widths = self.take(self.miniblocks)?;
        Ok(())
    }

    /// Moves past the run's values without decoding them, and returns where it ends.
    fn end(mut self) -> Result<usize, ParquetError> {
        let mut left = self.left.saturating_sub(1);
        while left > 0 {
            self.block()?;
            for &width in self.widths {
                if left == 0 {
                    break;
                }
                let n = self.miniblock_bytes(width)?;
                self.take(n)?;
                left = left.saturating_sub(self.per_miniblock);
            }
        }
        Ok(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ParquetError> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.data.len())
            .ok_or_else(bad)?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }

    fn miniblock_bytes(&self, width: u8) -> Result<usize, ParquetError> {
        if width > self.bits {
            return Err(bad());
        }
        (self.per_miniblock / 8)
            .checked_mul(u64::from(width))
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(bad)
    }

    /// The next value, or `None` after the last.
    fn next(&mut self) -> Result<Option<i64>, ParquetError> {
        if self.left == 0 {
            return Ok(None);
        }
        if self.left == self.total {
            self.left -= 1;
            return Ok(Some(self.last));
        }
        if self.read == self.per_miniblock {
            if self.widths.is_empty() {
                self.block()?;
            }
            self.width = self.widths[0];
            self.widths = &self.widths[1..];
            self.start = self.pos;
            let n = self.miniblock_bytes(self.width)?;
            self.take(n)?;
            self.read = 0;
        }
        let delta = bits(
            &self.data[self.start..self.pos],
            self.read * u64::from(self.width),
            self.width,
        );
        self.read += 1;
        self.left -= 1;
        self.last = if self.bits == 32 {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "32-bit values, deltas and sums, as `parquet` decodes them"
            )]
            let (last, min, delta) = (self.last as i32, self.min_delta as i32, delta as u32);
            i64::from(last.wrapping_add(min).wrapping_add(delta.cast_signed()))
        } else {
            self.last
                .wrapping_add(self.min_delta)
                .wrapping_add(delta.cast_signed())
        };
        Ok(Some(self.last))
    }
}

#[expect(clippy::cast_possible_wrap, reason = "zigzag decoding")]
const fn zigzag(v: u64) -> i64 {
    (v >> 1) as i64 ^ -((v & 1) as i64)
}

/// The `width` bits at bit `at` of `bytes`, least significant first; `bytes` holds them.
fn bits(bytes: &[u8], at: u64, width: u8) -> u64 {
    let mut value = 0_u64;
    for k in 0..u64::from(width) {
        let bit = at + k;
        let byte = bytes[usize::try_from(bit / 8).expect("inside the miniblock")];
        value |= u64::from((byte >> (bit % 8)) & 1) << k;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run of `values`: blocks of 128 values in 4 miniblocks, as arrow-rs writes them.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "an encoder of small values for the tests"
    )]
    fn run(values: &[i64]) -> Vec<u8> {
        let varint = |out: &mut Vec<u8>, mut v: u64| {
            while v >= 0x80 {
                out.push((v as u8) | 0x80);
                v >>= 7;
            }
            out.push(v as u8);
        };
        let zz = |v: i64| ((v << 1) ^ (v >> 63)) as u64;
        let mut out = Vec::new();
        varint(&mut out, 128);
        varint(&mut out, 4);
        varint(&mut out, values.len() as u64);
        varint(&mut out, zz(values.first().copied().unwrap_or(0)));
        let deltas: Vec<i64> = values.windows(2).map(|w| w[1] - w[0]).collect();
        for block in deltas.chunks(128) {
            let min = *block.iter().min().unwrap();
            varint(&mut out, zz(min));
            let minis: Vec<&[i64]> = block.chunks(32).collect();
            let widths: Vec<u8> = (0..4)
                .map(|m| {
                    minis.get(m).map_or(0, |d| {
                        64 - d
                            .iter()
                            .map(|x| (x - min) as u64)
                            .max()
                            .unwrap()
                            .leading_zeros() as u8
                    })
                })
                .collect();
            out.extend(&widths);
            for (m, d) in minis.iter().enumerate() {
                let w = u64::from(widths[m]);
                let mut bytes = vec![0_u8; (32 * w / 8) as usize];
                for (i, x) in d.iter().enumerate() {
                    for k in 0..w {
                        if ((x - min) as u64 >> k) & 1 == 1 {
                            let bit = i as u64 * w + k;
                            bytes[(bit / 8) as usize] |= 1 << (bit % 8);
                        }
                    }
                }
                out.extend(bytes);
            }
        }
        out
    }

    #[test]
    fn definition_levels_count_the_values_present() {
        // A run of 5 ones, a bit-packed group of 8 (0b0110_0101), a run of 3 zeros.
        let levels = [5 << 1, 1, (1 << 1) | 1, 0b0110_0101, 3 << 1, 0];
        assert_eq!(present(&levels, 16).unwrap(), 9);
        assert_eq!(present(&levels, 7).unwrap(), 6);
        assert!(present(&levels, 17).is_err());
        assert!(present(&[4 << 1, 2], 4).is_err());
    }

    #[test]
    fn dictionary_indices_stay_inside_the_dictionary() {
        // Width 2: a run of 3 × index 2, then one bit-packed group 0, 1, 2, 3, 0, 0, 0, 0.
        let page = [2, 3 << 1, 2, (1 << 1) | 1, 0b1110_0100, 0, 0];
        assert!(indices(&page, 11, 4).is_ok());
        assert!(indices(&page, 11, 3).is_err());
        assert!(indices(&page, 6, 3).is_ok());
        assert!(indices(&page[..5], 11, 4).is_err());
        assert!(indices(&[33], 1, 4).is_err());
    }

    #[test]
    fn runs_decode_and_end_where_they_end() {
        for values in [
            vec![],
            vec![7],
            (0..300).map(|i| (i * i) % 97 - 40).collect::<Vec<i64>>(),
        ] {
            let bytes = run(&values);
            let n = u32::try_from(values.len()).unwrap();
            let mut r = Run::new(&bytes, n, 64).unwrap();
            let mut got = Vec::new();
            while let Some(v) = r.next().unwrap() {
                got.push(v);
            }
            assert_eq!(got, values);
            assert_eq!(r.pos, bytes.len());
            assert_eq!(Run::new(&bytes, n, 64).unwrap().end().unwrap(), bytes.len());
            if n > 0 {
                assert!(Run::new(&bytes, n - 1, 64).is_err());
                assert!(
                    Run::new(&bytes[..bytes.len() - 1], n, 64)
                        .and_then(Run::end)
                        .is_err()
                );
            }
        }
    }

    #[test]
    fn byte_arrays_report_the_bytes_they_expand_to() {
        // "ab", "abc", "abd": prefixes 0, 2, 2; suffixes "ab", "c", "d".
        let mut page = run(&[0, 2, 2]);
        page.extend(run(&[2, 1, 1]));
        page.extend(b"abcd");
        let checked = values(BYTE_ARRAY, Physical::ByteArray, &page, 3).unwrap();
        assert_eq!(
            (checked.copies, checked.bytes, checked.miniblocks),
            (8, 8, 8)
        );
        // A prefix longer than the value before it.
        let mut page = run(&[0, 3, 2]);
        page.extend(run(&[2, 1, 1]));
        page.extend(b"abcd");
        assert!(values(BYTE_ARRAY, Physical::ByteArray, &page, 3).is_err());
        // Lengths that do not use exactly the bytes after them.
        let mut page = run(&[2, 1]);
        page.extend(b"abcd");
        assert!(values(LENGTH_BYTE_ARRAY, Physical::ByteArray, &page, 2).is_err());
        // 2^31 values declared in a few bytes.
        assert!(
            values(
                BINARY_PACKED,
                Physical::Int64,
                &[128, 1, 4, 0x80, 0x80, 0x80, 0x80, 0x08, 0],
                u32::MAX
            )
            .is_err()
        );
        // Plain byte arrays: exactly `count` of them.
        let strings = [2, 0, 0, 0, b'a', b'b', 0, 0, 0, 0];
        assert!(values(PLAIN, Physical::ByteArray, &strings, 2).is_ok());
        assert!(values(PLAIN, Physical::ByteArray, &strings, 3).is_err());
        assert!(values(PLAIN, Physical::ByteArray, &strings[..9], 2).is_err());
        // Fixed widths, end to end or split into streams.
        assert!(values(PLAIN, Physical::Int64, &[0; 16], 2).is_ok());
        assert!(values(BYTE_STREAM_SPLIT, Physical::Double, &[0; 15], 2).is_err());
        assert!(values(BYTE_STREAM_SPLIT, Physical::Fixed(3), &[0; 6], 2).is_ok());
    }

    #[test]
    fn length_runs_decode_as_32_bit_integers() {
        // 2^31 as a first value, and as a least delta: in an `INT64` run only.
        let first = run(&[1 << 31]);
        assert!(Run::new(&first, 1, 64).is_ok());
        assert!(Run::new(&first, 1, 32).is_err());
        let delta = run(&[0, 1 << 31]);
        assert!(Run::new(&delta, 2, 64).and_then(Run::end).is_ok());
        assert!(Run::new(&delta, 2, 32).and_then(Run::end).is_err());
        // Deltas of 33 bits.
        let wide = run(&[0, 0, 1 << 32]);
        assert!(Run::new(&wide, 3, 64).and_then(Run::end).is_ok());
        assert!(Run::new(&wide, 3, 32).and_then(Run::end).is_err());
        // 0, then twice 2^31 - 1 more: the third length wraps to -2 as `parquet` sums it.
        let wrapping = wrapped(0, i32::MAX, 3);
        let mut r = Run::new(&wrapping, 3, 32).unwrap();
        let got: Vec<i64> = std::iter::from_fn(|| r.next().unwrap()).collect();
        assert_eq!(got, [0, i64::from(i32::MAX), -2]);
        assert!(values(LENGTH_BYTE_ARRAY, Physical::ByteArray, &wrapping, 3).is_err());
    }

    /// A run of `count` values from `first`, each `min_delta` more (deltas of 0 bits).
    fn wrapped(first: i32, min_delta: i32, count: u8) -> Vec<u8> {
        let varint = |out: &mut Vec<u8>, mut v: u64| {
            while v >= 0x80 {
                out.push(u8::try_from(v & 0x7f).unwrap() | 0x80);
                v >>= 7;
            }
            out.push(u8::try_from(v).unwrap());
        };
        let zigzag = |v: i32| u64::from(((v << 1) ^ (v >> 31)).cast_unsigned());
        let mut out = Vec::new();
        varint(&mut out, 128);
        varint(&mut out, 4);
        varint(&mut out, u64::from(count));
        varint(&mut out, zigzag(first));
        varint(&mut out, zigzag(min_delta));
        out.extend([0; 4]);
        out
    }
}
