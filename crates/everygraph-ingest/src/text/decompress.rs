// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Compressed sources as byte streams: gzip on one core, zstd frames in parallel.

use std::alloc::Allocator;
use std::io::{self, Read};
use std::ops::Range;

use everygraph_core::{ByteSource, ReadError, par};
use flate2::read::MultiGzDecoder;
use ruzstd::decoding::{DEFAULT_MAX_WINDOW_SIZE, StreamingDecoder};

use super::{Compression, ONE, TextError, read_into, widen};

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
const ZSTD_MAGIC: u32 = 0xFD2F_B528;
/// Skippable frames have magic numbers `0x184D2A50..=0x184D2A5F`.
const SKIPPABLE_MASK: u32 = 0xFFFF_FFF0;
const SKIPPABLE_MAGIC: u32 = 0x184D_2A50;

/// The most bytes a zstd block may decode to (RFC 8878 § 3.1.1.2.4, `Block_Maximum_Size`
/// for a window of 128 KiB or more).
const MAX_BLOCK: u64 = 128 << 10;

/// Bytes a [`SourceReader`] reads at a time.
const READ_BLOCK: usize = 1 << 20;

/// What a gzip decoder holds: its window and its read buffer of 32 KiB each, its state
/// (`flate2` 1.1 over `zlib-rs`: 78 kB counted, `tests/heap_peak.rs`), and the header of
/// the member it reads. `flate2` keeps the extra field (up to 65,535 B) in a list of its
/// length, and the name and the comment (up to 65,535 B each) in lists that double, the
/// last one beside its old list while it grows; a member's header is dropped before the
/// next one is read.
const GZIP_DECODER: u64 = (96 << 10) + (64 << 10) * 3 + (32 << 10);

/// What `ruzstd` 0.9.1 holds to decode a zstd frame of at most `compressed` bytes whose
/// window keeps `history` bytes, at most its 128 MiB (it refuses a larger window before
/// it holds any of it), also for a damaged frame that [`walk_frame`] lets through:
/// - its ring of history: the window, then a block's output, which passes 128 KiB by at
///   most one sequence before ruzstd refuses the block: that one's literals (128 KiB at
///   most, [`walk_frame`] checks) and a match of up to 131,074 bytes. The ring grows to
///   the power of two that holds all but 256 KiB of these, then 256 KiB and a byte more;
/// - a block and its literals, 128 KiB each, and its sequences, 12 bytes each and at
///   most a third of 128 KiB a block ([`walk_frame`] checks), in lists that double;
/// - its tables: four FSE tables of 512 entries of 8 bytes and 2 KiB of counts
///   ([`walk_frame`] refuses a description of more counts), and a Huffman table of
///   2^11 entries of 2 bytes, under 30 KB;
/// - and, as these grow one at a time, the larger of: the old ring beside the new one,
///   of the power of two below and 256 KiB more; and the literals of a damaged block,
///   which ruzstd decodes until the bits of their Huffman streams run out (a literal a
///   bit at most: under 1 MiB, and under 8 a compressed byte) into a list that doubles,
///   before it refuses their count and the frame. The old list of sequences, under
///   512 KiB, is less.
pub(crate) fn zstd_decoder(history: u64, compressed: u64) -> u64 {
    const TABLES: u64 = 32 << 10;
    let doubled = (history.min(DEFAULT_MAX_WINDOW_SIZE) + MAX_BLOCK + 3).next_power_of_two();
    let (ring, old_ring) = (doubled + 2 * MAX_BLOCK + 1, doubled / 2 + 2 * MAX_BLOCK + 1);
    let lists = 2 * MAX_BLOCK + 2 * MAX_BLOCK + 2 * (MAX_BLOCK / 3 * 12);
    let damaged_literals =
        (3 * (8 * MAX_BLOCK).min(compressed.saturating_mul(8))).saturating_sub(2 * MAX_BLOCK);
    ring + lists + TABLES + old_ring.max(damaged_literals)
}

