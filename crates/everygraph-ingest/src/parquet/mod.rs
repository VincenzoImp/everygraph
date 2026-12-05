// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Parquet edge tables: one edge per row, read through a [`ByteSource`] into the
//! [`Batch`]es of the text reader, row group by row group.
//!
//! The values are decoded by the column readers of arrow-rs's `parquet` crate
//! (definition levels, the plain, dictionary, delta and byte-stream-split encodings).
//! Everything before them is this module's own, because a Parquet file declares sizes
//! that a reader must not trust (`docs/research/review-2026-12/r7-trust/synthesis.md`,
//! T6): `parquet` allocates from a footer's list lengths and a page's declared sizes
//! before it has read the bytes behind them, and it has no fuzz target of its own.
//!
//! - **The footer** must lie inside the file. Its Thrift is read by a decoder that
//!   checks each declared length against the bytes left and allocates nothing; what is
//!   kept of it (the columns at the top of the schema, the chunks of the columns read)
//!   is reserved in the ledger before each vector grows. Every column chunk must lie
//!   between the magic at the start and the footer.
//! - **The pages** of every chunk read are walked at [`ParquetReader::open`], before any
//!   value is decoded: each page lies inside its chunk; it declares no more bytes than
//!   its codec can make of its compressed bytes (a page of `n` uncompressed bytes holds
//!   exactly `n`, Snappy at most `64n / 3`, gzip `1032n`, zstd `32768n`); a dictionary
//!   comes first and holds no more values than its bytes can; the data pages hold the
//!   chunk's values exactly, in encodings the column's type allows. The walk also finds
//!   the largest page and dictionary, from which the memory of a row group is counted
//!   ([`ParquetReader::row_group_memory`]).
//! - **Decoding** a row group reserves that memory first. A page is decompressed into a
//!   buffer of exactly its declared size, and refused if it makes more or fewer bytes.
//!   Its definition levels are counted and its values walked before `parquet` sees
//!   them (module `check`): the lengths of plain and delta-encoded byte arrays, and the
//!   counts of delta runs, from which `parquet` allocates. A panic of `parquet` is
//!   caught all the same and becomes [`ParquetError::InvalidInput`].
//!
//! The work of a read is linear in the rows the row groups declare
//! ([`ParquetLayout::rows`]): a run-length encoding makes many rows of a few bytes, so
//! a caller that bounds its work looks at that count first.
//!
//! # Columns
//!
//! Only columns at the top of the schema, neither nested nor repeated, are read. Ids are
//! integers (`INT32`, `INT64`: signed ones give [`Ids::Signed`], unsigned ones
//! [`Ids::Integer`]) or bytes (`BYTE_ARRAY`, `FIXED_LEN_BYTE_ARRAY`). A weight
//! is any integer or floating-point column, read as a 64-bit float. A time is a
//! `TIMESTAMP` (milliseconds, microseconds or nanoseconds, the last truncated), a
//! `DATE`, an `INT96` timestamp, or a number in [`ParquetOptions::time_unit`]. The type
//! and extra columns are bytes. A null in a column read makes its row invalid.
//!
//! Pages may be uncompressed or compressed with Snappy, gzip or zstd; LZ4, Brotli and
//! LZO are refused, as are encrypted files and column chunks in other files.

mod check;
mod decode;
mod meta;
mod pages;
mod thrift;

use std::fmt;
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, PoisonError};

use everygraph_core::{
    ByteSource, InsufficientBudget, Memory, MemoryError, MemoryKind, ReadError, Reservation, par,
    widen,
};

use crate::text::{Batch, Column, IdType, Ids, OnInvalid, Strings, TimeUnit, truncate};
use decode::{Cell, column_bytes, value_bytes};
use meta::{Codec, Field, Footer, Leaf, Logical, Physical, Unit};
use pages::ChunkPlan;

/// Options of [`ParquetReader::open`]. The default reads the source and target columns
/// the text reader would pick by name, else the first two, and refuses invalid rows.
#[derive(Clone, Debug)]
pub struct ParquetOptions {
    /// The source column. Default: the column named `from` or `source` if the table has
    /// the pair `from`/`to` or `source`/`target`, else the first.
    pub source: Option<Column>,
    /// The target column. Default: `to` or `target` as for the source, else the second.
    pub target: Option<Column>,
    /// A weight column, read as a 64-bit float.
    pub weight: Option<Column>,
    /// A time column.
    pub time: Option<Column>,
    /// An edge-type column, kept as bytes.
    pub kind: Option<Column>,
    /// Other columns to keep, as bytes, in this order.
    pub extra: Vec<Column>,
    /// The unit of a time column that holds plain numbers.
    pub time_unit: TimeUnit,
    /// What to do with invalid rows.
    pub on_invalid: OnInvalid,
    /// How many problems to keep for the report; all are counted.
    pub max_problems: usize,
}

