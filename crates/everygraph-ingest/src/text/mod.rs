// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Text and CSV edge lists: one edge per line, read through a [`ByteSource`].
//!
//! [`TextReader::open`] looks at the first 64 KiB once and settles the [`Layout`]: the
//! compression (by magic bytes), the delimiter, whether the first line is a header,
//! which columns are the source, target, weight, time, type and extra columns, and
//! whether ids are integers or strings. [`TextReader::read`] then parses the whole
//! input and hands each [`Batch`] of rows to a function, in parallel through
//! [`everygraph_core::par`]; it can be called again for a second pass, because a
//! `ByteSource` is re-readable.
//!
//! - **Plain text** is cut into 4 MiB chunks at page-aligned offsets. A chunk owns the
//!   lines that start in it: it skips to the first line start and reads past its end up
//!   to the end of its last line. Chunk boundaries depend on the offsets only, so the
//!   batches are the same at any thread count.
//! - **gzip** (also several members, as `bgzip` writes) is inflated on one
//!   core, which is the bottleneck: inflate runs at 0.3–0.6 GB/s, 10–20× slower than
//!   parallel parsing (FINDINGS § B1). The command line warns and suggests
//!   decompressing once (`docs/ux-contract.md` § 6.2).
//! - **zstd** files with several frames (as `pzstd` writes them, or several files
//!   concatenated) have their frames decoded in parallel, a group of up to 16 MiB of
//!   compressed bytes at a time; a frame may decode to at most 16 times its size there,
//!   which bounds the memory of a group. A frame that is larger, or expands more, is
//!   decoded on one core, as is the single frame the `zstd` command writes (also with
//!   `-T`): about half the speed of gzip with the pure-Rust decoder.
//!
//! Decompressed text is parsed in 32 MiB windows, each cut at line ends into 4 MiB
//! pieces that are parsed in parallel. The rows are the same as from the plain file;
//! the batch boundaries are not.
//!
//! # Lines
//!
//! Lines end with `\n` or `\r\n`; the last one may lack it. A UTF-8 byte-order mark is
//! skipped. Empty lines and lines whose first non-blank byte is a comment character (`#`
//! and `%` by default) are skipped. A record cannot span lines: a quoted field with a
//! line break in it is reported as an unclosed quote. A line longer than 1 MiB is an
//! invalid row. Line numbers count from 1 and include the header and comments, as
//! `docs/ux-contract.md` § 6.1 asks.
//!
//! # Fields
//!
//! With a single-byte delimiter other than tab, fields follow RFC 4180: a field that
//! starts with `"` is quoted, `""` inside it is one `"`, and the delimiter may appear in
//! it. Blanks around a field are not part of it. Tab-separated values are not quoted
//! (IANA `text/tab-separated-values`; Wikipedia's clickstream has titles that start
//! with `"`). With [`Delimiter::Whitespace`] fields are separated by runs of spaces and
//! tabs, and there is no quoting either.
//!
//! # Invalid rows
//!
//! The whole input is always parsed and every invalid row counted ([`Summary`]). With
//! [`OnInvalid::Refuse`], the default, any invalid row makes [`TextReader::read`] return
//! [`TextError::InvalidRows`], and whatever the function made of the batches is
//! dropped; with [`OnInvalid::Skip`] the invalid rows are left out and counted. Either
//! way the first [`TextOptions::max_problems`] problems are kept, in line order, with
//! their line number, column, field span and an excerpt of the line.

mod decompress;
mod detect;
mod parse;
mod time;
pub(crate) mod tuning;

use std::alloc::Allocator;
use std::fmt;
use std::io::Read;
use std::num::NonZeroUsize;
use std::ops::Range;

use everygraph_core::{
    ByteSource, InsufficientBudget, Memory, MemoryKind, Pages, ReadError, par, widen,
};

pub(crate) use decompress::{Frame, check_checksum, frame_end};
pub(crate) use parse::truncate;
pub use parse::{Ids, Strings};

use crate::ids::Buf;
use tuning::{TUNING, Tuning};

/// How fields are separated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Delimiter {
    /// Detect it from the first lines: tab, comma, semicolon or `|` if one of them
    /// appears the same number of times on every line looked at, else whitespace.
    #[default]
    Auto,
    /// Runs of spaces and tabs, without quoting (SNAP and most edge lists).
    Whitespace,
    /// One byte, with RFC 4180 quoting unless it is a tab.
    Byte(u8),
}

/// Whether the first line that is not a comment names the columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Header {
    /// A header if a column is asked for by name; otherwise if the first line has a
    /// field named `from`, `to`, `source`, `target`, `src`, `dst`, `weight` or `time`
    /// (in any case), or if no field of it holds a digit while every following line
    /// looked at has one.
    #[default]
    Auto,
    /// The first line is a header.
    Present,
    /// There is no header.
    Absent,
}

/// A column, by position or by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnSelector {
    /// Position, from 0.
    Index(usize),
    /// Name in the header. An exact match wins; otherwise the match ignores ASCII case.
    Name(String),
}

impl From<usize> for ColumnSelector {
    fn from(index: usize) -> Self {
        Self::Index(index)
    }
}

impl From<&str> for ColumnSelector {
    fn from(name: &str) -> Self {
        Self::Name(name.to_owned())
    }
}

/// How the source and target fields are read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IdType {
    /// From the sources and targets of the first lines: [`IdType::Integer`] if each
    /// is a decimal integer below 2^64, else [`IdType::Signed`] if each is a decimal
    /// integer that fits in an `i64`, else [`IdType::String`]. A column that mixes
    /// negative integers with integers above `i64::MAX` is text: no 64-bit integer type
    /// holds both ([`Layout::ids_note`]).
    #[default]
    Auto,
    /// Decimal integers below 2^64. A larger value is an invalid row, never wrapped.
    Integer,
    /// Decimal integers from `i64::MIN` to `i64::MAX`, a negative one with a leading
    /// `-`. A value outside is an invalid row.
    Signed,
    /// Hexadecimal integers below 2^64, with or without a `0x` prefix. Wider
    /// hexadecimal keys (addresses, hashes) are read as [`IdType::String`]; the id
    /// dictionary recognizes and packs them.
    Hex,
    /// The bytes of the field, unquoted. Must not be empty.
    String,
}