/// The compression of `source`, from its first four bytes.
pub(super) fn detect(source: &impl ByteSource) -> Result<Compression, ReadError> {
    let mut head = [0_u8; 4];
    let n = usize::try_from(source.len().min(4)).unwrap_or(4);
    source.read_at(0, &mut head[..n])?;
    let magic = u32::from_le_bytes(head);
    Ok(if n >= 2 && head[..2] == GZIP_MAGIC {
        Compression::Gzip
    } else if n == 4 && (magic == ZSTD_MAGIC || magic & SKIPPABLE_MASK == SKIPPABLE_MAGIC) {
        Compression::Zstd
    } else {
        Compression::None
    })
}

/// The decompressed bytes of `source`. With `parallel`, zstd frames are decoded in
/// parallel, a group of up to `group` compressed bytes at a time.
pub(super) fn reader<'a, S: ByteSource + Sync>(
    source: &'a S,
    compression: Compression,
    parallel: bool,
    group: u64,
) -> Result<Box<dyn Read + 'a>, TextError> {
    let raw = SourceReader::new(source, 0..source.len());
    Ok(match compression {
        Compression::None => Box::new(raw),
        Compression::Gzip => Box::new(MultiGzDecoder::new(raw)),
        Compression::Zstd => Box::new(ZstdReader {
            source,
            next: 0,
            group: if parallel { group } else { 0 },
            ready: Vec::new(),
            at: 0,
            stream: None,
            stream_next: false,
        }),
    })
}

/// Bytes a [`reader`] that streams (not `parallel`) holds while the first `upto` bytes
/// of `source` are read: the block of the source it reads at a time and its decoder,
/// which for zstd keeps the window of the frame it decodes.
pub(super) fn reading_bytes(
    source: &impl ByteSource,
    compression: Compression,
    upto: u64,
) -> Result<u64, TextError> {
    let decoder = match compression {
        Compression::None => 0,
        Compression::Gzip => GZIP_DECODER,
        Compression::Zstd => {
            zstd_decoder_upto(source, upto).map_err(|e| error(e.into(), compression))?
        }
    };
    Ok(source.len().min(widen(READ_BLOCK)).saturating_add(decoder))
}

/// The most a zstd decoder holds while the first `upto` bytes of `source` are streamed.
/// A stream makes one decoder at a time, a frame's after the last one's is dropped, and
/// makes the next only once the frames before it gave all their bytes. So the frames
/// decoded are those before the fewest bytes the blocks before them decode to reach
/// `upto`.
/// The walk of a frame stops once its blocks reach `upto` and fill its window: the
/// decoder holds no more for the blocks after them, and no later frame is decoded.
/// A frame whose window passes ruzstd's `DEFAULT_MAX_WINDOW_SIZE` is refused before
/// its decoder holds anything, and no frame after it is decoded.
fn zstd_decoder_upto(source: &impl ByteSource, upto: u64) -> Result<u64, FrameError> {
    let (mut at, mut out, mut most) = (0, 0_u64, 0);
    while at < source.len() && out < upto {
        let start = at;
        let enough = |d: Decoded| {
            out.saturating_add(d.least) >= upto && window(source, start).is_ok_and(|w| d.most >= w)
        };
        match walk_frame(source, at, u64::MAX, enough)? {
            (Frame::Skippable(end), _) => at = end,
            (frame, decoded) => {
                let window = window(source, at)?;
                if window > DEFAULT_MAX_WINDOW_SIZE {
                    break;
                }
                most = most.max(zstd_decoder(window.min(decoded.most), u64::MAX));
                out = out.saturating_add(decoded.least);
                match frame {
                    Frame::Data(end) => at = end,
                    _ => break,
                }
            }
        }
    }
    Ok(most)
}