impl Default for ParquetOptions {
    fn default() -> Self {
        Self {
            source: None,
            target: None,
            weight: None,
            time: None,
            kind: None,
            extra: Vec::new(),
            time_unit: TimeUnit::Seconds,
            on_invalid: OnInvalid::Refuse,
            max_problems: 10,
        }
    }
}

/// What [`ParquetReader::open`] settled. Positions index [`ParquetLayout::columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParquetLayout {
    /// The names of the columns at the top of the schema.
    pub columns: Vec<String>,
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
    /// [`IdType::Integer`], [`IdType::Signed`] or [`IdType::String`], from the type of
    /// the id columns.
    pub ids: IdType,
    /// Rows of the file, as its row groups declare them.
    pub rows: u64,
    /// Row groups of the file.
    pub row_groups: usize,
}

/// Why a row is not valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// The value is null.
    Null,
    /// The time is too far from 1970 to be held in microseconds.
    TimeOutOfRange,
}

/// One invalid row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The row, from 0, in file order.
    pub row: u64,
    /// The name of the column the problem is in.
    pub column: String,
    /// What is wrong.
    pub kind: ProblemKind,
}

impl fmt::Display for Problem {
    /// `weight is null`, without location or full stop.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let column = &self.column;
        match self.kind {
            ProblemKind::Null => write!(f, "{column} is null"),
            ProblemKind::TimeOutOfRange => write!(f, "{column} is too far from 1970"),
        }
    }
}

/// Counts of a whole read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Valid rows, handed out in batches.
    pub rows: u64,
    /// Invalid rows.
    pub invalid_rows: u64,
    /// The first [`ParquetOptions::max_problems`] problems, in row order.
    pub problems: Vec<Problem>,
}

/// The rows and problems of one row group ([`ParquetReader::read_row_group`]), for
/// [`ParquetReader::summarize`].
#[derive(Debug)]
pub struct Tally {
    rows: u64,
    invalid: u64,
    problems: Vec<Problem>,
}

impl Tally {
    /// Valid rows of the row group.
    #[must_use]
    pub const fn rows(&self) -> u64 {
        self.rows
    }
}

/// The result of [`ParquetReader::read`].
#[derive(Debug)]
pub struct ParquetOutput<T> {
    /// What the function returned for each batch, in file order. The function is not
    /// called on empty batches.
    pub batches: Vec<T>,
    /// Counts.
    pub summary: Summary,
}

/// Why a Parquet file cannot be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum ParquetError {
    /// The byte source failed.
    Read(ReadError),
    /// The file is not valid Parquet, or declares sizes its bytes do not justify.
    InvalidInput(String),
    /// The file uses a feature this reader does not read.
    Unsupported(String),
    /// A column was asked for by a name the schema does not have at its top.
    UnknownColumn {
        /// The name asked for.
        name: String,
        /// The names at the top of the schema.
        columns: Vec<String>,
    },
    /// A column was asked for by a position the schema does not have.
    BeyondColumns {
        /// The position asked for, from 0.
        index: usize,
        /// Columns at the top of the schema.
        columns: usize,
    },
    /// The budget cannot hold a step: refused before it allocates.
    Budget(InsufficientBudget),
    /// Memory that fits the budget could not be allocated.
    Memory(MemoryError),
    /// Rows were invalid and [`OnInvalid::Refuse`] was in force.
    InvalidRows(Box<Summary>),
}

impl fmt::Display for ParquetError {
    /// The part of `Cannot read FILE: …` after the colon, without full stop.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(cause) => write!(f, "{cause}"),
            Self::InvalidInput(reason) => write!(f, "it is not a valid Parquet file ({reason})"),
            Self::Unsupported(what) => write!(f, "{what} is not supported"),
            Self::UnknownColumn { name, .. } => write!(f, "it has no column named {name}"),
            Self::BeyondColumns { index, columns } => write!(
                f,
                "column {} was asked for and the table has {columns}",
                index + 1
            ),
            Self::Budget(e) => e.fmt(f),
            Self::Memory(e) => e.fmt(f),
            Self::InvalidRows(summary) => match summary.invalid_rows {
                1 => f.write_str("1 row is not valid"),
                n => write!(f, "{n} rows are not valid"),
            },
        }
    }
}

impl std::error::Error for ParquetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(cause) => Some(cause),
            Self::Budget(cause) => Some(cause),
            Self::Memory(cause) => Some(cause),
            _ => None,
        }
    }
}