/// The unit of a time column written as a number since 1970-01-01T00:00:00Z.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeUnit {
    /// Seconds, possibly with a fraction.
    #[default]
    Seconds,
    /// Milliseconds, possibly with a fraction.
    Milliseconds,
    /// Microseconds.
    Microseconds,
}

/// What to do with a row that cannot be read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnInvalid {
    /// Read the whole input, then refuse it if any row was invalid
    /// (`docs/ux-contract.md` M-6).
    #[default]
    Refuse,
    /// Leave invalid rows out, and count them.
    Skip,
}

/// How the bytes of the source are compressed, recognized by their first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compression {
    /// Plain text.
    None,
    /// gzip. Inflated on one core, which is the bottleneck of a gzip read (module docs).
    Gzip,
    /// Zstandard.
    Zstd,
}

impl fmt::Display for Compression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "plain text",
            Self::Gzip => "gzip",
            Self::Zstd => "zstd",
        })
    }
}

/// Options of [`TextReader::open`]. The default detects everything and refuses
/// invalid rows.
#[derive(Clone, Debug)]
pub struct TextOptions {
    /// How fields are separated.
    pub delimiter: Delimiter,
    /// Whether there is a header line.
    pub header: Header,
    /// Bytes that start a comment line (after leading blanks). Default `#` and `%`.
    pub comments: Vec<u8>,
    /// The source column. Default: the column named `from` or `source` if the header
    /// has the pair `from`/`to` or `source`/`target`, else the first.
    pub source: Option<ColumnSelector>,
    /// The target column. Default: `to` or `target` as for the source, else the second.
    pub target: Option<ColumnSelector>,
    /// A weight column, read as a 64-bit float.
    pub weight: Option<ColumnSelector>,
    /// A time column: a number in [`TextOptions::time_unit`] since the epoch, or ISO
    /// 8601 (`2024-03-02`, `2024-03-02T11:04:35Z`, `2024-03-02 11:04:35.25+01:00`).
    pub time: Option<ColumnSelector>,
    /// An edge-type column, kept as bytes.
    pub kind: Option<ColumnSelector>,
    /// Other columns to keep, as bytes, in this order.
    pub extra: Vec<ColumnSelector>,
    /// How ids are read.
    pub ids: IdType,
    /// The unit of numeric times.
    pub time_unit: TimeUnit,
    /// What to do with invalid rows.
    pub on_invalid: OnInvalid,
    /// How many problems to keep for the report; all are counted.
    pub max_problems: usize,
}

impl Default for TextOptions {
    fn default() -> Self {
        Self {
            delimiter: Delimiter::Auto,
            header: Header::Auto,
            comments: vec![b'#', b'%'],
            source: None,
            target: None,
            weight: None,
            time: None,
            kind: None,
            extra: Vec::new(),
            ids: IdType::Auto,
            time_unit: TimeUnit::Seconds,
            on_invalid: OnInvalid::Refuse,
            max_problems: 10,
        }
    }
}

/// What [`TextReader::open`] settled. Delimiter and id type are never `Auto` here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Compression of the source.
    pub compression: Compression,
    /// [`Delimiter::Whitespace`] or [`Delimiter::Byte`].
    pub delimiter: Delimiter,
    /// The names in the header, if there is one.
    pub header: Option<Vec<String>>,
    /// Position of the source column.
    pub source: usize,
    /// Position of the target column.
    pub target: usize,
    /// Position of the weight column.
    pub weight: Option<usize>,
    /// Position of the time column.
    pub time: Option<usize>,
    /// Position of the edge-type column.
    pub kind: Option<usize>,
    /// Positions of the extra columns, in the order of [`Batch::extra`].
    pub extra: Vec<usize>,
    /// [`IdType::Integer`], [`IdType::Signed`], [`IdType::Hex`] or [`IdType::String`].
    pub ids: IdType,
    /// Whether [`IdType::Auto`] chose [`IdType::String`] because the first lines mix
    /// negative integers with integers above `i64::MAX`. The dictionary then keeps
    /// every key as text, so that no key of either sign is an invalid row.
    pub ids_mixed_sign: bool,
}

impl Layout {
    /// Why the identifiers are read as they are, when the summary must say it.
    #[must_use]
    pub fn ids_note(&self) -> Option<&'static str> {
        self.ids_mixed_sign
            .then_some("negative and above 2^63 - 1: no 64-bit integer type holds both")
    }

    /// The name of a column in messages: its header name, else `column N` (from 1).
    #[must_use]
    pub fn column_name(&self, index: usize) -> String {
        match self.header.as_ref().and_then(|names| names.get(index)) {
            Some(name) => name.clone(),
            None => format!("column {}", index + 1),
        }
    }
}

/// Rows parsed from one part of the input, column by column; all columns have the
/// same length.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// Source ids.
    pub source: Ids,
    /// Target ids.
    pub target: Ids,
    /// Weights, if a weight column was chosen.
    pub weight: Option<Vec<f64>>,
    /// Times in microseconds since 1970-01-01T00:00:00Z, if a time column was chosen.
    pub time: Option<Vec<i64>>,
    /// Edge types, if a type column was chosen.
    pub kind: Option<Strings>,
    /// The extra columns, in the order of [`Layout::extra`].
    pub extra: Vec<Strings>,
}