/// The window of the data frame at `at` (RFC 8878 § 3.1.1.1.2): the content of a frame
/// that is one segment.
fn window(source: &impl ByteSource, at: u64) -> Result<u64, FrameError> {
    let [descriptor] = read_bytes::<1>(source, at + 4)?;
    if (descriptor >> 5) & 1 == 0 {
        let [window] = read_bytes::<1>(source, at + 5)?;
        let base = 1_u64 << (10 + (window >> 3));
        return Ok(base + base / 8 * u64::from(window & 7));
    }
    let content = at + 5 + [0, 1, 2, 4][usize::from(descriptor & 3)];
    Ok(match descriptor >> 6 {
        0 => u64::from(read_bytes::<1>(source, content)?[0]),
        1 => 256 + u64::from(u16::from_le_bytes(read_bytes::<2>(source, content)?)),
        2 => u64::from(u32::from_le_bytes(read_bytes::<4>(source, content)?)),
        _ => u64::from_le_bytes(read_bytes::<8>(source, content)?),
    })
}

/// Reads from `reader` until `buf` holds `len` bytes or the stream ends, into the room
/// `buf` has.
pub(super) fn fill<A: Allocator>(
    reader: &mut dyn Read,
    buf: &mut Vec<u8, A>,
    len: usize,
    compression: Compression,
) -> Result<(), TextError> {
    let mut at = buf.len();
    buf.resize(len, 0);
    while at < len {
        match read_some(reader, &mut buf[at..], compression) {
            Ok(0) => break,
            Ok(n) => at += n,
            Err(e) => {
                buf.truncate(at);
                return Err(e);
            }
        }
    }
    buf.truncate(at);
    Ok(())
}

/// Appends everything `reader` yields to `buf`.
pub(super) fn read_all(
    reader: &mut dyn Read,
    buf: &mut Vec<u8>,
    compression: Compression,
) -> Result<(), TextError> {
    reader
        .read_to_end(buf)
        .map(|_| ())
        .map_err(|e| error(e, compression))
}

/// Reads at least one byte into `buf` unless the stream has ended; returns how many.
pub(super) fn read_some(
    reader: &mut dyn Read,
    buf: &mut [u8],
    compression: Compression,
) -> Result<usize, TextError> {
    loop {
        match reader.read(buf) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            other => return other.map_err(|e| error(e, compression)),
        }
    }
}

/// Reads and drops `n` bytes.
pub(super) fn skip(
    reader: &mut dyn Read,
    n: u64,
    compression: Compression,
) -> Result<(), TextError> {
    io::copy(&mut reader.take(n), &mut io::sink())
        .map(|_| ())
        .map_err(|e| error(e, compression))
}

/// A read error of the source, carried through `io::Error`, or a damaged stream.
fn error(e: io::Error, compression: Compression) -> TextError {
    let text = e.to_string();
    match e
        .into_inner()
        .map(|inner: Box<dyn std::error::Error + Send + Sync>| inner.downcast::<ReadError>())
    {
        Some(Ok(cause)) => TextError::Read(*cause),
        _ => damaged(compression, text),
    }
}

fn damaged(compression: Compression, reason: impl Into<String>) -> TextError {
    TextError::Damaged {
        compression,
        reason: reason.into(),
    }
}

/// `std::io::Read` over a range of a [`ByteSource`].
struct SourceReader<'a, S> {
    source: &'a S,
    next: u64,
    end: u64,
    buf: Vec<u8>,
    at: usize,
}

impl<'a, S: ByteSource> SourceReader<'a, S> {
    const fn new(source: &'a S, range: Range<u64>) -> Self {
        Self {
            source,
            next: range.start,
            end: range.end,
            buf: Vec::new(),
            at: 0,
        }
    }
}