impl From<ReadError> for ParquetError {
    fn from(cause: ReadError) -> Self {
        Self::Read(cause)
    }
}

impl From<InsufficientBudget> for ParquetError {
    fn from(cause: InsufficientBudget) -> Self {
        Self::Budget(cause)
    }
}

impl From<thrift::Malformed> for ParquetError {
    fn from(e: thrift::Malformed) -> Self {
        Self::InvalidInput(e.0.to_owned())
    }
}

fn invalid(reason: &str) -> ParquetError {
    ParquetError::InvalidInput(reason.to_owned())
}

fn unsupported(what: &str) -> ParquetError {
    ParquetError::Unsupported(what.to_owned())
}

/// Rows decoded at a time: with two ids of 32 bytes in `parquet`'s buffers, 2 MiB.
const STEP: usize = 1 << 15;

/// Bytes a column reader of `parquet` holds beside the buffers the plan counts: its
/// decoders, their run-length state (a table of 1024 indices each) and bit readers.
const DECODER: usize = 32 << 10;

/// Bytes a decompressor holds beside its output: zlib-rs's state and window and the
/// buffer of `flate2`'s reader for gzip; for zstd, the decoder's tables and a block of
/// literals, its history being at most the page itself.
const fn codec_bytes(codec: Codec, page: usize) -> usize {
    match codec {
        Codec::Uncompressed | Codec::Snappy => 0,
        Codec::Gzip => 256 << 10,
        Codec::Zstd => (1 << 20) + page,
    }
}

/// How an id column is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// An unsigned integer id.
    Unsigned,
    /// A signed integer id.
    Signed,
    /// An id of bytes.
    Bytes,
}

/// How a time column is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Time {
    Timestamp(Unit),
    Date,
    Int96,
    Number(TimeUnit),
}

/// What each column of a [`Batch`] reads: an index into the footer's columns read
/// (slots) and its role.
#[derive(Clone, Debug)]
struct Plan {
    source: (usize, Role),
    target: (usize, Role),
    weight: Option<usize>,
    time: Option<(usize, Time)>,
    kind: Option<usize>,
    extra: Vec<usize>,
}

/// A Parquet edge table ready to be read, once or several times.
#[derive(Debug)]
pub struct ParquetReader<S> {
    source: Arc<S>,
    layout: ParquetLayout,
    footer: Footer,
    plan: Plan,
    /// The walk's [`ChunkPlan`] of each chunk, as `footer.chunks` orders them.
    chunk_plans: Vec<ChunkPlan>,
    /// The ledger's count of `chunk_plans` and of the layout's names.
    held: Reservation,
    on_invalid: OnInvalid,
    max_problems: usize,
    step: usize,
}