impl Batch {
    /// Number of rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.source.len()
    }

    /// Whether there are no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Why a line is not a valid row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// The number of fields differs from the header's.
    FieldsNotHeader {
        /// Fields on the line.
        found: usize,
        /// Fields in the header.
        header: usize,
    },
    /// Fewer fields than the highest column asked for needs (no header).
    TooFewFields {
        /// Fields on the line.
        found: usize,
        /// Fields needed.
        needed: usize,
    },
    /// The field is empty.
    Empty,
    /// The field is not a decimal integer.
    NotAnInteger,
    /// The field is a negative integer, in a column whose first lines gave
    /// [`IdType::Integer`].
    Negative,
    /// The field is not a hexadecimal integer.
    NotHex,
    /// The integer does not fit in 64 bits.
    TooLarge,
    /// The integer does not fit in an `i64` ([`IdType::Signed`]).
    OutsideI64,
    /// The field is not a number.
    NotANumber,
    /// The field is neither a number nor an ISO 8601 date or time.
    NotATime,
    /// The time is too far from 1970 to be held in microseconds.
    TimeOutOfRange,
    /// A quoted field does not end on its line.
    UnclosedQuote,
    /// Something other than the delimiter follows a closing quote.
    TextAfterQuote,
    /// The line is longer than the limit.
    LineTooLong {
        /// The limit, in bytes.
        limit: usize,
    },
}

/// One invalid row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Line number, from 1, counting every line.
    pub line: u64,
    /// What is wrong.
    pub kind: ProblemKind,
    /// The column the problem is in, named as [`Layout::column_name`] does.
    pub column: Option<String>,
    /// Byte range of the offending field in the line, for carets.
    pub span: Option<Range<usize>>,
    /// The first 160 bytes of the line, without its line ending.
    pub excerpt: Vec<u8>,
}

impl fmt::Display for Problem {
    /// The sentence of `docs/ux-contract.md` § 6.1, without location or full stop:
    /// `5 fields where the header has 7`, `value is not a number`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let column = self.column.as_deref().unwrap_or("the field");
        let fields = |n: usize| {
            if n == 1 {
                "1 field".to_owned()
            } else {
                format!("{n} fields")
            }
        };
        match self.kind {
            ProblemKind::FieldsNotHeader { found, header } => {
                write!(f, "{} where the header has {header}", fields(found))
            }
            ProblemKind::TooFewFields { found, needed } => {
                write!(f, "{} where {needed} are needed", fields(found))
            }
            ProblemKind::Empty => write!(f, "{column} is empty"),
            ProblemKind::NotAnInteger => write!(f, "{column} is not an integer"),
            ProblemKind::Negative => write!(
                f,
                "{column} is negative, in a column read as unsigned integers from its first lines"
            ),
            ProblemKind::NotHex => write!(f, "{column} is not a hexadecimal integer"),
            ProblemKind::TooLarge => write!(f, "{column} is larger than {}", u64::MAX),
            ProblemKind::OutsideI64 => {
                write!(f, "{column} is not between {} and {}", i64::MIN, i64::MAX)
            }
            ProblemKind::NotANumber => write!(f, "{column} is not a number"),
            ProblemKind::NotATime => write!(f, "{column} is not a time"),
            ProblemKind::TimeOutOfRange => write!(f, "{column} is too far from 1970"),
            ProblemKind::UnclosedQuote => write!(f, "a quote is not closed"),
            ProblemKind::TextAfterQuote => write!(f, "text follows a closing quote"),
            ProblemKind::LineTooLong { limit } => {
                write!(f, "the line is longer than {limit} bytes")
            }
        }
    }
}

/// Counts of a whole read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Every line, including the header, comments and empty lines.
    pub lines: u64,
    /// Valid rows, handed out in batches.
    pub rows: u64,
    /// Invalid rows.
    pub invalid_rows: u64,
    /// The first [`TextOptions::max_problems`] problems, in line order.
    pub problems: Vec<Problem>,
}

/// The result of [`TextReader::read`].
#[derive(Debug)]
pub struct TextOutput<T> {
    /// What the function returned for each batch, in input order. The function is not
    /// called on empty batches.
    pub batches: Vec<T>,
    /// Counts.
    pub summary: Summary,
}

/// Why an input cannot be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum TextError {
    /// The byte source failed.
    Read(ReadError),
    /// The compressed stream is damaged or truncated.
    Damaged {
        /// Its compression.
        compression: Compression,
        /// What the decoder said.
        reason: String,
    },
    /// A column was asked for by a name the header does not have.
    UnknownColumn {
        /// The name asked for.
        name: String,
        /// The names in the header.
        header: Vec<String>,
    },
    /// A column was asked for by name, and the input has no header.
    NoHeader {
        /// The name asked for.
        name: String,
    },
    /// A column was asked for by a position the header does not have.
    BeyondHeader {
        /// The position asked for, from 0.
        index: usize,
        /// Columns in the header.
        header: usize,
    },
    /// Rows were invalid and [`OnInvalid::Refuse`] was in force.
    InvalidRows(Box<Summary>),
    /// The budget does not hold the sample the layout is settled from
    /// ([`TextReader::open_within`]).
    Budget(InsufficientBudget),
}

impl fmt::Display for TextError {
    /// The part of `Cannot read FILE: …` after the colon, without full stop.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(cause) => write!(f, "{cause}"),
            Self::Damaged {
                compression,
                reason,
            } => write!(f, "the {compression} data is damaged ({reason})"),
            Self::UnknownColumn { name, .. } => write!(f, "it has no column named {name}"),
            Self::NoHeader { name } => {
                write!(f, "it has no header, so there is no column named {name}")
            }
            Self::BeyondHeader { index, header } => write!(
                f,
                "column {} was asked for and the header has {header}",
                index + 1
            ),
            Self::InvalidRows(summary) => match summary.invalid_rows {
                1 => f.write_str("1 line is not a valid row"),
                n => write!(f, "{n} lines are not valid rows"),
            },
            Self::Budget(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TextError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(cause) => Some(cause),
            _ => None,
        }
    }
}

