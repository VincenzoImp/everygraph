// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Tables written to files, in the format their extension names (`--out`,
//! `docs/api-sketch.md` § 5.2): Parquet and Arrow IPC through `arrow-rs`, CSV and
//! JSON by hand. A table is written in batches of rows, so that its size in memory is
//! one batch, whatever the number of rows, and a Parquet row group. What the writer
//! holds is reserved in the memory budget: its file's buffer, while it lives; a bound of
//! what a batch adds, before its columns are copied; and after the batch, what a Parquet
//! writer reports it holds, with the metadata of its row groups. The file is written
//! through an [`AppendSink`], so its bytes not yet on the drive count as memory (the
//! module `written` of this crate).
//!
//! The values of each format: integers and floating-point values as they are; a null
//! is Arrow's and Parquet's null, an empty CSV field, a JSON `null`; a floating-point
//! value that is not finite is written as Rust prints it in CSV (`NaN`, `inf`) and as
//! `null` in JSON, which has no such numbers.

use std::fmt::{self, Write as _};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;

use arrow_array::builder::StringBuilder;
use arrow_array::{
    ArrayRef, Float32Array, Float64Array, Int64Array, RecordBatch, UInt32Array, UInt64Array,
};
use arrow_schema::{ArrowError, DataType, Field, Schema};
use everygraph_core::{InsufficientBudget, Memory, MemoryKind, Reservation, widen};
use parquet::arrow::ArrowWriter;
use parquet::errors::ParquetError;
use parquet::file::metadata::RowGroupMetaData;
use parquet::file::properties::WriterProperties;

use crate::AppendSink;
use crate::sink::APPEND_BUFFER;

/// The encoded size past which a Parquet row group is written out, as parquet estimates
/// it, beside parquet's own bound of 1,048,576 rows: the row group is held in memory
/// until then, and reserved, so the bound is what a table needs beyond its batches.
const ROW_GROUP_BYTES: usize = 8 << 20;

/// A file format of tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Apache Parquet: `.parquet`.
    Parquet,
    /// The Arrow IPC file format: `.arrow`, `.feather`, `.ipc`.
    Arrow,
    /// Comma-separated values with a header row (RFC 4180): `.csv`.
    Csv,
    /// One JSON array of objects, one per row: `.json`.
    Json,
}

impl Format {
    /// The extensions, as a message lists them.
    pub const EXTENSIONS: &'static str = ".parquet, .arrow, .csv or .json";

    /// The format that the extension of `path` names, in any case.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "parquet" => Some(Self::Parquet),
            "arrow" | "feather" | "ipc" => Some(Self::Arrow),
            "csv" => Some(Self::Csv),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// The type of a column, and whether it may hold nulls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// UTF-8 text.
    Text(bool),
    /// Signed 64-bit integers.
    I64(bool),
    /// Unsigned 64-bit integers.
    U64(bool),
    /// Unsigned 32-bit integers.
    U32(bool),
    /// IEEE 754 binary64.
    F64,
    /// IEEE 754 binary32.
    F32,
}