impl<S: ByteSource> Read for SourceReader<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.at == self.buf.len() {
            let to = self.end.min(self.next + widen(READ_BLOCK));
            if to == self.next {
                return Ok(0);
            }
            read_into(self.source, self.next, to, &mut self.buf).map_err(io::Error::other)?;
            self.next = to;
            self.at = 0;
        }
        let n = out.len().min(self.buf.len() - self.at);
        out[..n].copy_from_slice(&self.buf[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// Decodes the frames of a zstd source in order.
struct ZstdReader<'a, S: ByteSource> {
    source: &'a S,
    /// Offset of the first frame not yet decoded.
    next: u64,
    /// Compressed bytes decoded in parallel at once; 0 streams every frame.
    group: u64,
    ready: Vec<u8>,
    at: usize,
    stream: Option<StreamingDecoder<SourceReader<'a, S>, ruzstd::decoding::FrameDecoder>>,
    /// The frame at `next` expanded past its cap in a group: stream it.
    stream_next: bool,
}

impl<S: ByteSource + Sync> Read for ZstdReader<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        loop {
            if self.at < self.ready.len() {
                let n = out.len().min(self.ready.len() - self.at);
                out[..n].copy_from_slice(&self.ready[self.at..self.at + n]);
                self.at += n;
                return Ok(n);
            }
            if let Some(stream) = self.stream.as_mut() {
                let n = stream.read(out)?;
                if n > 0 {
                    return Ok(n);
                }
                check_checksum(&stream.decoder)?;
                self.stream = None;
                continue;
            }
            if self.next >= self.source.len() {
                return Ok(0);
            }
            self.refill()?;
        }
    }
}

/// Where a frame ends.
pub(crate) enum Frame {
    /// A frame that holds no data.
    Skippable(u64),
    /// A frame of data.
    Data(u64),
    /// A frame of data larger than the budget given.
    Larger,
}

impl<S: ByteSource + Sync> ZstdReader<'_, S> {
    /// Decodes the next group of frames into `ready`, or starts streaming the next
    /// frame when it alone is larger than a group, or expands more than
    /// [`expansion_cap`] allows: the memory a group takes is bounded by its compressed
    /// size, whatever the frames contain.
    fn refill(&mut self) -> Result<(), FrameError> {
        let len = self.source.len();
        if std::mem::take(&mut self.stream_next) {
            return self.start_stream(self.next);
        }
        let mut frames = Vec::new();
        let mut at = self.next;
        let mut budget = self.group;
        while at < len {
            match frame_end(self.source, at, budget)? {
                Frame::Skippable(end) => at = end,
                Frame::Data(end) => {
                    frames.push(at..end);
                    budget -= end - at;
                    at = end;
                }
                Frame::Larger => break,
            }
        }
        if frames.is_empty() {
            if at >= len {
                self.next = at;
                return Ok(());
            }
            return self.start_stream(at);
        }
        let decoded = par::map_ranges(frames.len(), ONE, |range| {
            decode_frame(self.source, frames[range.start].clone())
        });
        self.ready.clear();
        self.at = 0;
        self.next = at;
        for (frame, range) in decoded.into_iter().zip(&frames) {
            if let Some(content) = frame? {
                self.ready.extend_from_slice(&content);
            } else {
                // Streamed next, and the frames after it decoded again.
                self.next = range.start;
                self.stream_next = true;
                break;
            }
        }
        Ok(())
    }

    /// Streams the data frame at `at` (after any skippable frames), on one core.
    fn start_stream(&mut self, mut at: u64) -> Result<(), FrameError> {
        let end = loop {
            match frame_end(self.source, at, u64::MAX)? {
                Frame::Skippable(end) => at = end,
                Frame::Data(end) => break end,
                Frame::Larger => unreachable!("no frame is larger than u64::MAX"),
            }
        };
        let decoder = StreamingDecoder::new(SourceReader::new(self.source, at..end))
            .map_err(|e| FrameError::Damaged(e.to_string()))?;
        self.stream = Some(decoder);
        self.next = end;
        Ok(())
    }
}