impl From<ReadError> for TextError {
    fn from(cause: ReadError) -> Self {
        Self::Read(cause)
    }
}

/// Bytes looked at by [`TextReader::open`], unless they hold no row whole.
const SAMPLE: usize = 64 << 10;

/// What [`TextReader::open_within`] reserves: the sample, and what a compressed source
/// is read through.
const LAYOUT_SAMPLE: &str = "text layout sample";

const ONE: NonZeroUsize = NonZeroUsize::MIN;

/// A text edge list ready to be read, once or several times.
#[derive(Debug)]
pub struct TextReader<S> {
    source: S,
    layout: Layout,
    plan: parse::CompiledLayout,
    /// Offset, in the decompressed text, of the first line after the header.
    data_start: u64,
    /// Lines before it.
    lines_before: u64,
    on_invalid: OnInvalid,
    max_problems: usize,
    tuning: Tuning,
}

impl<S: ByteSource + Sync> TextReader<S> {
    /// Looks at the start of `source` and settles its [`Layout`].
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] or [`TextError::Damaged`] if the first bytes cannot be read,
    /// and [`TextError::UnknownColumn`], [`TextError::NoHeader`] or
    /// [`TextError::BeyondHeader`] if a column asked for does not exist. An empty
    /// source is not an error: it has no rows.
    pub fn open(source: S, options: &TextOptions) -> Result<Self, TextError> {
        Self::open_tuned(source, options, TUNING)
    }

    /// [`open`](Self::open) with the sample the layout is settled from in the pages of
    /// `memory` and reserved there, and with it what a compressed source is read
    /// through and the names of a header; all given back before it returns, though the
    /// reader keeps the names in its [`Layout`]. [`open`](Self::open) holds the same on
    /// the heap, in no budget: for callers that hold no budget yet.
    ///
    /// # Errors
    ///
    /// As [`open`](Self::open), and [`TextError::Budget`] when `memory` does not hold
    /// the sample.
    pub fn open_within(
        source: S,
        options: &TextOptions,
        memory: &Memory,
    ) -> Result<Self, TextError> {
        Self::open_in(source, options, TUNING, Some(memory))
    }

    pub(crate) fn open_tuned(
        source: S,
        options: &TextOptions,
        tuning: Tuning,
    ) -> Result<Self, TextError> {
        Self::open_in(source, options, tuning, None)
    }

    fn open_in(
        source: S,
        options: &TextOptions,
        tuning: Tuning,
        memory: Option<&Memory>,
    ) -> Result<Self, TextError> {
        let compression = decompress::detect(&source)?;
        let pages = memory.map_or(Pages::HEAP, Memory::pages);
        let reserve = |bytes: u64| {
            memory
                .map(|m| m.reserve(LAYOUT_SAMPLE, MemoryKind::Anonymous, bytes))
                .transpose()
                .map_err(TextError::Budget)
        };
        // Past `SAMPLE` until it holds a header and a row whole, up to two of the longest
        // lines. One byte more is read, to know whether the text goes on.
        let most = SAMPLE.max(2 * tuning.max_line);
        // Plain text is read as it is, without the reader's buffer of a whole read.
        let (_reading, mut reader) = match compression {
            Compression::None => (None, None),
            _ => (
                reserve(decompress::reading_bytes(
                    &source,
                    compression,
                    widen(most + 1),
                )?)?,
                Some(decompress::reader(
                    &source,
                    compression,
                    false,
                    tuning.zstd_group,
                )?),
            ),
        };
        let room = |want: usize| -> Buf<u8> {
            let mut sample = Vec::new_in(pages.allocator());
            sample.reserve_exact(want + 1);
            sample
        };
        let mut want = SAMPLE;
        let mut held = reserve(widen(want + 1))?;
        let mut sample = room(want);
        let complete = loop {
            match &mut reader {
                Some(reader) => decompress::fill(reader, &mut sample, want + 1, compression)?,
                None => {
                    let at = widen(sample.len());
                    let end = source.len().min(widen(want + 1));
                    extend_from(&source, at, end, &mut sample)?;
                }
            }
            if sample.len() <= want {
                break true;
            }
            if want == most || detect::holds_a_row(&sample[..want], &options.comments) {
                break false;
            }
            want = (2 * want).min(most);
            // The sample read and the room it is copied to, both held until it is.
            let more = reserve(widen(want + 1))?;
            let mut larger = room(want);
            larger.extend_from_slice(&sample);
            sample = larger;
            held = more;
        };
        sample.truncate(want);
        drop(reader);
        let mut names = None;
        let found = detect::detect(&sample, complete, options, &mut |bytes| {
            names = reserve(bytes)?;
            Ok(())
        })?;
        drop((sample, held));
        let layout = Layout {
            compression,
            ..found.layout
        };
        let plan = parse::CompiledLayout::new(&layout, options, tuning.max_line);
        Ok(Self {
            source,
            layout,
            plan,
            data_start: found.data_start,
            lines_before: found.lines_before,
            on_invalid: options.on_invalid,
            max_problems: options.max_problems,
            tuning,
        })
    }

    /// What [`open`](Self::open) settled.
    #[must_use]
    pub const fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The source.
    #[must_use]
    pub const fn source(&self) -> &S {
        &self.source
    }

    /// What is done with rows that cannot be read.
    #[must_use]
    pub const fn on_invalid(&self) -> OnInvalid {
        self.on_invalid
    }

    /// Bytes of text in a block, the last excepted.
    #[must_use]
    pub const fn block_bytes(&self) -> usize {
        self.tuning.chunk
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn open_with_chunk(
        source: S,
        options: &TextOptions,
        chunk: usize,
    ) -> Result<Self, TextError> {
        // Lines of a few fields, and pieces of a few rows, so that tests cross their
        // boundaries.
        let tuning = Tuning {
            chunk,
            step: chunk.min(TUNING.step),
            max_line: chunk.clamp(256, TUNING.max_line),
            piece_rows: 3,
            ..TUNING
        };
        Self::open_tuned(source, options, tuning)
    }

    /// Parses every row and calls `f` on each batch, possibly in parallel; returns what
    /// `f` returned, in input order, and the counts.
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] or [`TextError::Damaged`] if the bytes cannot be read, and
    /// [`TextError::InvalidRows`] under [`OnInvalid::Refuse`] if any row is invalid
    /// (the whole input is read first, so that the count is exact).
    pub fn read<T, F>(&self, f: F) -> Result<TextOutput<T>, TextError>
    where
        T: Send,
        F: Fn(Batch) -> T + Send + Sync,
    {
        let mut out = Collector::new(self.lines_before, self.max_problems);
        match self.layout.compression {
            Compression::None => self.read_plain(&f, &mut out)?,
            compression => {
                let mut reader =
                    decompress::reader(&self.source, compression, true, self.tuning.zstd_group)?;
                decompress::skip(&mut reader, self.data_start, compression)?;
                self.read_stream(&mut reader, compression, &f, &mut out)?;
            }
        }
        let (batches, summary) = out.finish();
        if summary.invalid_rows > 0 && self.on_invalid == OnInvalid::Refuse {
            return Err(TextError::InvalidRows(Box::new(summary)));
        }
        Ok(TextOutput { batches, summary })
    }

    fn read_plain<T, F>(&self, f: &F, out: &mut Collector<T>) -> Result<(), TextError>
    where
        T: Send,
        F: Fn(Batch) -> T + Send + Sync,
    {
        let count = self.plain_blocks()?;
        let parts = par::map_ranges(count, ONE, |range| self.parse_block(range.start, f));
        for part in parts {
            part?.into_iter().for_each(|part| out.push(part));
        }
        Ok(())
    }

    /// Number of chunks of a plain-text source.
    fn plain_blocks(&self) -> Result<usize, TextError> {
        let len = self.source.len();
        let chunk = widen(self.tuning.chunk);
        let count = len.div_ceil(chunk).saturating_sub(self.data_start / chunk);
        // More chunks than fit in memory cannot be indexed anyway.
        Ok(usize::try_from(count).map_err(|_| oversized(len))?)
    }

    /// Parses chunk `block` of a plain-text source, `f` called on each batch.
    fn parse_block<T>(
        &self,
        block: usize,
        f: &impl Fn(Batch) -> T,
    ) -> Result<Vec<PartOutput<T>>, TextError> {
        let mut buf = Vec::with_capacity(self.text_bytes());
        let (segment, tail) = self.block_text(block, &mut buf)?;
        Ok(self.parse(&buf[segment], tail.map(|t| &buf[t]), f))
    }

    /// The parts of `text` and `overlong` ([`parse::CompiledLayout::parse`]), in batches of at most
    /// a piece's rows, `f` called on each.
    fn parse<T>(
        &self,
        text: &[u8],
        overlong: Option<&[u8]>,
        f: &impl Fn(Batch) -> T,
    ) -> Vec<PartOutput<T>> {
        let mut parts = Vec::new();
        let most = self.tuning.piece_rows;
        self.plan
            .parse(text, overlong, most, |part| parts.push(part.into_output(f)));
        parts
    }

    /// Reads the text of chunk `block` into `buf`, as [`chunk_lines`](Self::chunk_lines)
    /// does.
    fn block_text<A: Allocator>(
        &self,
        block: usize,
        buf: &mut Vec<u8, A>,
    ) -> Result<(Range<usize>, Option<Range<usize>>), ReadError> {
        let (len, chunk) = (self.source.len(), widen(self.tuning.chunk));
        let k = self.data_start / chunk + widen(block);
        let start = (k * chunk).max(self.data_start);
        let end = ((k + 1) * chunk).min(len);
        self.chunk_lines(start, end, buf)
    }

    /// The most bytes [`chunk_lines`](Self::chunk_lines) reads: a chunk and the byte
    /// before it, then the rest of its last line in steps, up to the longest line.
    pub(crate) const fn text_bytes(&self) -> usize {
        self.tuning.chunk + 1 + self.tuning.max_line + self.tuning.step
    }

    /// Buffers to read blocks in with [`read_block_into`](Self::read_block_into), the
    /// text's from `pages`.
    #[must_use]
    pub fn block_buffers(&self, pages: Pages) -> BlockBuffers {
        let rows = self.tuning.piece_rows;
        let mut text = Vec::new_in(pages.allocator());
        text.reserve_exact(self.text_bytes());
        BlockBuffers {
            text,
            part: parse::Partial::new(self.plan.empty_batch(rows, self.tuning.max_line), rows),
        }
    }

    /// The bytes [`Tallies`] holds for each block: its counts.
    #[must_use]
    pub const fn tally_bytes(&self) -> u64 {
        widen(size_of::<Option<Tally>>())
    }

    /// The most bytes the problems of a block hold ([`Pieces::tally`]): at most one for
    /// each line that is not blank, and [`TextOptions::max_problems`].
    #[must_use]
    pub fn problems_bytes(&self) -> u64 {
        // A line that is not blank holds a byte and its end.
        self.plan.problems_bytes(widen(self.text_bytes()) / 2 + 1)
    }

    /// The tallies of the `blocks` blocks of this input, none recorded yet.
    #[must_use]
    pub fn tallies(&self, blocks: usize) -> Tallies {
        Tallies {
            blocks: (0..blocks).map(|_| None).collect(),
            first: Vec::new(),
            most: self.max_problems,
        }
    }

    /// Most rows of a piece of a block ([`Pieces`]).
    #[must_use]
    pub const fn piece_rows(&self) -> usize {
        self.tuning.piece_rows
    }

    /// The most pieces of a block ([`Pieces`]) beyond one for each
    /// [`piece_rows`](Self::piece_rows) of its rows: its last one, and those that end
    /// where a column of strings has no room for the next line. Such a piece and the
    /// one after it hold more text than the longest line, and a block holds at most
    /// the text of [`block_memory`](Self::block_memory).
    #[must_use]
    pub fn block_pieces(&self) -> usize {
        if self.plan.string_columns() == 0 {
            1
        } else {
            1 + 2 * (self.text_bytes().div_ceil(self.tuning.max_line) - 1)
        }
    }

    /// The bytes [`BlockBuffers`] hold: the most text of a block, and the rows of a
    /// piece, each column of strings with room for the longest line.
    #[must_use]
    pub fn block_memory(&self) -> u64 {
        let piece = self
            .plan
            .batch_bytes(self.tuning.piece_rows, self.tuning.max_line);
        widen(self.text_bytes()) + piece
    }

    /// Reads block `block` of a plain-text source into `buffers`, whose rows
    /// [`Pieces`] then parses piece by piece: in no more memory than the buffers hold
    /// (unlike [`read_block`](Self::read_block)), whatever the block's lines.
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] if the bytes cannot be read.
    ///
    /// # Panics
    ///
    /// If the source is compressed, or `block` is not below [`blocks`](Self::blocks).
    pub fn read_block_into<'b>(
        &self,
        block: usize,
        buffers: &'b mut BlockBuffers,
    ) -> Result<Pieces<'_, 'b>, TextError> {
        self.check_block(block)?;
        let (segment, overlong) = self.block_text(block, &mut buffers.text)?;
        let part = &mut buffers.part;
        part.lines = 0;
        part.invalid = 0;
        part.problems.clear();
        Ok(Pieces {
            plan: &self.plan,
            buffers,
            segment,
            overlong,
            rows: 0,
        })
    }

    fn check_block(&self, block: usize) -> Result<(), TextError> {
        let blocks = self.blocks()?;
        assert!(
            blocks.is_some_and(|b| block < b),
            "block {block} of a source with {blocks:?} blocks"
        );
        Ok(())
    }

    /// The number of blocks of a plain-text source, which [`read_block`](Self::read_block)
    /// reads one at a time; `None` for a compressed one, which can only be read whole
    /// ([`decompress_into`](Self::decompress_into) makes a plain copy). Blocks are the
    /// chunks [`read`](Self::read) hands out, cut by offsets only, so they are the same
    /// at any thread count.
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] for a source with more chunks than this platform can count.
    pub fn blocks(&self) -> Result<Option<usize>, TextError> {
        match self.layout.compression {
            Compression::None => self.plain_blocks().map(Some),
            _ => Ok(None),
        }
    }

    /// Parses block `block` of a plain-text source: its valid rows, and a [`Tally`] of
    /// its lines and problems for [`summarize`](Self::summarize).
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] if the bytes cannot be read.
    ///
    /// # Panics
    ///
    /// If the source is compressed, or `block` is not below [`blocks`](Self::blocks).
    pub fn read_block(&self, block: usize) -> Result<(Batch, Tally), TextError> {
        self.check_block(block)?;
        let mut buf = Vec::with_capacity(self.text_bytes());
        let (segment, tail) = self.block_text(block, &mut buf)?;
        let mut whole = None;
        let tail = tail.map(|t| &buf[t]);
        self.plan
            .parse(&buf[segment], tail, usize::MAX, |part| whole = Some(part));
        let part = whole.expect("one part of any number of rows");
        let rows = widen(part.batch.len());
        let tally = Tally(PartOutput {
            value: None,
            lines: part.lines,
            rows,
            invalid: part.invalid,
            problems: part.problems,
        });
        Ok((part.batch, tally))
    }

    /// The counts of a whole read from the tallies of every block, in block order, as
    /// [`read`](Self::read) returns them.
    ///
    /// # Errors
    ///
    /// [`TextError::InvalidRows`] under [`OnInvalid::Refuse`] if any row is invalid.
    pub fn summarize(
        &self,
        tallies: impl IntoIterator<Item = Tally>,
    ) -> Result<Summary, TextError> {
        let mut out = Collector::<()>::new(self.lines_before, self.max_problems);
        for tally in tallies {
            out.push(tally.0);
        }
        let (_, summary) = out.finish();
        if summary.invalid_rows > 0 && self.on_invalid == OnInvalid::Refuse {
            return Err(TextError::InvalidRows(Box::new(summary)));
        }
        Ok(summary)
    }

    /// Writes the whole decompressed text, header and comments included, to `out`, and
    /// returns its length: a plain copy that [`TextReader::open`] reads with the same
    /// layout and the same line numbers, in blocks.
    ///
    /// # Errors
    ///
    /// [`TextError::Read`] or [`TextError::Damaged`] if the source cannot be read, and
    /// [`TextError::Read`] if `out` fails.
    pub fn decompress_into(&self, out: &mut dyn std::io::Write) -> Result<u64, TextError> {
        let compression = self.layout.compression;
        let mut reader =
            decompress::reader(&self.source, compression, true, self.tuning.zstd_group)?;
        let mut buf = vec![0_u8; self.tuning.window];
        let mut total = 0;
        loop {
            let n = decompress::read_some(&mut reader, &mut buf, compression)?;
            if n == 0 {
                return Ok(total);
            }
            out.write_all(&buf[..n])
                .map_err(|e| TextError::Read(ReadError::Backend(Box::new(e))))?;
            total += widen(n);
        }
    }

    /// Reads the lines that start in `start..end` into `buf`. Returns the range of
    /// `buf` holding whole lines, and the start of a last line too long to read whole.
    fn chunk_lines<A: Allocator>(
        &self,
        start: u64,
        end: u64,
        buf: &mut Vec<u8, A>,
    ) -> Result<(Range<usize>, Option<Range<usize>>), ReadError> {
        let len = self.source.len();
        let lead = u64::from(start > self.data_start);
        read_into(&self.source, start - lead, end, buf)?;
        let first = if lead == 0 {
            0
        } else if buf[0] == b'\n' {
            1
        } else {
            match find(b'\n', &buf[1..]) {
                Some(k) => k + 2,
                None => return Ok((0..0, None)),
            }
        };
        if end == len || buf.last() == Some(&b'\n') || first == buf.len() {
            return Ok((first..buf.len(), None));
        }
        let tail = rfind(b'\n', &buf[first..]).map_or(first, |k| first + k + 1);
        let mut at = end;
        loop {
            if buf.len() - tail > self.tuning.max_line {
                return Ok((first..tail, Some(tail..buf.len())));
            }
            let next = (at + widen(self.tuning.step)).min(len);
            let old = buf.len();
            extend_from(&self.source, at, next, buf)?;
            at = next;
            if let Some(k) = find(b'\n', &buf[old..]) {
                buf.truncate(old + k + 1);
                return Ok((first..buf.len(), None));
            }
            if at == len {
                return Ok((first..buf.len(), None));
            }
        }
    }

    fn read_stream<T, F>(
        &self,
        reader: &mut dyn Read,
        compression: Compression,
        f: &F,
        out: &mut Collector<T>,
    ) -> Result<(), TextError>
    where
        T: Send,
        F: Fn(Batch) -> T + Send + Sync,
    {
        let tuning = self.tuning;
        let mut buf: Vec<u8> = Vec::new();
        // Inside a line found too long, whose end has not been read yet.
        let mut skipping = false;
        loop {
            let want = tuning.window.max(buf.len() + tuning.step);
            let before = buf.len();
            let mut limited = (&mut *reader).take(widen(want - before));
            decompress::read_all(&mut limited, &mut buf, compression)?;
            let eof = buf.len() < want;
            if skipping {
                match find(b'\n', &buf[before..]) {
                    Some(k) => {
                        buf.drain(..before + k + 1);
                        skipping = false;
                    }
                    None => {
                        buf.clear();
                        if eof {
                            return Ok(());
                        }
                        continue;
                    }
                }
            }
            let cut = if eof {
                buf.len()
            } else {
                rfind(b'\n', &buf).map_or(0, |k| k + 1)
            };
            if cut == 0 {
                if eof {
                    return Ok(());
                }
                if buf.len() > tuning.max_line {
                    self.parse(&[], Some(&buf), f)
                        .into_iter()
                        .for_each(|part| out.push(part));
                    buf.clear();
                    skipping = true;
                }
                continue;
            }
            let pieces = split_lines(&buf[..cut], tuning.piece);
            let parts = par::map_ranges(pieces.len() - 1, ONE, |range| {
                self.parse(&buf[pieces[range.start]..pieces[range.start + 1]], None, f)
            });
            for part in parts.into_iter().flatten() {
                out.push(part);
            }
            buf.drain(..cut);
            if eof && buf.is_empty() {
                return Ok(());
            }
        }
    }
}