/// The values of one column in one batch; `None` is a null.
#[derive(Clone, Copy, Debug)]
pub enum Values<'a> {
    /// Text.
    Text(&'a [Option<String>]),
    /// Signed integers.
    I64(&'a [Option<i64>]),
    /// Unsigned integers.
    U64(&'a [Option<u64>]),
    /// Unsigned 32-bit integers, with which rows hold a value (`None`: every row).
    U32(&'a [u32], Option<&'a [bool]>),
    /// binary64.
    F64(&'a [f64]),
    /// binary32.
    F32(&'a [f32]),
}

impl Values<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Text(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::U64(v) => v.len(),
            Self::U32(v, _) => v.len(),
            Self::F64(v) => v.len(),
            Self::F32(v) => v.len(),
        }
    }

    /// Bytes of the buffers of [`array`](Self::array): arrow-rs sizes each to a multiple
    /// of 64 bytes.
    fn array_bytes(&self) -> u64 {
        let rows = self.len();
        let buffer = |bytes: usize| widen(bytes.next_multiple_of(64));
        let valid = buffer(rows.div_ceil(8));
        match *self {
            Self::Text(v) => buffer(4 * (rows + 1)) + buffer(text_bytes(v)) + valid,
            Self::I64(_) | Self::U64(_) => buffer(8 * rows) + valid,
            Self::U32(_, None) | Self::F32(_) => buffer(4 * rows),
            Self::U32(_, Some(_)) => buffer(4 * rows) + valid,
            Self::F64(_) => buffer(8 * rows),
        }
    }

    /// A bound of the bytes a Parquet writer adds while it encodes these values into a
    /// row group of `rows` rows with them, as `parquet` 58 holds them: the encoded pages
    /// and their copy (at most the array each), the buffers of fixed size of a new row
    /// group (under 80 KiB a column), and the parts of the dictionary that grow by
    /// doubling, each as allocated for its most values: the hash table (9 bytes a slot,
    /// at most 7 values in 8 slots), the values (their width, a range of 16 bytes for
    /// text, and for text a copy of its bytes, at most twice 1 MiB) and the keys of a page
    /// (8 bytes, at most 21,024 a page). A dictionary holds at most 1 MiB of values of 4
    /// bytes or more, checked every 1,024 values. The writer reports what it holds after
    /// the batch, and the reservation follows the report; a unit test checks the bound
    /// against it, and the heap test against the heap.
    fn parquet_bytes(&self, rows: usize) -> u64 {
        let (narrowest, slot, text) = match self {
            Self::Text(_) => (4, 16, 2 << 20),
            Self::I64(_) | Self::U64(_) | Self::F64(_) => (8, 8, 0),
            Self::U32(..) | Self::F32(_) => (4, 4, 0),
        };
        let values = rows.clamp(1, (1 << 20) / narrowest + 1024);
        let table = (values * 8 / 7 + 1).next_power_of_two();
        let keys = rows.clamp(1, 20_000 + 1024).next_power_of_two();
        let dictionary = 9 * table + slot * values.next_power_of_two() + 8 * keys;
        2 * self.array_bytes() + (80 << 10) + text + widen(dictionary)
    }

    fn array(&self) -> ArrayRef {
        match *self {
            Self::Text(v) => {
                let mut text = StringBuilder::with_capacity(v.len(), text_bytes(v));
                text.extend(v.iter().map(Option::as_deref));
                Arc::new(text.finish())
            }
            Self::I64(v) => Arc::new(v.iter().copied().collect::<Int64Array>()),
            Self::U64(v) => Arc::new(v.iter().copied().collect::<UInt64Array>()),
            Self::U32(v, None) => Arc::new(UInt32Array::from_iter_values(v.iter().copied())),
            Self::U32(v, Some(valid)) => Arc::new(
                v.iter()
                    .zip(valid)
                    .map(|(&x, &ok)| ok.then_some(x))
                    .collect::<UInt32Array>(),
            ),
            Self::F64(v) => Arc::new(Float64Array::from_iter_values(v.iter().copied())),
            Self::F32(v) => Arc::new(Float32Array::from_iter_values(v.iter().copied())),
        }
    }

    /// Value `i` as CSV (`json` false) or JSON text.
    fn text(&self, i: usize, json: bool, out: &mut String) {
        let null = if json { "null" } else { "" };
        let _ = match *self {
            Self::Text(v) => {
                match &v[i] {
                    None => out.push_str(null),
                    Some(t) if json => json_string(t, out),
                    Some(t) => csv_field(t, out),
                }
                Ok(())
            }
            Self::I64(v) => match v[i] {
                Some(x) => write!(out, "{x}"),
                None => {
                    out.push_str(null);
                    Ok(())
                }
            },
            Self::U64(v) => match v[i] {
                Some(x) => write!(out, "{x}"),
                None => {
                    out.push_str(null);
                    Ok(())
                }
            },
            Self::U32(_, Some(valid)) if !valid[i] => {
                out.push_str(null);
                Ok(())
            }
            Self::U32(v, _) => write!(out, "{}", v[i]),
            Self::F64(v) if json && !v[i].is_finite() => {
                out.push_str("null");
                Ok(())
            }
            Self::F64(v) => write!(out, "{}", v[i]),
            Self::F32(v) if json && !v[i].is_finite() => {
                out.push_str("null");
                Ok(())
            }
            Self::F32(v) => write!(out, "{}", v[i]),
        };
    }
}

/// A bound of the bytes the metadata of `group` takes until the file ends: for each
/// column, 1 KiB, and 256 bytes for each page in its page index (a page of at most
/// 20,000 rows or 1 MiB, and the dictionary's).
fn metadata_bytes(group: &RowGroupMetaData) -> u64 {
    let rows = u64::try_from(group.num_rows()).unwrap_or(0);
    group
        .columns()
        .iter()
        .map(|c| {
            let bytes = u64::try_from(c.compressed_size()).unwrap_or(0);
            1024 + 256 * (rows.div_ceil(20_000) + bytes.div_ceil(1 << 20) + 1)
        })
        .sum()
}

fn text_bytes(text: &[Option<String>]) -> usize {
    text.iter().flatten().map(String::len).sum()
}

fn json_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn csv_field(text: &str, out: &mut String) {
    if text.contains([',', '"', '\n', '\r']) {
        out.push('"');
        out.push_str(&text.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(text);
    }
}

/// Why a batch was not written.
#[derive(Debug)]
pub enum TableError {
    /// The memory budget has no room for the batch: nothing of it was written.
    Memory(InsufficientBudget),
    /// The batch does not match the table ([`io::ErrorKind::InvalidInput`]), or writing
    /// to the file failed.
    Io(io::Error),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(refused) => refused.fmt(f),
            Self::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for TableError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Memory(refused) => Some(refused),
            Self::Io(e) => Some(e),
        }
    }
}

impl From<io::Error> for TableError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

enum Sink {
    /// The writer, the row groups it wrote out whose metadata is counted, and the
    /// metadata's bytes, which the writer keeps until the end.
    Parquet(ArrowWriter<AppendSink>, usize, u64),
    Arrow(arrow_ipc::writer::FileWriter<AppendSink>),
    Text {
        out: AppendSink,
        json: bool,
        rows: u64,
    },
}

/// A table being written to a file.
pub struct TableWriter {
    sink: Sink,
    names: Vec<String>,
    schema: Arc<Schema>,
    /// The file's buffer, and what the Parquet writer holds.
    held: Reservation,
}

impl std::fmt::Debug for TableWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TableWriter")
            .field("names", &self.names)
            .finish_non_exhaustive()
    }
}