/// Why the frames of a zstd source cannot be decoded.
#[derive(Debug)]
pub(crate) enum FrameError {
    Read(ReadError),
    Damaged(String),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(e) => write!(f, "{e}"),
            Self::Damaged(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for FrameError {}

impl From<ReadError> for FrameError {
    fn from(e: ReadError) -> Self {
        Self::Read(e)
    }
}

impl From<FrameError> for io::Error {
    fn from(e: FrameError) -> Self {
        match e {
            FrameError::Read(cause) => Self::other(cause),
            FrameError::Damaged(reason) => Self::new(io::ErrorKind::InvalidData, reason),
        }
    }
}

pub(crate) fn check_checksum(decoder: &ruzstd::decoding::FrameDecoder) -> Result<(), FrameError> {
    match (
        decoder.get_checksum_from_data(),
        decoder.get_calculated_checksum(),
    ) {
        (Some(stored), Some(computed)) if stored != computed => {
            Err(FrameError::Damaged("checksum mismatch".to_owned()))
        }
        _ => Ok(()),
    }
}

/// Most bytes a frame of `compressed` bytes may decode to in a parallel group. Text
/// compresses about 3–10× (an estimate); a frame that expands more is streamed instead.
const fn expansion_cap(compressed: u64) -> u64 {
    16 * compressed + (64 << 10)
}

/// The content of the frame at `range`, or `None` if it exceeds [`expansion_cap`].
fn decode_frame(
    source: &impl ByteSource,
    range: Range<u64>,
) -> Result<Option<Vec<u8>>, FrameError> {
    let cap = expansion_cap(range.end - range.start);
    let mut compressed = Vec::new();
    read_into(source, range.start, range.end, &mut compressed)?;
    let mut decoder = StreamingDecoder::new(compressed.as_slice())
        .map_err(|e| FrameError::Damaged(e.to_string()))?;
    let mut out = Vec::new();
    (&mut decoder)
        .take(cap + 1)
        .read_to_end(&mut out)
        .map_err(|e| FrameError::Damaged(e.to_string()))?;
    if widen(out.len()) > cap {
        return Ok(None);
    }
    check_checksum(&decoder.decoder)?;
    Ok(Some(out))
}

fn read_bytes<const N: usize>(source: &impl ByteSource, at: u64) -> Result<[u8; N], FrameError> {
    let mut bytes = [0_u8; N];
    if at
        .checked_add(widen(N))
        .is_none_or(|end| end > source.len())
    {
        return Err(FrameError::Damaged(
            "the data ends inside a frame".to_owned(),
        ));
    }
    source.read_at(at, &mut bytes)?;
    Ok(bytes)
}

/// The first `N` bytes at `at` of a block that ends at `end`, and how many of them are
/// in the block; the bytes past its end are zeros.
fn block_bytes<const N: usize>(
    source: &impl ByteSource,
    at: u64,
    end: u64,
) -> Result<([u8; N], usize), FrameError> {
    let n = usize::try_from(end.saturating_sub(at)).map_or(N, |n| n.min(N));
    let mut bytes = [0_u8; N];
    if n > 0 {
        if at + widen(n) > source.len() {
            return Err(FrameError::Damaged(
                "the data ends inside a frame".to_owned(),
            ));
        }
        source.read_at(at, &mut bytes[..n])?;
    }
    Ok((bytes, n))
}

/// A block that declares more than [`MAX_BLOCK`] bytes, in its size or in its literals
/// and sequences.
fn larger() -> FrameError {
    FrameError::Damaged("a zstd block declares more than 128 KiB".to_owned())
}

/// The bytes the literals of the compressed block `block` decode to (RFC 8878
/// § 3.1.1.3.1.1). A block whose literals and sequences (§ 3.1.1.3.2.1) pass
/// [`MAX_BLOCK`] is [`larger`]; one whose headers pass its end, or one of whose table
/// descriptions is damaged ([`fse_description`]), is damaged.
fn sections(source: &impl ByteSource, block: Range<u64>) -> Result<u64, FrameError> {
    let short = || FrameError::Damaged("a zstd block ends inside its headers".to_owned());
    let (head, _) = block_bytes::<5>(source, block.start, block.end)?;
    let kind = head[0] & 3;
    // Header bytes, and the width in bits of the size the literals decode to, which
    // starts at bit 4 (bit 3 in a header of one byte); a compressed size as wide follows.
    let (len, bits) = match (kind, (head[0] >> 2) & 3) {
        (0 | 1, 0 | 2) => (1, 5),
        (0 | 1, 1) => (2, 12),
        (0 | 1, _) => (3, 20),
        (_, 0 | 1) => (3, 10),
        (_, 2) => (4, 14),
        _ => (5, 18),
    };
    let mut header = [0_u8; 8];
    header[..len].copy_from_slice(&head[..len]);
    let header = u64::from_le_bytes(header);
    let literals = (header >> if len == 1 { 3 } else { 4 }) & ((1 << bits) - 1);
    let content = match kind {
        0 => literals,
        1 => 1,
        _ => header >> (4 + bits),
    };
    let start = block.start + widen(len);
    let at = start + content;
    let (count, n) = block_bytes::<4>(source, at, block.end)?;
    let (sequences, width) = match count {
        _ if n == 0 => return Err(short()),
        [b0 @ 0..128, ..] => (u64::from(b0), 1),
        [b0 @ 128..255, b1, ..] if n >= 2 => ((u64::from(b0 - 128) << 8) + u64::from(b1), 2),
        [255, b1, b2, _] if n >= 3 => (u64::from(u16::from_le_bytes([b1, b2])) + 0x7F00, 3),
        _ => return Err(short()),
    };
    // Each sequence copies a match of 3 bytes or more (RFC 8878 § 3.1.1.3.2.1.1).
    if literals + 3 * sequences > MAX_BLOCK {
        return Err(larger());
    }
    if kind == 2 {
        // The weights of a Huffman table, under 128 bytes of FSE (RFC 8878 § 4.2.1.2).
        let ([weights], _) = block_bytes::<1>(source, start, at.min(block.end))?;
        if weights < 128 {
            let end = (start + 1 + u64::from(weights)).min(at).min(block.end);
            let (bytes, n) = block_bytes::<127>(source, start + 1, end)?;
            fse_description(&bytes[..n], 256, 6)?;
        }
    }
    if sequences > 0 {
        if n <= width {
            return Err(short());
        }
        // The tables of literal lengths, offsets and match lengths, in this order:
        // their symbols and largest accuracy, and their modes, of which 1 is a byte and
        // 2 a description (RFC 8878 § 3.1.1.3.2.1).
        let mut at = at + widen(width) + 1;
        for (shift, symbols, max_log) in [(6, 36, 9), (4, 32, 8), (2, 53, 9)] {
            match (count[width] >> shift) & 3 {
                1 => at += 1,
                2 => {
                    let (bytes, n) = block_bytes::<128>(source, at, block.end)?;
                    at += fse_description(&bytes[..n], symbols, max_log)?;
                }
                _ => {}
            }
        }
    }
    Ok(literals)
}

/// The bytes the FSE table description at the start of `bytes` takes (RFC 8878
/// § 4.1.1), read as `ruzstd` 0.9.1 reads it. One of more than `symbols` counts, of an
/// accuracy above `max_log`, or that runs past `bytes` is damaged, as libzstd's
/// `FSE_readNCount` finds it: refused here, before ruzstd's list of counts grows with
/// each run of zeros it reads. A table of a block's sequences has at most 53 counts,
/// in under 90 bytes, so 128 bytes hold any description it does not refuse; a Huffman
/// table's is under 128 bytes.
fn fse_description(bytes: &[u8], symbols: u64, max_log: u32) -> Result<u64, FrameError> {
    let damaged = || FrameError::Damaged("a zstd table description is damaged".to_owned());
    let mut bit = 0;
    // The next `n` bits, the first one lowest.
    let read = |bit: &mut usize, n: u32| -> Result<u32, FrameError> {
        let mut value = 0;
        for i in 0..n {
            let byte = bytes.get(*bit / 8).ok_or_else(damaged)?;
            value |= u32::from((byte >> (*bit % 8)) & 1) << i;
            *bit += 1;
        }
        Ok(value)
    };
    let log = 5 + read(&mut bit, 4)?;
    if log > max_log {
        return Err(damaged());
    }
    let (total, mut sum, mut count) = (1_u32 << log, 0, 0);
    while sum < total {
        let most = total - sum + 1;
        let width = u32::BITS - most.leading_zeros();
        let raw = read(&mut bit, width)?;
        let (low, mask) = ((1 << width) - 1 - most, (1 << (width - 1)) - 1);
        let value = if raw & mask < low {
            bit -= 1;
            raw & mask
        } else if raw > mask {
            raw - low
        } else {
            raw
        };
        count += 1;
        match value {
            // A count of 0, then runs of up to three more.
            1 => loop {
                let run = read(&mut bit, 2)?;
                count += u64::from(run);
                if run < 3 || count > symbols {
                    break;
                }
            },
            0 => sum += 1,
            _ => sum += value - 1,
        }
        if count > symbols {
            return Err(damaged());
        }
    }
    Ok(widen(bit.div_ceil(8)))
}

/// Walks the headers of the frame at `at` (RFC 8878 § 3.1) to find its end, reading a
/// few bytes per block, and refuses a block that declares more than [`MAX_BLOCK`]
/// bytes, in its size or in its literals and sequences, or whose tables are damaged
/// ([`sections`]); gives up with [`Frame::Larger`] past `budget` bytes.
pub(crate) fn frame_end(
    source: &impl ByteSource,
    at: u64,
    budget: u64,
) -> Result<Frame, FrameError> {
    walk_frame(source, at, budget, |_| false).map(|(frame, _)| frame)
}

/// The fewest and the most bytes the blocks of a frame decode to.
#[derive(Clone, Copy, Default)]
struct Decoded {
    least: u64,
    most: u64,
}

/// [`frame_end`], and what the blocks walked decode to: a raw or RLE block its size, a
/// compressed block at least its literals and at most twice [`MAX_BLOCK`] (`ruzstd`
/// 0.9.1 checks a block's size after each sequence, not after the literals that follow
/// the last one). Gives up with
/// [`Frame::Larger`] too once what the blocks walked decode to is `enough`.
fn walk_frame(
    source: &impl ByteSource,
    at: u64,
    budget: u64,
    enough: impl Fn(Decoded) -> bool,
) -> Result<(Frame, Decoded), FrameError> {
    let magic = u32::from_le_bytes(read_bytes::<4>(source, at)?);
    if magic & SKIPPABLE_MASK == SKIPPABLE_MAGIC {
        let size = u32::from_le_bytes(read_bytes::<4>(source, at + 4)?);
        let end = at + 8 + u64::from(size);
        if end > source.len() {
            return Err(FrameError::Damaged(
                "the data ends inside a frame".to_owned(),
            ));
        }
        return Ok((Frame::Skippable(end), Decoded::default()));
    }
    if magic != ZSTD_MAGIC {
        return Err(FrameError::Damaged(
            "bytes that are not a zstd frame follow a frame".to_owned(),
        ));
    }
    let [descriptor] = read_bytes::<1>(source, at + 4)?;
    let single_segment = (descriptor >> 5) & 1 == 1;
    let header = 1
        + u64::from(!single_segment)
        + [0, 1, 2, 4][usize::from(descriptor & 3)]
        + match descriptor >> 6 {
            0 => u64::from(single_segment),
            1 => 2,
            2 => 4,
            _ => 8,
        };
    let mut pos = at + 4 + header;
    let mut decoded = Decoded::default();
    loop {
        let [b0, b1, b2] = read_bytes::<3>(source, pos)?;
        let block = u32::from_le_bytes([b0, b1, b2, 0]);
        let size = u64::from(block >> 3);
        let kind = (block >> 1) & 3;
        if size > MAX_BLOCK {
            return Err(larger());
        }
        let literals = if kind == 2 {
            sections(source, pos + 3..pos + 3 + size)?
        } else {
            size
        };
        decoded.least += literals;
        decoded.most += if kind == 2 { 2 * MAX_BLOCK } else { size };
        pos += 3 + match kind {
            1 => 1,
            3 => {
                return Err(FrameError::Damaged(
                    "a zstd block of reserved type".to_owned(),
                ));
            }
            _ => size,
        };
        if pos - at > budget || enough(decoded) {
            return Ok((Frame::Larger, decoded));
        }
        if block & 1 == 1 {
            break;
        }
    }
    if (descriptor >> 2) & 1 == 1 {
        pos += 4;
    }
    if pos - at > budget {
        return Ok((Frame::Larger, decoded));
    }
    if pos > source.len() {
        return Err(FrameError::Damaged(
            "the data ends inside a frame".to_owned(),
        ));
    }
    Ok((Frame::Data(pos), decoded))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    /// A source that records the furthest byte read.
    struct Furthest(Vec<u8>, AtomicU64);

    impl ByteSource for Furthest {
        fn len(&self) -> u64 {
            widen(self.0.len())
        }

        fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
            let end = offset + widen(buf.len());
            self.1.fetch_max(end, Ordering::Relaxed);
            let range = usize::try_from(offset).unwrap()..usize::try_from(end).unwrap();
            buf.copy_from_slice(&self.0[range]);
            Ok(())
        }
    }

    /// The walk that sizes a stream's decoder stops a frame once its blocks reach the
    /// bytes asked for and fill its window: of one frame of about 14 MB of text, it reads
    /// less than half, and sizes the decoder as the walk of the whole frame does.
    #[test]
    fn the_walk_of_a_large_frame_stops_once_it_knows_the_decoder() {
        let text: Vec<u8> = (0..1_000_000_u64)
            .flat_map(|i| format!("{i} {}\n", i * 7_919 % 1_000_003).into_bytes())
            .collect();
        let frame = ruzstd::encoding::compress_to_vec(
            &text[..],
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        let source = Furthest(frame, AtomicU64::new(0));
        let upto = (2 << 20) + 1;
        let most = zstd_decoder_upto(&source, upto).unwrap();
        let furthest = source.1.load(Ordering::Relaxed);
        assert!(
            furthest < source.len() / 2,
            "{furthest} of {}",
            source.len()
        );
        let whole = walk_frame(&source, 0, u64::MAX, |_| false).unwrap().1;
        let window = window(&source, 0).unwrap();
        assert_eq!(most, zstd_decoder(window.min(whole.most), u64::MAX));
    }

    /// A description of the table of literal lengths at its limits, 36 counts at an
    /// accuracy of 9 (RFC 8878 § 3.1.1.3.2.2), is read to its end, and refused with one
    /// count or one bit of accuracy less allowed.
    #[test]
    fn a_table_description_at_its_limits_is_read_to_its_end() {
        // Counts of 14 for 35 symbols and 22 for the last, written as libzstd's
        // `FSE_writeNCount` writes them.
        let mut bytes = vec![0xf4, 0xe0, 0xc1];
        bytes.extend([0xc3; 18]);
        bytes.extend([
            0xe3, 0xf1, 0x78, 0x3c, 0x1e, 0x8f, 0xc7, 0xe3, 0x79, 0x9e, 0xe7, 0x79, 0x1f,
        ]);
        assert_eq!(fse_description(&bytes, 36, 9).unwrap(), widen(bytes.len()));
        assert!(fse_description(&bytes, 35, 9).is_err());
        assert!(fse_description(&bytes, 36, 8).is_err());
    }
}