/// Boundaries of pieces of about `size` bytes that end at line ends; `text` ends at a
/// line end or at the end of the input.
fn split_lines(text: &[u8], size: usize) -> Vec<usize> {
    let mut bounds = vec![0];
    let mut at = 0;
    while at < text.len() {
        let from = at + size.min(text.len() - at);
        at = if from >= text.len() {
            text.len()
        } else {
            find(b'\n', &text[from - 1..]).map_or(text.len(), |k| from + k)
        };
        bounds.push(at);
    }
    bounds
}

/// The memory one block is read in ([`TextReader::read_block_into`]): its text and the
/// rows of one piece. Made once by [`TextReader::block_buffers`] and kept from block to
/// block, it holds [`TextReader::block_memory`] bytes and never grows.
#[derive(Debug)]
pub struct BlockBuffers {
    text: Buf<u8>,
    part: parse::Partial,
}

#[cfg(feature = "test-hooks")]
impl BlockBuffers {
    /// Bytes held, with the room reserved: [`TextReader::block_memory`] at any time.
    pub(crate) fn held(&self) -> u64 {
        widen(self.text.capacity()) + parse::heap_bytes(&self.part.batch)
    }
}

/// The rows of one block, piece by piece ([`TextReader::read_block_into`]).
#[derive(Debug)]
pub struct Pieces<'r, 'b> {
    plan: &'r parse::CompiledLayout,
    buffers: &'b mut BlockBuffers,
    /// The text not parsed yet.
    segment: Range<usize>,
    /// A last line too long to have been read whole.
    overlong: Option<Range<usize>>,
    rows: u64,
}

