// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Tables written to files, in the format their extension names (`--out`,
//! `docs/api-sketch.md` § 5.2): Parquet and Arrow IPC through `arrow-rs`, CSV and
//! JSON by hand. A table is written in batches of rows, so that its size in memory is
//! one batch, whatever the number of rows: each batch is reserved in the memory budget
//! before its columns are copied, and a Parquet file takes it as one row group. The file
//! is written through an [`AppendSink`], so its bytes not yet on the drive count as
//! memory (the module `written` of this crate).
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
use everygraph_core::{InsufficientBudget, Memory, MemoryKind, widen};
use parquet::arrow::ArrowWriter;
use parquet::errors::ParquetError;

use crate::AppendSink;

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

    /// Bytes a Parquet writer holds while it encodes these values as one row group, as
    /// arrow-rs's `parquet` writes them: the encoded pages (at most the array), the
    /// dictionary's values (at most the array again), and for each value its key (8
    /// bytes), its slots in the dictionary's hash table (at most 2 of 9 bytes) and, for
    /// text, its range in the dictionary (16 bytes); and buffers of fixed size, under 80
    /// KiB per column. A unit test checks the bound against `parquet`'s own count.
    fn parquet_bytes(&self) -> u64 {
        2 * self.array_bytes() + 32 * widen(self.len()) + (80 << 10)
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
    /// The writer, and a handle of its file: the writer's `into_inner` gives an error of
    /// its last flush back as text only, so `finish` closes it and syncs the file here.
    Parquet(ArrowWriter<AppendSink>, File),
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
    memory: Memory,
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
    /// Creates the table `file` in `format`, with the columns `columns`; each batch is
    /// held in `memory`.
    ///
    /// # Errors
    ///
    /// Writing to the file failed, or a live `MmapSource` of this process maps it
    /// ([`io::ErrorKind::ResourceBusy`]).
    pub fn create(
        file: File,
        format: Format,
        columns: &[(&str, Type)],
        memory: &Memory,
    ) -> io::Result<Self> {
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
        let handle = file.try_clone()?;
        let mut out = AppendSink::from_file(file)?;
        let sink = match format {
            Format::Parquet => Sink::Parquet(
                ArrowWriter::try_new(out, Arc::clone(&schema), None).map_err(from_parquet)?,
                handle,
            ),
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
            memory: memory.clone(),
        })
    }

    /// Appends one batch: one slice per column, all of the same length, in the order of
    /// [`create`](Self::create). Its copy as Arrow columns, and their encoding, are
    /// reserved in the table's memory while it is written.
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
        let held = match self.sink {
            Sink::Parquet(..) => arrays + columns.iter().map(Values::parquet_bytes).sum::<u64>(),
            // The arrays, and their encoded message, which grows in a vector of at most
            // twice its size.
            Sink::Arrow(_) => 3 * arrays,
            Sink::Text { .. } => 0,
        };
        let _held = self
            .memory
            .reserve("a batch of the table", MemoryKind::Anonymous, held)
            .map_err(TableError::Memory)?;
        match &mut self.sink {
            Sink::Parquet(w, _) => {
                w.write(&batch(&self.schema, columns)?)
                    .and_then(|()| w.flush())
                    .map_err(from_parquet)?;
                Ok(())
            }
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

    /// Writes the end of the table and makes it durable; gives the file back.
    ///
    /// # Errors
    ///
    /// Writing or syncing the file failed.
    pub fn finish(self) -> io::Result<File> {
        let file = match self.sink {
            Sink::Parquet(w, file) => {
                w.close().map_err(from_parquet)?;
                file
            }
            Sink::Arrow(w) => w.into_inner().map_err(from_arrow)?.finish()?,
            Sink::Text { mut out, json, .. } => {
                if json {
                    out.write_all(b"\n]\n")?;
                }
                out.finish()?
            }
        };
        file.sync_all()?;
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes a batch reserves are those of arrow-rs's arrays, and cover what
    /// `parquet` reports it holds while it encodes them as one row group: for each type,
    /// from one row to past the dictionary, distinct values (the costliest) and repeated
    /// ones.
    #[test]
    fn a_batch_reserves_its_arrays_and_their_parquet_encoding() {
        for rows in [0_u32, 1, 100, 1 << 14, 1 << 16] {
            let distinct = |i: u32| i;
            let repeated = |i: u32| i / 64;
            for value in [&distinct as &dyn Fn(u32) -> u32, &repeated] {
                let text: Vec<Option<String>> = (0..rows)
                    .map(|i| (i % 7 != 0).then(|| format!("{:08}", value(i))))
                    .collect();
                let signed: Vec<Option<i64>> =
                    (0..rows).map(|i| Some(i64::from(value(i)))).collect();
                let unsigned: Vec<Option<u64>> = (0..rows)
                    .map(|i| (i % 3 != 0).then_some(u64::from(value(i))))
                    .collect();
                let ids: Vec<u32> = (0..rows).map(value).collect();
                let valid: Vec<bool> = (0..rows).map(|i| i % 5 != 0).collect();
                let reals: Vec<f64> = (0..rows).map(|i| f64::from(value(i)) * 0.37).collect();
                let small: Vec<f32> = (0..rows).map(|i| (value(i) % 1000) as f32).collect();
                for (values, ty) in [
                    (Values::Text(&text), Type::Text(true)),
                    (Values::I64(&signed), Type::I64(true)),
                    (Values::U64(&unsigned), Type::U64(true)),
                    (Values::U32(&ids, Some(&valid)), Type::U32(true)),
                    (Values::U32(&ids, None), Type::U32(false)),
                    (Values::F64(&reals), Type::F64),
                    (Values::F32(&small), Type::F32),
                ] {
                    let array = values.array();
                    let case = format!("{ty:?}, {rows} rows");
                    // Each of its at most three buffers is rounded up to 64 bytes, and
                    // arrow-rs drops the validity of a column without a null.
                    let arrow = array.get_buffer_memory_size() as u64;
                    let ours = values.array_bytes();
                    let most = arrow + u64::from(rows).div_ceil(8) + 3 * 64;
                    assert!(arrow <= ours && ours <= most, "{case}: {ours} for {arrow}");
                    let field = Field::new("c", array.data_type().clone(), true);
                    let schema = Arc::new(Schema::new(vec![field]));
                    let batch = RecordBatch::try_new(Arc::clone(&schema), vec![array]).unwrap();
                    let mut parquet = ArrowWriter::try_new(Vec::new(), schema, None).unwrap();
                    parquet.write(&batch).unwrap();
                    let held = parquet.memory_size() as u64;
                    assert!(held <= values.parquet_bytes(), "{case}: {held} held");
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
