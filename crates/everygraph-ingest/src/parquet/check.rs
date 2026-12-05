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

/// The values present among the `values` definition levels of an optional flat column
/// (bit width 1) in `levels`.
pub(super) fn present(levels: &[u8], values: u32) -> Result<u32, ParquetError> {
    let mut present = 0;
    hybrid(levels, 1, values, |level, run| {
        if level > 1 {
            return Err(bad_levels());
        }
        present += run * u32::from(level == 1);
        Ok(())
    })?;
    Ok(present)
}

/// Checks the `count` dictionary indices of a data page in `data` (a bit width, then
/// runs): each is below `dictionary`, the number of values in the dictionary.
pub(super) fn indices(data: &[u8], count: u32, dictionary: u32) -> Result<(), ParquetError> {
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
    hybrid(runs, width, count, |index, _| {
        if index < u64::from(dictionary) {
            Ok(())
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
            let bytes = data.get(pos..pos + value_bytes).ok_or_else(bad_levels)?;
            pos += value_bytes;
            let value = bytes
                .iter()
                .rev()
                .fold(0_u64, |v, &b| (v << 8) | u64::from(b));
            f(value, run)?;
            seen += run;
        } else {
            let groups = usize::try_from(header >> 1).map_err(|_| bad_levels())?;
            let len = groups
                .checked_mul(usize::from(width))
                .ok_or_else(bad_levels)?;
            let end = pos
                .checked_add(len)
                .filter(|&e| e <= data.len())
                .ok_or_else(bad_levels)?;
            let run = u32::try_from(groups * 8).unwrap_or(u32::MAX).min(left);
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
/// page's values, or a dictionary). Returns the bytes `parquet` copies them into: their
/// total length for `DELTA_BYTE_ARRAY`, else 0.
pub(super) fn values(
    encoding: i32,
    physical: Physical,
    data: &[u8],
    count: u32,
) -> Result<u64, ParquetError> {
    let exact = |run: &Run<'_>| {
        if run.total == u64::from(count) {
            Ok(())
        } else {
            Err(invalid(
                "a delta-encoded run does not hold the values of its page",
            ))
        }
    };
    match encoding {
        PLAIN | PLAIN_DICTIONARY if physical == Physical::ByteArray => {
            plain_strings(data, count).map(|()| 0)
        }
        PLAIN | PLAIN_DICTIONARY | BYTE_STREAM_SPLIT => {
            // Values of a fixed width, end to end, or split into one stream per byte.
            let width = physical.plain_bytes().unwrap_or(0);
            if width.checked_mul(count as usize) == Some(data.len()) {
                Ok(0)
            } else {
                Err(invalid("a page's values do not fill it"))
            }
        }
        BINARY_PACKED => {
            let run = Run::new(data, count)?;
            exact(&run)?;
            run.end().map(|_| 0)
        }
        LENGTH_BYTE_ARRAY => {
            let mut lengths = Run::new(data, count)?;
            exact(&lengths)?;
            let mut total = 0_u64;
            while let Some(len) = lengths.next()? {
                total += u64::try_from(len).map_err(|_| bad())?;
            }
            if total != (data.len() - lengths.pos) as u64 {
                return Err(bad());
            }
            Ok(0)
        }
        BYTE_ARRAY => {
            let prefixes_end = Run::new(data, count)?.end()?;
            let mut prefixes = Run::new(data, count)?;
            let mut suffixes = Run::new(&data[prefixes_end..], count)?;
            exact(&prefixes)?;
            exact(&suffixes)?;
            let (mut previous, mut copied, mut suffix_bytes) = (0_u64, 0_u64, 0_u64);
            while let (Some(prefix), Some(suffix)) = (prefixes.next()?, suffixes.next()?) {
                let prefix = u64::try_from(prefix).map_err(|_| bad())?;
                let suffix = u64::try_from(suffix).map_err(|_| bad())?;
                if prefix > previous {
                    return Err(bad());
                }
                previous = prefix + suffix;
                copied += previous;
                suffix_bytes += suffix;
            }
            if suffix_bytes != (data.len() - prefixes_end - suffixes.pos) as u64 {
                return Err(bad());
            }
            Ok(copied)
        }
        _ => Ok(0),
    }
}

/// Checks that `data` holds exactly `count` plain byte arrays: each a 4-byte length,
/// then that many bytes.
fn plain_strings(data: &[u8], count: u32) -> Result<(), ParquetError> {
    let mut pos = 0_usize;
    for _ in 0..count {
        let len = data
            .get(pos..pos + 4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")) as usize)
            .ok_or_else(|| invalid("plain byte arrays run past their page"))?;
        pos = (pos + 4)
            .checked_add(len)
            .filter(|&end| end <= data.len())
            .ok_or_else(|| invalid("plain byte arrays run past their page"))?;
    }
    if pos != data.len() {
        return Err(invalid("plain byte arrays do not fill their page"));
    }
    Ok(())
}

/// One `DELTA_BINARY_PACKED` run, value by value.
struct Run<'a> {
    data: &'a [u8],
    /// The next byte to read: past the run once its values are read.
    pos: usize,
    total: u64,
    /// Values not read yet.
    left: u64,
    per_miniblock: u64,
    miniblocks: usize,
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
    /// The run at the start of `data`, whose count is checked against `values`.
    fn new(data: &'a [u8], values: u32) -> Result<Self, ParquetError> {
        let mut run = Self {
            data,
            pos: 0,
            total: 0,
            left: 0,
            per_miniblock: 0,
            miniblocks: 0,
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
        run.last = zigzag(run.varint()?);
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

    /// Moves past the run's values without decoding them, and returns where it ends.
    fn end(mut self) -> Result<usize, ParquetError> {
        let mut left = self.left.saturating_sub(1);
        while left > 0 {
            self.varint()?;
            let widths = self.take(self.miniblocks)?;
            for &width in widths {
                if left == 0 {
                    break;
                }
                self.take(self.miniblock_bytes(width)?)?;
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
        if width > 64 {
            return Err(bad());
        }
        usize::try_from(self.per_miniblock / 8 * u64::from(width)).map_err(|_| bad())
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
                self.min_delta = zigzag(self.varint()?);
                self.widths = self.take(self.miniblocks)?;
            }
            self.width = self.widths[0];
            self.widths = &self.widths[1..];
            self.start = self.pos;
            self.take(self.miniblock_bytes(self.width)?)?;
            self.read = 0;
        }
        let delta = bits(
            &self.data[self.start..self.pos],
            self.read * u64::from(self.width),
            self.width,
        );
        self.read += 1;
        self.left -= 1;
        #[expect(
            clippy::cast_possible_wrap,
            reason = "deltas wrap, as the encoding says"
        )]
        let delta = delta as i64;
        self.last = self.last.wrapping_add(self.min_delta).wrapping_add(delta);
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
            let mut r = Run::new(&bytes, n).unwrap();
            let mut got = Vec::new();
            while let Some(v) = r.next().unwrap() {
                got.push(v);
            }
            assert_eq!(got, values);
            assert_eq!(r.pos, bytes.len());
            assert_eq!(Run::new(&bytes, n).unwrap().end().unwrap(), bytes.len());
            if n > 0 {
                assert!(Run::new(&bytes, n - 1).is_err());
                assert!(
                    Run::new(&bytes[..bytes.len() - 1], n)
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
        assert_eq!(
            values(BYTE_ARRAY, Physical::ByteArray, &page, 3).unwrap(),
            8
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
}