impl Pieces<'_, '_> {
    /// The valid rows of the next piece, in input order; `None` after the last.
    ///
    /// # Panics
    ///
    /// Never: a line that fits [`TextReader::block_memory`] fits an empty piece.
    #[expect(
        clippy::should_implement_trait,
        reason = "each piece borrows the buffers, which `Iterator` cannot express"
    )]
    pub fn next(&mut self) -> Option<&Batch> {
        let BlockBuffers { text, part } = &mut *self.buffers;
        parse::truncate(&mut part.batch, 0);
        while part.batch.is_empty() && !self.segment.is_empty() {
            let parsed = self.plan.parse_lines(&text[self.segment.clone()], part);
            assert!(parsed > 0, "a line fits an empty piece");
            self.segment.start += parsed;
        }
        if part.batch.is_empty() {
            if let Some(overlong) = self.overlong.take() {
                self.plan.overlong(part, &text[overlong]);
            }
            return None;
        }
        self.rows += widen(part.batch.len());
        Some(&part.batch)
    }

    /// The tally of the block, once its rows are read.
    #[must_use]
    pub fn tally(mut self) -> Tally {
        while self.next().is_some() {}
        let part = &mut self.buffers.part;
        let mut problems = std::mem::take(&mut part.problems);
        // No room beyond its problems: what `TextReader::tally_bytes` counts.
        problems.shrink_to_fit();
        Tally(PartOutput {
            value: None,
            lines: part.lines,
            rows: self.rows,
            invalid: part.invalid,
            problems,
        })
    }
}