fn batch(schema: &Arc<Schema>, columns: &[Values<'_>]) -> io::Result<RecordBatch> {
    let arrays: Vec<ArrayRef> = columns.iter().map(Values::array).collect();
    RecordBatch::try_new(Arc::clone(schema), arrays).map_err(from_arrow)
}

fn other(e: impl std::error::Error + Send + Sync + 'static) -> io::Error {
    io::Error::other(e)
}

fn from_parquet(e: ParquetError) -> io::Error {
    match e {
        ParquetError::External(e) => match e.downcast::<io::Error>() {
            Ok(e) => *e,
            Err(e) => io::Error::other(e),
        },
        e => other(e),
    }
}

fn from_arrow(e: ArrowError) -> io::Error {
    match e {
        ArrowError::IoError(_, e) => e,
        e => other(e),
    }
}

impl TableWriter {
    /// Creates the table `file` in `format`, with the columns `columns`; what it holds is
    /// reserved in `memory`.
    ///
    /// # Errors
    ///
    /// [`TableError::Memory`] when the budget has no room for the file's buffer; writing
    /// to the file failed, or a live `MmapSource` of this process maps it
    /// ([`io::ErrorKind::ResourceBusy`]).
    pub fn create(
        file: File,
        format: Format,
        columns: &[(&str, Type)],
        memory: &Memory,
    ) -> Result<Self, TableError> {
        let held = memory
            .reserve(
                "a table's file",
                MemoryKind::Anonymous,
                widen(APPEND_BUFFER),
            )
            .map_err(TableError::Memory)?;
        let fields: Vec<Field> = columns
            .iter()
            .map(|&(name, ty)| {
                let (data, nullable) = match ty {
                    Type::Text(nullable) => (DataType::Utf8, nullable),
                    Type::I64(nullable) => (DataType::Int64, nullable),
                    Type::U64(nullable) => (DataType::UInt64, nullable),
                    Type::U32(nullable) => (DataType::UInt32, nullable),
                    Type::F64 => (DataType::Float64, false),
                    Type::F32 => (DataType::Float32, false),
                };
                Field::new(name, data, nullable)
            })
            .collect();
        let schema = Arc::new(Schema::new(fields));
        let names: Vec<String> = columns.iter().map(|(n, _)| (*n).to_owned()).collect();
        let mut out = AppendSink::from_file(file)?;
        let sink = match format {
            Format::Parquet => {
                let groups = WriterProperties::builder()
                    .set_max_row_group_bytes(Some(ROW_GROUP_BYTES))
                    .build();
                let writer = ArrowWriter::try_new(out, Arc::clone(&schema), Some(groups));
                Sink::Parquet(writer.map_err(from_parquet)?, 0, 0)
            }
            Format::Arrow => Sink::Arrow(
                arrow_ipc::writer::FileWriter::try_new(out, &schema).map_err(from_arrow)?,
            ),
            Format::Csv | Format::Json => {
                let json = format == Format::Json;
                if json {
                    out.write_all(b"[")?;
                } else {
                    let mut header = String::new();
                    for (i, name) in names.iter().enumerate() {
                        if i > 0 {
                            header.push(',');
                        }
                        csv_field(name, &mut header);
                    }
                    header.push('\n');
                    out.write_all(header.as_bytes())?;
                }
                Sink::Text { out, json, rows: 0 }
            }
        };
        Ok(Self {
            sink,
            names,
            schema,
            held,
        })
    }

    /// Appends one batch: one slice per column, all of the same length, in the order of
    /// [`create`](Self::create). A bound of its copy as Arrow columns and of their
    /// encoding is reserved in the table's memory before it is written.
    ///
    /// # Errors
    ///
    /// [`TableError::Memory`] when the budget has no room for it;
    /// [`io::ErrorKind::InvalidInput`] for columns that do not match the table's;
    /// writing to the file failed.
    pub fn write(&mut self, columns: &[Values<'_>]) -> Result<(), TableError> {
        let rows = columns.first().map_or(0, Values::len);
        if columns.len() != self.names.len() || columns.iter().any(|c| c.len() != rows) {
            return Err(TableError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a batch whose columns are not those of the table",
            )));
        }
        let arrays: u64 = columns.iter().map(Values::array_bytes).sum();
        let bound = match &self.sink {
            Sink::Parquet(w, ..) => {
                let group = w.in_progress_rows() + rows;
                arrays + columns.iter().map(|c| c.parquet_bytes(group)).sum::<u64>()
            }
            // The arrays, and their encoded message, which grows in a vector of at most
            // twice its size; a system that resizes a block by a copy holds the old one
            // beside the new one for a moment.
            Sink::Arrow(_) => 4 * arrays,
            Sink::Text { .. } => 0,
        };
        let mut batch = Reservation::empty(
            self.held.memory(),
            "a batch of the table",
            MemoryKind::Anonymous,
        );
        batch.try_grow(bound).map_err(TableError::Memory)?;
        let written = self.append(columns, rows);
        if let Sink::Parquet(w, counted, metadata) = &mut self.sink {
            let groups = w.flushed_row_groups();
            *metadata += groups[*counted..].iter().map(metadata_bytes).sum::<u64>();
            *counted = groups.len();
            // `memory_size` leaves out the pages a column keeps while its dictionary is
            // open, which `in_progress_size` counts; the sum counts twice the pages
            // already in the row group, at most `ROW_GROUP_BYTES` and a batch.
            let group = w.memory_size() + w.in_progress_size();
            let holds = widen(APPEND_BUFFER) + widen(group) + *metadata;
            drop(batch);
            self.held.try_resize(holds).map_err(TableError::Memory)?;
        }
        written
    }

    fn append(&mut self, columns: &[Values<'_>], rows: usize) -> Result<(), TableError> {
        match &mut self.sink {
            Sink::Parquet(w, ..) => Ok(w
                .write(&batch(&self.schema, columns)?)
                .map_err(from_parquet)?),
            Sink::Arrow(w) => Ok(w
                .write(&batch(&self.schema, columns)?)
                .map_err(from_arrow)?),
            Sink::Text {
                out,
                json,
                rows: written,
            } => {
                let mut line = String::new();
                for i in 0..rows {
                    line.clear();
                    if *json {
                        line.push_str(if *written == 0 { "\n{" } else { ",\n{" });
                        for (k, (name, values)) in self.names.iter().zip(columns).enumerate() {
                            if k > 0 {
                                line.push(',');
                            }
                            json_string(name, &mut line);
                            line.push(':');
                            values.text(i, true, &mut line);
                        }
                        line.push('}');
                    } else {
                        for (k, values) in columns.iter().enumerate() {
                            if k > 0 {
                                line.push(',');
                            }
                            values.text(i, false, &mut line);
                        }
                        line.push('\n');
                    }
                    out.write_all(line.as_bytes())?;
                    *written += 1;
                }
                Ok(())
            }
        }
    }

    /// Writes the end of the table and makes it durable; returns its bytes.
    ///
    /// # Errors
    ///
    /// Writing or syncing the file failed.
    pub fn finish(mut self) -> io::Result<u64> {
        match &mut self.sink {
            Sink::Parquet(w, ..) => {
                w.finish().map_err(from_parquet)?;
                w.inner_mut().sync()
            }
            Sink::Arrow(w) => {
                w.finish().map_err(from_arrow)?;
                w.get_mut().sync()
            }
            Sink::Text { out, json, .. } => {
                if *json {
                    out.write_all(b"\n]\n")?;
                }
                out.sync()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Columns of every type, `rows` rows from row `first`: values distinct or repeated
    /// (`spread`), text of 8-character or URL-like identifiers.
    struct Columns {
        text: Vec<Option<String>>,
        signed: Vec<Option<i64>>,
        unsigned: Vec<Option<u64>>,
        ids: Vec<u32>,
        valid: Vec<bool>,
        reals: Vec<f64>,
        small: Vec<f32>,
    }

    impl Columns {
        fn new(first: u32, rows: u32, spread: u32, url: bool) -> Self {
            let value = |i: u32| (first + i) / spread;
            Self {
                text: (0..rows)
                    .map(|i| {
                        (i % 7 != 0).then(|| match url {
                            true => format!("https://example.org/u/{}", value(i)),
                            false => format!("{:08}", value(i)),
                        })
                    })
                    .collect(),
                signed: (0..rows).map(|i| Some(i64::from(value(i)))).collect(),
                unsigned: (0..rows)
                    .map(|i| (i % 3 != 0).then_some(u64::from(value(i))))
                    .collect(),
                ids: (0..rows).map(value).collect(),
                valid: (0..rows).map(|i| i % 5 != 0).collect(),
                reals: (0..rows).map(|i| f64::from(value(i)) * 0.37).collect(),
                small: (0..rows).map(|i| (value(i) % 1000) as f32).collect(),
            }
        }

        fn all(&self) -> [Values<'_>; 7] {
            [
                Values::Text(&self.text),
                Values::I64(&self.signed),
                Values::U64(&self.unsigned),
                Values::U32(&self.ids, Some(&self.valid)),
                Values::U32(&self.ids, None),
                Values::F64(&self.reals),
                Values::F32(&self.small),
            ]
        }
    }

    /// The bytes a batch reserves are those of arrow-rs's arrays, and bound what
    /// `parquet` reports it adds when it encodes them into a row group: for each type,
    /// distinct and repeated values, short and URL-like text, row counts on both sides of
    /// a power of two, a first batch and a second one into the same row group.
    #[test]
    fn a_batch_reserves_its_arrays_and_their_parquet_encoding() {
        let counts = [
            0_u32,
            1,
            100,
            1 << 14,
            16_385,
            20_001,
            38_884,
            40_000,
            1 << 16,
        ];
        for (rows, spread, url) in counts
            .into_iter()
            .flat_map(|r| [(r, 1, false), (r, 64, false), (r, 1, true)])
        {
            let (a, b) = (
                Columns::new(0, rows, spread, url),
                Columns::new(rows, rows, spread, url),
            );
            for (k, (first, second)) in a.all().into_iter().zip(b.all()).enumerate() {
                let case = format!("column {k}, {rows} rows, spread {spread}, url {url}");
                let array = first.array();
                // Each of its at most three buffers is rounded up to 64 bytes, and
                // arrow-rs drops the validity of a column without a null.
                let arrow = array.get_buffer_memory_size() as u64;
                let ours = first.array_bytes();
                let most = arrow + u64::from(rows).div_ceil(8) + 3 * 64;
                assert!(arrow <= ours && ours <= most, "{case}: {ours} for {arrow}");
                let field = Field::new("c", array.data_type().clone(), true);
                let schema = Arc::new(Schema::new(vec![field]));
                let mut parquet =
                    ArrowWriter::try_new(Vec::new(), Arc::clone(&schema), None).unwrap();
                let mut held = 0;
                for (values, group) in [(first, rows), (second, 2 * rows)] {
                    let batch = RecordBatch::try_new(Arc::clone(&schema), vec![values.array()]);
                    parquet.write(&batch.unwrap()).unwrap();
                    let added = (parquet.memory_size() as u64).saturating_sub(held);
                    let bound = values.parquet_bytes(group as usize);
                    assert!(
                        added <= bound,
                        "{case}, {group} rows: {added} added, bound {bound}"
                    );
                    held = parquet.memory_size() as u64;
                }
            }
        }
    }

    #[test]
    fn formats_follow_the_extension() {
        assert_eq!(Format::of(Path::new("a/pr.parquet")), Some(Format::Parquet));
        assert_eq!(Format::of(Path::new("pr.Arrow")), Some(Format::Arrow));
        assert_eq!(Format::of(Path::new("pr.csv")), Some(Format::Csv));
        assert_eq!(Format::of(Path::new("pr.json")), Some(Format::Json));
        assert_eq!(Format::of(Path::new("pr.txt")), None);
        assert_eq!(Format::of(Path::new("pr")), None);
    }

    #[test]
    fn text_values_are_escaped() {
        let mut out = String::new();
        csv_field("a,\"b\"", &mut out);
        assert_eq!(out, "\"a,\"\"b\"\"\"");
        out.clear();
        json_string("a\"\n\u{1}", &mut out);
        assert_eq!(out, r#""a\"\n\u0001""#);
        out.clear();
        Values::F64(&[f64::NAN]).text(0, true, &mut out);
        Values::U32(&[7, u32::MAX], Some(&[true, false])).text(1, true, &mut out);
        Values::U32(&[7, u32::MAX], Some(&[true, false])).text(0, false, &mut out);
        assert_eq!(out, "nullnull7");
    }
}