impl<S: ByteSource + Send + Sync + 'static> ParquetReader<S> {
    /// Reads the footer of `source`, settles its [`ParquetLayout`] and walks the pages
    /// of the columns read, within `memory`, which also holds what the reader keeps.
    ///
    /// # Errors
    ///
    /// [`ParquetError::Read`] if the source fails; [`ParquetError::InvalidInput`] if it
    /// is not valid Parquet or declares sizes its bytes do not justify;
    /// [`ParquetError::Unsupported`] for what this reader does not read;
    /// [`ParquetError::UnknownColumn`] or [`ParquetError::BeyondColumns`] for a column
    /// asked for that does not exist; [`ParquetError::Budget`] if what it keeps does not
    /// fit.
    pub fn open(
        source: S,
        options: &ParquetOptions,
        memory: &Memory,
    ) -> Result<Self, ParquetError> {
        let (footer, (mut layout, plan)) =
            meta::footer(&source, memory, |fields| select(fields, options))?;
        let mut held = Reservation::empty(memory, "parquet reader", MemoryKind::Anonymous);
        let names: usize = footer
            .fields
            .iter()
            .map(|f| f.name.len() + size_of::<String>())
            .sum();
        held.try_grow(widen(names))?;
        layout.columns = footer.fields.iter().map(|f| f.name.clone()).collect();
        layout.row_groups = footer.row_groups.len();
        layout.rows = footer.row_groups.iter().map(|g| g.rows).sum();
        held.try_grow(widen(footer.chunks.len() * size_of::<ChunkPlan>()))?;
        let slots = footer.read.len();
        let source = Arc::new(source);
        // Each row group's pages are walked in parallel, into the plans of its chunks.
        let mut chunk_plans = vec![ChunkPlan::default(); footer.chunks.len()];
        let failed: Mutex<Option<(usize, ParquetError)>> = Mutex::new(None);
        // The source is always read, so `slots` is at least 1.
        let grain = NonZeroUsize::new(slots).unwrap_or(NonZeroUsize::MIN);
        par::for_each_chunk_mut(&mut chunk_plans, grain, |start, plans| {
            let group = start / slots;
            let mut header =
                Reservation::empty(memory, "parquet page headers", MemoryKind::Anonymous);
            for (slot, plan) in plans.iter_mut().enumerate() {
                let chunk = footer.chunk(group, slot);
                let mut grow = |n| Ok(header.try_resize(widen(n))?);
                match pages::walk(&*source, chunk, footer.leaf(slot), &mut grow) {
                    Ok(walked) => *plan = walked,
                    Err(e) => {
                        // The error of the first row group, whatever the schedule.
                        let mut first = failed.lock().unwrap_or_else(PoisonError::into_inner);
                        if first.as_ref().is_none_or(|&(g, _)| group < g) {
                            *first = Some((group, e));
                        }
                        return;
                    }
                }
            }
        });
        if let Some((_, e)) = failed.into_inner().unwrap_or_else(PoisonError::into_inner) {
            return Err(e);
        }
        Ok(Self {
            source,
            layout,
            footer,
            plan,
            chunk_plans,
            held,
            on_invalid: options.on_invalid,
            max_problems: options.max_problems,
            step: STEP,
        })
    }

    #[cfg(feature = "test-hooks")]
    pub(crate) fn with_step(self, step: usize) -> Self {
        Self { step, ..self }
    }

    /// What [`open`](Self::open) settled.
    #[must_use]
    pub const fn layout(&self) -> &ParquetLayout {
        &self.layout
    }

    /// What is done with rows that cannot be read.
    #[must_use]
    pub const fn on_invalid(&self) -> OnInvalid {
        self.on_invalid
    }

    /// Bytes the reader keeps from [`open`](Self::open) on, all reserved in its budget.
    #[must_use]
    pub fn held(&self) -> u64 {
        self.footer.held() + self.held.bytes()
    }

    /// The bytes [`read_row_group`](Self::read_row_group) reserves for row group
    /// `group` before it reads, beside the bytes of its columns of strings: per column,
    /// the largest page twice (one decoded, the next read: a step ends at the end of a
    /// page of each column, so that its values refer to one page), the dictionary and
    /// its values, the compressed page and the decompressor, the decoder's state, two
    /// page headers and the values of a step; and the rows of a step.
    ///
    /// # Panics
    ///
    /// If `group` is not below [`ParquetLayout::row_groups`].
    #[must_use]
    pub fn row_group_memory(&self, group: usize) -> u64 {
        let slots = self.footer.read.len();
        let columns: usize = (0..slots)
            .map(|slot| {
                let leaf = self.footer.leaf(slot);
                let chunk = self.footer.chunk(group, slot);
                let p = &self.chunk_plans[group * slots + slot];
                p.compressed
                    + codec_bytes(chunk.codec, p.page)
                    + p.dictionary
                    + p.dictionary_values * value_bytes(leaf.physical)
                    + 2 * p.page
                    + p.page_values * 4 * p.delta_arrays
                    + DECODER
                    + column_bytes(leaf, self.step, p.header)
            })
            .sum();
        widen(columns) + widen(self.step) * self.row_bytes()
    }

    /// Bytes of a row of a [`Batch`] in its columns of numbers; the columns of strings
    /// are reserved step by step, as they fill.
    fn row_bytes(&self) -> u64 {
        let p = &self.plan;
        let numbers = usize::from(p.source.1 != Role::Bytes) * 2
            + usize::from(p.weight.is_some())
            + usize::from(p.time.is_some());
        widen(8 * numbers)
    }

    /// Decodes every row and calls `f` on each batch, row groups in parallel as far as
    /// `memory` allows; returns what `f` returned, in file order, and the counts.
    ///
    /// # Errors
    ///
    /// [`ParquetError::Budget`] if a row group does not fit `memory`; the errors of
    /// [`read_row_group`](Self::read_row_group); and [`ParquetError::InvalidRows`] under
    /// [`OnInvalid::Refuse`] if any row is invalid (the whole file is read first, so
    /// that the count is exact).
    pub fn read<T, F>(&self, memory: &Memory, f: F) -> Result<ParquetOutput<T>, ParquetError>
    where
        T: Send,
        F: Fn(&Batch) -> T + Sync,
    {
        let groups = self.layout.row_groups;
        let mut batches = Vec::new();
        let mut tallies = Vec::with_capacity(groups);
        let mut first = 0;
        while first < groups {
            // Row groups read at once: as many as fit what is left of the budget.
            let available = memory.available();
            let (mut end, mut sum) = (first, 0_u64);
            while end < groups {
                let need = self.row_group_memory(end);
                if end > first && sum + need > available {
                    break;
                }
                sum += need;
                end += 1;
            }
            let parts = par::map_ranges(end - first, NonZeroUsize::MIN, |range| {
                let mut out = Vec::new();
                let tally =
                    self.read_row_group(first + range.start, memory, &mut |b| out.push(f(b)))?;
                Ok::<_, ParquetError>((out, tally))
            });
            for part in parts {
                let (out, tally) = part?;
                batches.extend(out);
                tallies.push(tally);
            }
            first = end;
        }
        let summary = self.summarize(tallies)?;
        Ok(ParquetOutput { batches, summary })
    }

    /// Decodes row group `group` and calls `f` on each batch of its valid rows, in
    /// order. The batch's buffers are made once and kept from step to step, within
    /// [`row_group_memory`](Self::row_group_memory) and the bytes of its strings, all
    /// reserved in `memory` before they are allocated.
    ///
    /// # Errors
    ///
    /// [`ParquetError::Budget`] if the row group does not fit `memory`;
    /// [`ParquetError::Read`] if the source fails; [`ParquetError::InvalidInput`] if
    /// its pages or values are damaged.
    ///
    /// # Panics
    ///
    /// If `group` is not below [`ParquetLayout::row_groups`].
    pub fn read_row_group(
        &self,
        group: usize,
        memory: &Memory,
        f: &mut dyn FnMut(&Batch),
    ) -> Result<Tally, ParquetError> {
        let _held = memory.reserve(
            "parquet row group",
            MemoryKind::Anonymous,
            self.row_group_memory(group),
        )?;
        let mut strings = Reservation::empty(memory, "parquet strings", MemoryKind::Anonymous);
        let slots = self.footer.read.len();
        let mut columns = Vec::with_capacity(slots);
        for slot in 0..slots {
            columns.push(decode::Column::new(
                Arc::clone(&self.source),
                self.footer.chunk(group, slot),
                self.footer.leaf(slot),
                &self.chunk_plans[group * slots + slot],
                memory,
                self.step,
            )?);
        }
        let mut batch = self.empty_batch();
        let mut tally = Tally {
            rows: 0,
            invalid: 0,
            problems: Vec::new(),
        };
        let mut next = vec![0; slots];
        let mut row = self.footer.row_groups[group].first_row;
        let mut left = self.footer.row_groups[group].rows;
        while left > 0 {
            let mut n = left.min(widen(self.step));
            for column in &mut columns {
                n = n.min(column.page_rows()?);
            }
            let n = usize::try_from(n).expect("at most a step");
            for column in &mut columns {
                catch_unwind(AssertUnwindSafe(|| column.read(n))).unwrap_or_else(|panic| {
                    Err(ParquetError::InvalidInput(format!(
                        "the Parquet decoder failed: {}",
                        panic_text(&*panic)
                    )))
                })?;
            }
            truncate(&mut batch, 0);
            self.room_for_strings(&columns, &mut batch, &mut strings)?;
            self.rows(&columns, (n, row), &mut next, &mut batch, &mut tally);
            if !batch.is_empty() {
                f(&batch);
            }
            left -= widen(n);
            row += widen(n);
        }
        Ok(tally)
    }

    /// The counts of a whole read from the tallies of every row group, in order, as
    /// [`read`](Self::read) returns them.
    ///
    /// # Errors
    ///
    /// [`ParquetError::InvalidRows`] under [`OnInvalid::Refuse`] if any row is invalid.
    pub fn summarize(
        &self,
        tallies: impl IntoIterator<Item = Tally>,
    ) -> Result<Summary, ParquetError> {
        let mut summary = Summary::default();
        for tally in tallies {
            summary.rows += tally.rows;
            summary.invalid_rows += tally.invalid;
            let room = self.max_problems - summary.problems.len();
            summary
                .problems
                .extend(tally.problems.into_iter().take(room));
        }
        if summary.invalid_rows > 0 && self.on_invalid == OnInvalid::Refuse {
            return Err(ParquetError::InvalidRows(Box::new(summary)));
        }
        Ok(summary)
    }

    fn empty_batch(&self) -> Batch {
        let ids = || match self.plan.source.1 {
            Role::Bytes => Ids::String(Strings::default()),
            Role::Signed => Ids::Signed(Vec::with_capacity(self.step)),
            Role::Unsigned => Ids::Integer(Vec::with_capacity(self.step)),
        };
        let p = &self.plan;
        Batch {
            source: ids(),
            target: ids(),
            weight: p.weight.map(|_| Vec::with_capacity(self.step)),
            time: p.time.map(|_| Vec::with_capacity(self.step)),
            kind: p.kind.map(|_| Strings::default()),
            extra: p.extra.iter().map(|_| Strings::default()).collect(),
        }
    }

    /// Makes each column of strings of `batch` hold room for the strings of its slot in
    /// this step, reserving the room in `strings` before it is taken.
    fn room_for_strings(
        &self,
        columns: &[decode::Column<S>],
        batch: &mut Batch,
        strings: &mut Reservation,
    ) -> Result<(), ParquetError> {
        let p = &self.plan;
        let mut room = |slot: usize, s: &mut Strings| {
            let (count, bytes) = columns[slot].string_room();
            s.room(count, bytes, |more| strings.try_grow(widen(more)))
        };
        if let (Ids::String(s), Ids::String(t)) = (&mut batch.source, &mut batch.target) {
            room(p.source.0, s)?;
            room(p.target.0, t)?;
        }
        if let (Some(slot), Some(s)) = (p.kind, batch.kind.as_mut()) {
            room(slot, s)?;
        }
        for (&slot, s) in p.extra.iter().zip(&mut batch.extra) {
            room(slot, s)?;
        }
        Ok(())
    }

    /// Puts the valid rows of the step, `n` rows from row `first` of the file, into
    /// `batch`, and counts the others. `next` holds a cursor per slot.
    fn rows(
        &self,
        columns: &[decode::Column<S>],
        (n, first): (usize, u64),
        next: &mut [usize],
        batch: &mut Batch,
        tally: &mut Tally,
    ) {
        let p = &self.plan;
        next.fill(0);
        for r in 0..n {
            let cell =
                |slot: usize| (!columns[slot].is_null(r)).then(|| columns[slot].cell(next[slot]));
            let checked = (|| {
                let source = id(cell(p.source.0)).map_err(|k| (p.source.0, k))?;
                let target = id(cell(p.target.0)).map_err(|k| (p.target.0, k))?;
                let weight = p
                    .weight
                    .map(|slot| weight(cell(slot)).map_err(|k| (slot, k)))
                    .transpose()?;
                let time = p
                    .time
                    .map(|(slot, role)| time(cell(slot), role).map_err(|k| (slot, k)))
                    .transpose()?;
                for slot in p.kind.iter().chain(&p.extra) {
                    if cell(*slot).is_none() {
                        return Err((*slot, ProblemKind::Null));
                    }
                }
                Ok((source, target, weight, time))
            })();
            match checked {
                Ok((source, target, weight, time)) => {
                    push_id(&mut batch.source, source);
                    push_id(&mut batch.target, target);
                    if let (Some(column), Some(w)) = (batch.weight.as_mut(), weight) {
                        column.push(w);
                    }
                    if let (Some(column), Some(t)) = (batch.time.as_mut(), time) {
                        column.push(t);
                    }
                    let bytes = |slot: usize| match cell(slot) {
                        Some(Cell::Bytes(b)) => b,
                        _ => unreachable!("checked above"),
                    };
                    if let (Some(slot), Some(column)) = (p.kind, batch.kind.as_mut()) {
                        column.push_bytes(bytes(slot));
                    }
                    for (&slot, column) in p.extra.iter().zip(&mut batch.extra) {
                        column.push_bytes(bytes(slot));
                    }
                }
                Err((slot, kind)) => {
                    tally.invalid += 1;
                    if tally.problems.len() < self.max_problems {
                        tally.problems.push(Problem {
                            row: first + widen(r),
                            column: self.layout.columns[self.footer.read[slot]].clone(),
                            kind,
                        });
                    }
                }
            }
            for (slot, at) in next.iter_mut().enumerate() {
                *at += usize::from(!columns[slot].is_null(r));
            }
        }
        tally.rows += widen(batch.len());
    }
}