/// The tallies of every block of an input, recorded in any order and more than once,
/// for [`TextReader::summarize`]: each block's counts, and of their problems only the
/// first of the input, as many as are kept, so that they hold the problems of a block or
/// two at most, whatever the number of blocks.
#[derive(Debug)]
pub struct Tallies {
    blocks: Vec<Option<Tally>>,
    /// The first problems by block, then line.
    first: Vec<(usize, Problem)>,
    most: usize,
}

impl Tallies {
    /// Records the tally of block `block`; whether it is the first of that block. A
    /// later one, of the same text, replaces it and its problems are not kept again.
    pub fn record(&mut self, block: usize, mut tally: Tally) -> bool {
        let mut problems = std::mem::take(&mut tally.0.problems);
        let first = self.blocks[block].replace(tally).is_none();
        let at = self.first.partition_point(|&(b, _)| b < block);
        if first && at < self.most && !problems.is_empty() {
            // The problems past the most kept are dropped before the rest are added, so
            // that the list never holds more than the most.
            problems.truncate(self.most - at);
            self.first.truncate(self.most - problems.len());
            grow_within(&mut self.first, problems.len(), self.most);
            let kept = problems.into_iter().map(|p| (block, p));
            self.first.splice(at..at, kept);
        }
        first
    }

    /// The tally of every block recorded, in block order, with the problems kept.
    pub fn into_tallies(self) -> impl Iterator<Item = Tally> {
        let mut blocks = self.blocks;
        let mut first = self.first;
        // Each block's problems, from the last block, in as many slots as there are.
        while let Some(&(block, _)) = first.last() {
            let start = first.partition_point(|&(b, _)| b < block);
            let problems = first.drain(start..).map(|(_, p)| p);
            if let Some(tally) = &mut blocks[block] {
                tally.0.problems = problems.collect();
            }
        }
        blocks.into_iter().flatten()
    }
}

/// The lines, rows and problems of one block ([`TextReader::read_block`]), for
/// [`TextReader::summarize`].
#[derive(Debug)]
pub struct Tally(PartOutput<()>);

impl Tally {
    /// Valid rows of the block.
    #[must_use]
    pub fn rows(&self) -> u64 {
        self.0.rows
    }
}

/// The output of one part: what `f` made of its batch, and its counts.
#[derive(Debug)]
struct PartOutput<T> {
    /// `None` for a part without valid rows: `f` is not called on empty batches.
    value: Option<T>,
    lines: u64,
    rows: u64,
    invalid: u64,
    /// Line numbers from 0, relative to the part.
    problems: Vec<Problem>,
}

impl parse::Partial {
    fn into_output<T>(self, f: &impl Fn(Batch) -> T) -> PartOutput<T> {
        PartOutput {
            rows: widen(self.batch.len()),
            value: (!self.batch.is_empty()).then(|| f(self.batch)),
            lines: self.lines,
            invalid: self.invalid,
            problems: self.problems,
        }
    }
}

/// Puts the parts together in input order: absolute line numbers, totals, and the
/// first problems.
struct Collector<T> {
    batches: Vec<T>,
    summary: Summary,
    max_problems: usize,
}

impl<T> Collector<T> {
    fn new(lines_before: u64, max_problems: usize) -> Self {
        Self {
            batches: Vec::new(),
            summary: Summary {
                lines: lines_before,
                ..Summary::default()
            },
            max_problems,
        }
    }

    fn push(&mut self, part: PartOutput<T>) {
        let base = self.summary.lines + 1;
        let room = self.max_problems - self.summary.problems.len();
        let more = part.problems.len().min(room);
        grow_within(&mut self.summary.problems, more, self.max_problems);
        self.summary
            .problems
            .extend(part.problems.into_iter().take(room).map(|mut problem| {
                problem.line += base;
                problem
            }));
        self.summary.lines += part.lines;
        self.summary.rows += part.rows;
        self.summary.invalid_rows += part.invalid;
        self.batches.extend(part.value);
    }

    fn finish(self) -> (Vec<T>, Summary) {
        (self.batches, self.summary)
    }
}

/// Makes room in `v` for `more` items, `len + more` at most `most`: twice the room it had,
/// at least 4, and never more than `most` (`parse::CompiledLayout::problems_bytes` counts it).
fn grow_within<T>(v: &mut Vec<T>, more: usize, most: usize) {
    let needed = v.len() + more;
    if needed > v.capacity() {
        let room = needed.max(2 * v.capacity()).max(4).min(most);
        v.reserve_exact(room - v.len());
    }
}

fn oversized(len: u64) -> ReadError {
    ReadError::Backend(format!("a source of {len} bytes is too large for this platform").into())
}

/// Replaces the contents of `buf` with the bytes `start..end` of `source`.
fn read_into<A: Allocator>(
    source: &impl ByteSource,
    start: u64,
    end: u64,
    buf: &mut Vec<u8, A>,
) -> Result<(), ReadError> {
    let n = usize::try_from(end - start).map_err(|_| oversized(end - start))?;
    // Resized, not cleared: the bytes are overwritten, so only growth is zeroed.
    buf.resize(n, 0);
    source.read_at(start, buf)
}

fn extend_from<A: Allocator>(
    source: &impl ByteSource,
    start: u64,
    end: u64,
    buf: &mut Vec<u8, A>,
) -> Result<(), ReadError> {
    let n = usize::try_from(end - start).map_err(|_| oversized(end - start))?;
    let old = buf.len();
    buf.resize(old + n, 0);
    source.read_at(start, &mut buf[old..])
}

fn find(byte: u8, haystack: &[u8]) -> Option<usize> {
    haystack.iter().position(|&b| b == byte)
}

fn rfind(byte: u8, haystack: &[u8]) -> Option<usize> {
    haystack.iter().rposition(|&b| b == byte)
}