/// An id of a row.
enum Id<'a> {
    Unsigned(u64),
    Signed(i64),
    Bytes(&'a [u8]),
}

fn id(cell: Option<Cell<'_>>) -> Result<Id<'_>, ProblemKind> {
    match cell.ok_or(ProblemKind::Null)? {
        Cell::Int(v) => Ok(Id::Signed(v)),
        Cell::Unsigned(v) => Ok(Id::Unsigned(v)),
        Cell::Bytes(b) => Ok(Id::Bytes(b)),
        Cell::Float(_) | Cell::Int96(_) => unreachable!("refused at open"),
    }
}

fn push_id(ids: &mut Ids, id: Id<'_>) {
    match (ids, id) {
        (Ids::Integer(v), Id::Unsigned(x)) => v.push(x),
        (Ids::Signed(v), Id::Signed(x)) => v.push(x),
        (Ids::String(s), Id::Bytes(b)) => s.push_bytes(b),
        _ => unreachable!("both id columns have the same type"),
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a weight is a 64-bit float, as in a text file"
)]
fn weight(cell: Option<Cell<'_>>) -> Result<f64, ProblemKind> {
    Ok(match cell.ok_or(ProblemKind::Null)? {
        Cell::Int(v) => v as f64,
        Cell::Unsigned(v) => v as f64,
        Cell::Float(v) => v,
        Cell::Int96(_) | Cell::Bytes(_) => unreachable!("refused at open"),
    })
}

/// Microseconds in a day.
const DAY: i64 = 86_400_000_000;

/// The Julian day of 1970-01-01, the epoch of `INT96` timestamps' days.
const JULIAN_EPOCH: i64 = 2_440_588;

/// A time in microseconds since the epoch. Digits beyond a microsecond are dropped,
/// toward zero, as the text reader drops them.
fn time(cell: Option<Cell<'_>>, time: Time) -> Result<i64, ProblemKind> {
    let cell = cell.ok_or(ProblemKind::Null)?;
    let micros = match (time, cell) {
        (Time::Timestamp(Unit::Millis), Cell::Int(v)) => v.checked_mul(1000),
        (Time::Timestamp(Unit::Micros), Cell::Int(v)) => Some(v),
        (Time::Timestamp(Unit::Nanos), Cell::Int(v)) => Some(v / 1000),
        (Time::Date, Cell::Int(days)) => days.checked_mul(DAY),
        (Time::Int96, Cell::Int96(x)) => {
            let &[low, high, day] = x.data() else {
                unreachable!("an INT96 is three words")
            };
            let nanos = u64::from(low) | u64::from(high) << 32;
            let of_day = i64::try_from(nanos / 1000).ok();
            (i64::from(day) - JULIAN_EPOCH)
                .checked_mul(DAY)
                .zip(of_day)
                .and_then(|(d, t)| d.checked_add(t))
        }
        (Time::Number(unit), cell) => {
            let scale = match unit {
                TimeUnit::Seconds => 1_000_000,
                TimeUnit::Milliseconds => 1_000,
                TimeUnit::Microseconds => 1,
            };
            match cell {
                Cell::Int(v) => v.checked_mul(scale),
                Cell::Unsigned(v) => i64::try_from(v).ok().and_then(|v| v.checked_mul(scale)),
                Cell::Float(v) => float_micros(v * f64::from(i32::try_from(scale).expect("small"))),
                Cell::Int96(_) | Cell::Bytes(_) => unreachable!("refused at open"),
            }
        }
        _ => unreachable!("refused at open"),
    };
    micros.ok_or(ProblemKind::TimeOutOfRange)
}

/// `v` truncated toward zero, if it fits in an `i64`.
#[expect(clippy::cast_possible_truncation, reason = "checked to fit")]
fn float_micros(v: f64) -> Option<i64> {
    // 2^63 as a float; every float below it in magnitude truncates to an `i64`.
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    let t = v.trunc();
    (t > -LIMIT - 1.0 && t < LIMIT).then_some(t as i64)
}

fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic".to_owned())
}

/// The layout and plan of `options` over `fields`, and the fields to read (each a
/// leaf, once).
fn select(
    fields: &[Field],
    options: &ParquetOptions,
) -> Result<((ParquetLayout, Plan), Vec<usize>), ParquetError> {
    let names = || fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>();
    let find = |column: &Column| -> Result<usize, ParquetError> {
        match column {
            Column::Index(i) if *i < fields.len() => Ok(*i),
            Column::Index(i) => Err(ParquetError::BeyondColumns {
                index: *i,
                columns: fields.len(),
            }),
            Column::Name(name) => fields
                .iter()
                .position(|f| f.name == *name)
                .or_else(|| {
                    fields
                        .iter()
                        .position(|f| f.name.eq_ignore_ascii_case(name))
                })
                .ok_or_else(|| ParquetError::UnknownColumn {
                    name: name.clone(),
                    columns: names(),
                }),
        }
    };
    let named = |name: &str| {
        fields
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(name))
    };
    let pair = [("from", "to"), ("source", "target")]
        .into_iter()
        .find_map(|(a, b)| named(a).zip(named(b)));
    let pick = |column: &Option<Column>, paired: Option<usize>, index: usize| match column {
        Some(c) => find(c),
        None => paired.map_or_else(|| find(&Column::Index(index)), Ok),
    };
    let source = pick(&options.source, pair.map(|p| p.0), 0)?;
    let target = pick(&options.target, pair.map(|p| p.1), 1)?;
    let weight = options.weight.as_ref().map(find).transpose()?;
    let time = options.time.as_ref().map(find).transpose()?;
    let kind = options.kind.as_ref().map(find).transpose()?;
    let extra = options
        .extra
        .iter()
        .map(find)
        .collect::<Result<Vec<_>, _>>()?;

    let leaf = |f: usize, what: &str| -> Result<Leaf, ParquetError> {
        let field = &fields[f];
        match field.leaf {
            Some(leaf) if !leaf.repeated => Ok(leaf),
            Some(_) => Err(ParquetError::Unsupported(format!(
                "the list column {} as {what}",
                field.name
            ))),
            None => Err(ParquetError::Unsupported(format!(
                "the nested column {} as {what}",
                field.name
            ))),
        }
    };
    let wrong = |f: usize, what: &str| {
        let leaf = fields[f].leaf.expect("a leaf");
        ParquetError::Unsupported(format!(
            "the column {} of type {} as {what}",
            fields[f].name,
            describe(leaf)
        ))
    };
    let integer = |l: Leaf| {
        matches!(l.physical, Physical::Int32 | Physical::Int64)
            && matches!(l.logical, Logical::Plain | Logical::Unsigned)
    };
    let bytes = |l: Leaf| matches!(l.physical, Physical::ByteArray | Physical::Fixed(_));
    let id_role = |f: usize, what: &str| {
        let l = leaf(f, what)?;
        if integer(l) && l.logical == Logical::Unsigned {
            Ok(Role::Unsigned)
        } else if integer(l) {
            Ok(Role::Signed)
        } else if bytes(l) {
            Ok(Role::Bytes)
        } else {
            Err(wrong(f, what))
        }
    };
    let source_role = id_role(source, "a source")?;
    let target_role = id_role(target, "a target")?;
    if source_role != target_role {
        return Err(unsupported(
            "a source and a target column of different types",
        ));
    }
    if let Some(f) = weight {
        let l = leaf(f, "a weight")?;
        if !(integer(l) || matches!(l.physical, Physical::Float | Physical::Double)) {
            return Err(wrong(f, "a weight"));
        }
    }
    let time_role = time
        .map(|f| {
            let l = leaf(f, "a time")?;
            let number = integer(l) || matches!(l.physical, Physical::Float | Physical::Double);
            Ok(match (l.physical, l.logical) {
                (Physical::Int64, Logical::Timestamp(unit)) => Time::Timestamp(unit),
                (Physical::Int32, Logical::Date) => Time::Date,
                (Physical::Int96, Logical::Plain) => Time::Int96,
                _ if number => Time::Number(options.time_unit),
                _ => return Err(wrong(f, "a time")),
            })
        })
        .transpose()?;
    for f in kind.iter().chain(&extra) {
        let what = if Some(*f) == kind {
            "an edge type"
        } else {
            "an extra column"
        };
        if !bytes(leaf(*f, what)?) {
            return Err(wrong(*f, what));
        }
    }

    let mut read: Vec<usize> = Vec::new();
    let mut slot = |f: usize| match read.iter().position(|&r| r == f) {
        Some(s) => s,
        None => {
            read.push(f);
            read.len() - 1
        }
    };
    let plan = Plan {
        source: (slot(source), source_role),
        target: (slot(target), target_role),
        weight: weight.map(&mut slot),
        time: time.map(|f| (slot(f), time_role.expect("set with the time"))),
        kind: kind.map(&mut slot),
        extra: extra.iter().map(|&f| slot(f)).collect(),
    };
    let layout = ParquetLayout {
        columns: Vec::new(),
        source,
        target,
        weight,
        time,
        kind,
        extra,
        ids: match source_role {
            Role::Unsigned => IdType::Integer,
            Role::Signed => IdType::Signed,
            Role::Bytes => IdType::String,
        },
        rows: 0,
        row_groups: 0,
    };
    Ok(((layout, plan), read))
}

/// A column's type in messages: its physical type and what its logical type says.
fn describe(leaf: Leaf) -> String {
    let logical = match leaf.logical {
        Logical::Plain => "",
        Logical::Unsigned => " (unsigned)",
        Logical::String => " (string)",
        Logical::Timestamp(_) => " (timestamp)",
        Logical::Date => " (date)",
        Logical::Other => " (with a logical type)",
    };
    format!("{}{logical}", leaf.physical.name())
}
