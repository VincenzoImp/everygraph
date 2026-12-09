// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A result table of the domain nodes — the `node` column, then one value per node —
//! in its three forms (`docs/api-sketch.md` § 5.3): aligned for a terminal,
//! tab-separated when piped, and the rows of the result document; and written whole to
//! a file with `--out`. Columns of nodes (`bfs`'s `parent`) show the nodes' identifiers.
//!
//! Rows are turned into text a batch at a time, under a reservation of the budget, so
//! a table of any length is printed or written in the memory of one batch.

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use everygraph_core::{
    ByteSource, InsufficientBudget, Memory, MemoryKind, NodeArray, NodeId, Reservation,
};
use everygraph_engine::run::{Column, Table, Validity};
use everygraph_ingest::ids::{Dictionary, DictionaryError, IdColumnType, KeyKind};
use everygraph_io::table::{Format, TableError, TableWriter, Type, Values};
use everygraph_kernels::operation::{Call, Shape};
use everygraph_kernels::result::{ColumnSpec, Ranked, ResultColumnType, is_valid};
use serde_json::Value;

use crate::failure::{self, Failure};
use crate::machine::Limits;
use crate::render::{Style, WIDTH, count};

/// Rows per batch.
const BATCH: usize = 1 << 14;
/// Bytes reserved per row of a batch, beside the text of its identifiers: its values,
/// and its text.
const ROW_BYTES: u64 = 256;
/// Rows shown on a terminal without `--top` (§ 5.3).
pub(crate) const SHOWN: usize = 10;
/// The sign bit, which the dictionary flips in a signed key (`KeyKind::Integers`).
const SIGN: u64 = 1 << 63;

/// How identifiers are written: as the integers they are, or as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Unsigned,
    Signed,
    Text,
}

/// A batch of identifiers; `None` where there is no node.
pub(crate) enum Ids {
    Unsigned(Vec<Option<u64>>),
    Signed(Vec<Option<i64>>),
    Text(Vec<Option<String>>),
}

impl Ids {
    pub(crate) fn values(&self) -> Values<'_> {
        match self {
            Self::Unsigned(v) => Values::U64(v),
            Self::Signed(v) => Values::I64(v),
            Self::Text(v) => Values::Text(v),
        }
    }

    /// Identifier `j`, as text; empty for none.
    fn text(&self, j: usize) -> String {
        match self {
            Self::Unsigned(v) => v[j].map_or_else(String::new, |x| x.to_string()),
            Self::Signed(v) => v[j].map_or_else(String::new, |x| x.to_string()),
            Self::Text(v) => v[j].clone().unwrap_or_default(),
        }
    }

    /// Identifier `j`, as JSON: a number for integers.
    fn json(&self, j: usize) -> Value {
        match self {
            Self::Unsigned(v) => v[j].map_or(Value::Null, Value::from),
            Self::Signed(v) => v[j].map_or(Value::Null, Value::from),
            Self::Text(v) => v[j].clone().map_or(Value::Null, Value::from),
        }
    }
}

/// The identifiers of a graph's nodes.
pub(crate) struct Nodes<'a, S> {
    dictionary: Dictionary<'a, S>,
    kind: Kind,
    longest: OnceCell<usize>,
}

impl<'a, S: ByteSource> Nodes<'a, S> {
    pub(crate) fn new(dictionary: Dictionary<'a, S>) -> Self {
        let kind = match (dictionary.kind(), dictionary.column()) {
            (KeyKind::Integers, IdColumnType::Int { .. }) => Kind::Signed,
            (KeyKind::Integers, _) => Kind::Unsigned,
            _ => Kind::Text,
        };
        Self {
            dictionary,
            kind,
            longest: OnceCell::new(),
        }
    }

    pub(crate) fn dictionary(&self) -> &Dictionary<'a, S> {
        &self.dictionary
    }

    /// The file type of a column of identifiers.
    pub(crate) fn file_type(&self, nullable: bool) -> Type {
        match self.kind {
            Kind::Unsigned => Type::U64(nullable),
            Kind::Signed => Type::I64(nullable),
            Kind::Text => Type::Text(nullable),
        }
    }

    /// The bytes the longest identifier takes as text, as [`ids`](Self::ids) holds it;
    /// 0 for integers, held as numbers. Every key is read, once.
    pub(crate) fn longest(&self) -> Result<usize, DictionaryError> {
        if self.kind != Kind::Text {
            return Ok(0);
        }
        if let Some(&longest) = self.longest.get() {
            return Ok(longest);
        }
        let mut longest = 0;
        for id in 0..self.dictionary.len() {
            longest = longest.max(self.text(id)?.capacity());
        }
        Ok(*self.longest.get_or_init(|| longest))
    }

    /// The identifier of `id`, as text.
    fn text(&self, id: u32) -> Result<String, DictionaryError> {
        Ok(self.dictionary.key(NodeId::new(id))?.to_string())
    }

    /// The identifiers of `ids`.
    pub(crate) fn ids(
        &self,
        ids: impl Iterator<Item = Option<u32>>,
    ) -> Result<Ids, DictionaryError> {
        let mut buf = Vec::new();
        let mut integer = |id: u32| -> Result<u64, DictionaryError> {
            buf.clear();
            self.dictionary.normalized_key(NodeId::new(id), &mut buf)?;
            let bytes: [u8; 8] = buf
                .as_slice()
                .try_into()
                .map_err(|_| DictionaryError::Corrupt("an integer key that is not 8 bytes"))?;
            Ok(u64::from_be_bytes(bytes))
        };
        Ok(match self.kind {
            Kind::Unsigned => Ids::Unsigned(
                ids.map(|id| id.map(&mut integer).transpose())
                    .collect::<Result<_, _>>()?,
            ),
            Kind::Signed => Ids::Signed(
                ids.map(|id| {
                    id.map(|id| Ok((integer(id)? ^ SIGN).cast_signed()))
                        .transpose()
                })
                .collect::<Result<_, DictionaryError>>()?,
            ),
            Kind::Text => Ids::Text(
                ids.map(|id| id.map(|id| self.text(id)).transpose())
                    .collect::<Result<_, _>>()?,
            ),
        })
    }
}

/// The values of a column as a slice: one segment, which `run::run` and `run::stored`
/// make sure of.
fn slice<T>(v: &NodeArray<T>) -> &[T] {
    v.as_slice().expect("a result column of one segment")
}

/// Value `i` of a column of integers or nodes, `None` for a null.
fn integer(valid: Option<&Validity>, column: &Column, i: usize) -> Option<i128> {
    column.integer(i, valid)
}

/// Value `i` of a measure as `f64`, `None` for a null and for a node: the order of
/// `--top`.
fn number(valid: Option<&Validity>, column: &Column, i: usize) -> Option<f64> {
    column.number(i, valid)
}

/// The node of value `i` of a column of node ids, `None` for a null.
fn node(valid: Option<&Validity>, column: &Column, i: usize) -> Option<u32> {
    match column {
        Column::Node(_) => integer(valid, column, i).and_then(|v| u32::try_from(v).ok()),
        _ => None,
    }
}

/// The rows a table shows.
pub(crate) enum Rows {
    /// The first rows, in graph order.
    First(usize),
    /// These rows, in this order, with the budget they hold.
    Chosen(Ranked),
}

impl Rows {
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::First(n) => *n,
            Self::Chosen(r) => r.rows.len(),
        }
    }

    /// Rows `range` of this order.
    fn ids(&self, range: std::ops::Range<usize>) -> Vec<u32> {
        match self {
            Self::First(_) => (range.start..range.end)
                .map(|i| u32::try_from(i).expect("a node number"))
                .collect(),
            Self::Chosen(r) => r.rows[range]
                .iter()
                .map(|&i| u32::try_from(i).expect("a node number"))
                .collect(),
        }
    }
}

/// The rows of one result to show, and whether they are ranked.
pub(crate) struct Shown<'r> {
    pub(crate) table: &'r Table,
    pub(crate) rows: Rows,
    pub(crate) ranked: bool,
    /// The limits of the call, for the refusal of a batch that does not fit.
    pub(crate) limits: Limits,
}

/// One batch of rows with their identifiers: of the rows, and of each column of nodes.
struct Batch {
    ids: Vec<u32>,
    nodes: Ids,
    columns: Vec<Option<Ids>>,
    /// The rank of the first row.
    first: u64,
}

impl Shown<'_> {
    /// The column names, as the result document lists them.
    pub(crate) fn names(&self) -> Vec<&'static str> {
        let mut names = vec!["node"];
        names.extend(self.table.columns().map(|(s, _, _)| s.name));
        if self.ranked {
            names.push("rank");
        }
        names
    }

    /// The budget of one batch of rows.
    fn reserve<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        memory: &Memory,
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<Reservation, Failure> {
        let ids = 1 + self
            .table
            .columns()
            .filter(|(_, c, _)| matches!(c, Column::Node(_)))
            .count();
        let text = ids * nodes.longest().map_err(corrupt)?;
        memory
            .reserve(
                "a batch of rows",
                MemoryKind::Anonymous,
                batch_bytes(self.rows.len(), text),
            )
            .map_err(|e| failure::memory("Printing the rows", self.limits, &e).on_existing_file())
    }

    /// Calls `f` on the rows, a batch at a time, under a reservation of `memory`.
    fn batches<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        memory: &Memory,
        f: impl FnMut(&Batch) -> Result<(), Failure>,
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<(), Failure> {
        let _held = self.reserve(nodes, memory, corrupt)?;
        self.each_batch(nodes, f, corrupt)
    }

    /// Calls `f` on the rows, a batch at a time, under a reservation the caller holds.
    fn each_batch<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        mut f: impl FnMut(&Batch) -> Result<(), Failure>,
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<(), Failure> {
        let mut start = 0;
        while start < self.rows.len() {
            let end = (start + BATCH).min(self.rows.len());
            let ids = self.rows.ids(start..end);
            let columns = self
                .table
                .columns()
                .map(|(_, c, v)| match c {
                    Column::Node(_) => nodes
                        .ids(ids.iter().map(|&i| node(v, c, i as usize)))
                        .map(Some),
                    _ => Ok(None),
                })
                .collect::<Result<_, _>>()
                .map_err(corrupt)?;
            let batch = Batch {
                nodes: nodes.ids(ids.iter().copied().map(Some)).map_err(corrupt)?,
                columns,
                ids,
                first: start as u64 + 1,
            };
            f(&batch)?;
            start = end;
        }
        Ok(())
    }

    /// The text of row `j` of `batch`: identifiers, values (`human` for a terminal,
    /// plain otherwise, N-2), and the rank.
    fn cells(&self, batch: &Batch, j: usize, human: Option<&[usize]>) -> Vec<String> {
        let id = batch.ids[j] as usize;
        let mut row = vec![batch.nodes.text(j)];
        for (k, (_, c, s)) in self.table.columns().enumerate() {
            let none = if human.is_some() { "-" } else { "" };
            let floating = matches!(c, Column::F32(_) | Column::F64(_));
            row.push(
                match (&batch.columns[k], human) {
                    (Some(ids), _) => Some(ids.text(j)).filter(|t| !t.is_empty()),
                    (None, Some(decimals)) if floating => {
                        number(s, c, id).map(|x| format!("{x:.d$}", d = decimals[k]))
                    }
                    (None, Some(_)) => match integer(s, c, id) {
                        Some(v) => Some(u64::try_from(v).map_or_else(|_| v.to_string(), count)),
                        None => number(s, c, id).map(|x| x.to_string()),
                    },
                    (None, None) => match c {
                        Column::F64(v) if is_valid(s, id) => Some(slice(v)[id].to_string()),
                        Column::F32(v) if is_valid(s, id) => Some(slice(v)[id].to_string()),
                        _ => integer(s, c, id)
                            .map(|v| v.to_string())
                            .or_else(|| number(s, c, id).map(|x| x.to_string())),
                    },
                }
                .unwrap_or_else(|| none.to_owned()),
            );
        }
        if self.ranked {
            let rank = batch.first + j as u64;
            row.push(if human.is_some() {
                count(rank)
            } else {
                rank.to_string()
            });
        }
        row
    }

    /// `head`, then the rows as the result document holds them, a JSON array written to
    /// `out` a row at a time: no more than a batch is held while they are written, and
    /// nothing is written before its budget is reserved. A reader that closes the pipe
    /// ends the rows quietly, as [`piped`](Self::piped) does.
    pub(crate) fn json_rows<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        memory: &Memory,
        (head, out): (&str, &mut impl Write),
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<(), Failure> {
        let _held = self.reserve(nodes, memory, corrupt)?;
        let mut closed = false;
        let mut send = |out: &mut dyn Write, write: &dyn Fn(&mut dyn Write) -> io::Result<()>| {
            if closed {
                return Ok(());
            }
            match write(out) {
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {
                    closed = true;
                    Ok(())
                }
                other => other.map_err(|e| failure::io("write", Path::new("standard output"), &e)),
            }
        };
        send(out, &|out| write!(out, "{head}["))?;
        let mut first = true;
        self.each_batch(
            nodes,
            |batch| {
                for j in 0..batch.ids.len() {
                    let id = batch.ids[j] as usize;
                    let mut row = vec![batch.nodes.json(j)];
                    for (k, (_, c, s)) in self.table.columns().enumerate() {
                        row.push(match (&batch.columns[k], integer(s, c, id)) {
                            (Some(ids), _) => ids.json(j),
                            (None, Some(v)) => i64::try_from(v)
                                .map(Value::from)
                                .or_else(|_| u64::try_from(v).map(Value::from))
                                .unwrap_or(Value::Null),
                            (None, None) => number(s, c, id)
                                .and_then(serde_json::Number::from_f64)
                                .map_or(Value::Null, Value::Number),
                        });
                    }
                    if self.ranked {
                        row.push((batch.first + j as u64).into());
                    }
                    let comma = !std::mem::take(&mut first);
                    send(out, &|out| {
                        if comma {
                            out.write_all(b",")?;
                        }
                        serde_json::to_writer(&mut *out, &row).map_err(io::Error::from)
                    })?;
                }
                Ok(())
            },
            corrupt,
        )?;
        send(out, &|out| out.write_all(b"]"))
    }

    /// The tab-separated form, written to `out` a batch at a time: a header, then every
    /// row shown, plain numbers (N-2).
    pub(crate) fn piped<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        memory: &Memory,
        out: &mut impl Write,
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<(), Failure> {
        // A reader that closes the pipe asked for no more rows: the end is quiet
        // (`design/DECISIONS.md`, "A closed pipe").
        let mut closed = false;
        let send = |out: &mut dyn Write, bytes: &[u8], closed: &mut bool| match out
            .write_all(bytes)
            .and_then(|()| out.flush())
        {
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {
                *closed = true;
                Ok(())
            }
            other => other.map_err(|e| failure::io("write", Path::new("standard output"), &e)),
        };
        let header = format!("{}\n", self.names().join("\t"));
        send(out, header.as_bytes(), &mut closed)?;
        let mut text = String::new();
        self.batches(
            nodes,
            memory,
            |batch| {
                if closed {
                    return Ok(());
                }
                text.clear();
                for j in 0..batch.ids.len() {
                    for (k, cell) in self.cells(batch, j, None).iter().enumerate() {
                        if k > 0 {
                            text.push('\t');
                        }
                        escape(cell, &mut text);
                    }
                    text.push('\n');
                }
                send(out, text.as_bytes(), &mut closed)
            },
            corrupt,
        )
    }

    /// The terminal form: aligned with spaces, a dim header, numbers with separators,
    /// as many decimals as tell the values shown apart (at least three significant
    /// digits of the smallest), identifiers shortened in the middle only past 80
    /// columns (W-4).
    pub(crate) fn aligned<S: ByteSource>(
        &self,
        nodes: &Nodes<'_, S>,
        memory: &Memory,
        style: Style,
        corrupt: &dyn Fn(DictionaryError) -> Failure,
    ) -> Result<String, Failure> {
        let ids = self.rows.ids(0..self.rows.len());
        let decimals: Vec<usize> = self
            .table
            .columns()
            .map(|(_, c, v)| decimals(v, c, &ids))
            .collect();
        let mut cells = Vec::new();
        self.batches(
            nodes,
            memory,
            |batch| {
                cells.extend((0..batch.ids.len()).map(|j| self.cells(batch, j, Some(&decimals))));
                Ok(())
            },
            corrupt,
        )?;
        let names = self.names();
        let width = |cells: &[Vec<String>], k: usize| {
            cells
                .iter()
                .map(|r| r[k].chars().count())
                .chain([names[k].len()])
                .max()
                .unwrap_or(0)
        };
        let mut widths: Vec<usize> = (0..names.len()).map(|k| width(&cells, k)).collect();
        let total: usize = widths.iter().sum::<usize>() + 3 * (widths.len() - 1);
        if total > WIDTH {
            let room = widths[0].saturating_sub(total - WIDTH).max(11);
            for row in &mut cells {
                row[0] = shorten(&row[0], room, style);
            }
            widths[0] = width(&cells, 0);
        }
        let line = |row: &[String]| {
            let mut l = format!("{:<w$}", row[0], w = widths[0]);
            for (k, cell) in row.iter().enumerate().skip(1) {
                let _ = write!(l, "   {cell:>w$}", w = widths[k]);
            }
            l
        };
        let header: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
        let mut out = format!("{}\n", style.dim(&line(&header)));
        for row in &cells {
            out.push_str(&line(row));
            out.push('\n');
        }
        Ok(out)
    }
}

/// Bytes a batch of `rows` rows at most holds, whose identifiers take `text` bytes of
/// text a row: [`ROW_BYTES`] a row, and the identifiers' text twice, as identifiers and
/// as the text printed.
fn batch_bytes(rows: usize, text: usize) -> u64 {
    rows.min(BATCH) as u64 * (ROW_BYTES + 2 * text as u64)
}

/// The file type of a result column `spec`; `None` for one a file cannot take yet.
fn file_type<S: ByteSource>(spec: &ColumnSpec, nodes: &Nodes<'_, S>) -> Option<Type> {
    match (spec.ty, spec.nullable) {
        (ResultColumnType::Node, nullable) => Some(nodes.file_type(nullable)),
        (ResultColumnType::U32, nullable) => Some(Type::U32(nullable)),
        (ResultColumnType::U64, nullable) => Some(Type::U64(nullable)),
        (ResultColumnType::I64, nullable) => Some(Type::I64(nullable)),
        (ResultColumnType::F64, false) => Some(Type::F64),
        (ResultColumnType::F32, false) => Some(Type::F32),
        _ => None,
    }
}

/// Bytes the rows of the result of `call` on a graph of `rows` nodes, `directed` or not,
/// hold while `shown` of them are printed or written to `out`: a batch of those, with
/// its identifiers' text; for `out`, a bound of its file's writer (`write_result`), as
/// the call declares its columns; and with `ranked` the order of every row that
/// `Table::top` sorts. A name of no format is refused before the plan.
///
/// # Errors
///
/// The keys of the identifiers could not be read.
pub(crate) fn rows_bytes<S: ByteSource>(
    nodes: &Nodes<'_, S>,
    call: &Call,
    (rows, directed): (usize, bool),
    (shown, ranked): (usize, bool),
    out: Option<&Path>,
) -> Result<u64, DictionaryError> {
    let longest = nodes.longest()?;
    let batch = [false, true]
        .into_iter()
        .map(|in_lists| {
            let schema = call.result(Shape { directed, in_lists });
            let columns: Vec<Type> = std::iter::once(nodes.file_type(false))
                .chain(schema.columns.iter().filter_map(|c| file_type(c, nodes)))
                .collect();
            let ids = 1 + schema
                .columns
                .iter()
                .filter(|c| c.ty == ResultColumnType::Node)
                .count();
            let writer = out.and_then(Format::of).map_or(0, |format| {
                format.bound(&columns, rows as u64, BATCH, longest)
            });
            batch_bytes(shown, ids * longest) + writer
        })
        .max()
        .unwrap_or(0);
    let order = if ranked { rows as u64 * 8 } else { 0 };
    Ok(batch + order)
}

/// The decimals of a floating-point column among `ids`: three significant digits of
/// the smallest non-zero value, and more while two different values would print alike.
fn decimals(valid: Option<&Validity>, column: &Column, ids: &[u32]) -> usize {
    let values: Vec<f64> = ids
        .iter()
        .filter_map(|&id| number(valid, column, id as usize))
        .filter(|x| x.is_finite())
        .collect();
    let mut smallest = values
        .iter()
        .filter(|x| **x != 0.0)
        .map(|x| x.abs())
        .fold(f64::INFINITY, f64::min);
    if !smallest.is_finite() {
        return 2;
    }
    let mut digits = 0;
    while smallest < 100.0 && digits < 15 {
        smallest *= 10.0;
        digits += 1;
    }
    let distinct: BTreeSet<u64> = values.iter().map(|x| x.to_bits()).collect();
    while digits < 17
        && values
            .iter()
            .map(|x| format!("{x:.digits$}"))
            .collect::<BTreeSet<_>>()
            .len()
            < distinct.len()
    {
        digits += 1;
    }
    digits
}

/// `text` shortened in the middle to `room` columns: its first six and last four
/// characters around `…` (W-4), or as many as fit.
fn shorten(text: &str, room: usize, style: Style) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= room {
        return text.to_owned();
    }
    let ellipsis = style.ellipsis();
    let keep = room.saturating_sub(ellipsis.chars().count());
    let tail = keep.min(4);
    let head = keep - tail;
    let head: String = chars[..head].iter().collect();
    let tail: String = chars[chars.len() - tail..].iter().collect();
    format!("{head}{ellipsis}{tail}")
}

/// Writes a table of columns `schema` to `path`, in the format of its extension, as
/// `PATH.partial` renamed into place once durable (ux-contract C-1): `fill` writes its
/// batches, and gets how to report the writer's errors. The writer is held in `memory`;
/// `refused` reports a refusal of it. Returns the bytes written.
///
/// # Errors
///
/// `UsageError` for an extension that names no format; `IoError`; `InsufficientBudget`;
/// what `fill` returns.
pub(crate) fn write(
    path: &Path,
    (memory, refused): (&Memory, &dyn Fn(&InsufficientBudget) -> Failure),
    schema: &[(&str, Type)],
    fill: impl FnOnce(&mut TableWriter, &dyn Fn(TableError) -> Failure) -> Result<(), Failure>,
) -> Result<u64, Failure> {
    let format = format_of(path)?;
    let partial = PathBuf::from(format!("{}.partial", path.display()));
    let io = |e: &io::Error| failure::io("write", path, e);
    let failed = |e| match e {
        TableError::Memory(e) => refused(&e),
        TableError::Io(e) => io(&e),
    };
    let file = File::create(&partial).map_err(|e| io(&e))?;
    let mut guard = Partial(Some(partial.clone()));
    let mut writer = TableWriter::create(file, format, schema, memory).map_err(failed)?;
    fill(&mut writer, &failed)?;
    let bytes = writer.finish().map_err(|e| io(&e))?;
    everygraph_io::persist(&partial, path).map_err(|e| io(&e))?;
    guard.0 = None;
    Ok(bytes)
}

/// Writes the whole result (`node`, then its columns, for every node) to `path`, a
/// batch at a time, each held in `memory`, within `limits`.
///
/// # Errors
///
/// As [`write()`]; `CorruptFile` when an identifier cannot be read; `Unsupported` for a
/// `bool` column, which the table writer has no type for.
pub(crate) fn write_result<S: ByteSource>(
    path: &Path,
    nodes: &Nodes<'_, S>,
    (memory, limits): (&Memory, Limits),
    table: &Table,
    corrupt: &dyn Fn(DictionaryError) -> Failure,
) -> Result<u64, Failure> {
    let mut schema = vec![("node", nodes.file_type(false))];
    for (s, _, _) in table.columns() {
        let ty = file_type(s, nodes).ok_or_else(|| {
            failure::internal(
                "A bool column, or a nullable column of reals, cannot be written to a file \
                 yet.",
            )
        })?;
        schema.push((s.name, ty));
    }
    let shown = Shown {
        table,
        rows: Rows::First(nodes.dictionary().len() as usize),
        ranked: false,
        limits,
    };
    let refused =
        |e: &InsufficientBudget| failure::memory("Printing the rows", limits, e).on_existing_file();
    write(path, (memory, &refused), &schema, |writer, failed| {
        shown.batches(
            nodes,
            memory,
            |batch| {
                let range = batch.ids[0] as usize..batch.ids[0] as usize + batch.ids.len();
                let held: Vec<Held> = table
                    .columns()
                    .map(|(_, c, v)| match c {
                        Column::U64(x) => Held::U64(
                            range
                                .clone()
                                .map(|i| is_valid(v, i).then(|| slice(x)[i]))
                                .collect(),
                        ),
                        Column::I64(x) => Held::I64(
                            range
                                .clone()
                                .map(|i| is_valid(v, i).then(|| slice(x)[i]))
                                .collect(),
                        ),
                        _ => Held::Valid(v.map(|v| range.clone().map(|i| v.get(i)).collect())),
                    })
                    .collect();
                let mut values = vec![batch.nodes.values()];
                for (((_, c, _), ids), held) in table.columns().zip(&batch.columns).zip(&held) {
                    values.push(match (c, ids, held) {
                        (_, Some(ids), _) => ids.values(),
                        (_, None, Held::U64(v)) => Values::U64(v),
                        (_, None, Held::I64(v)) => Values::I64(v),
                        (Column::F64(v), None, _) => Values::F64(&slice(v)[range.clone()]),
                        (Column::F32(v), None, _) => Values::F32(&slice(v)[range.clone()]),
                        (Column::U32(v) | Column::Node(v), None, Held::Valid(valid)) => {
                            Values::U32(&slice(v)[range.clone()], valid.as_deref())
                        }
                        _ => unreachable!("every type the schema above takes"),
                    });
                }
                writer.write(&values).map_err(failed)
            },
            corrupt,
        )
    })
}

/// What a batch of a column needs beside its values, as the table writer takes them: a
/// 64-bit column's values with their nulls, or which rows hold a value.
enum Held {
    U64(Vec<Option<u64>>),
    I64(Vec<Option<i64>>),
    Valid(Option<Vec<bool>>),
}

/// The format of `path`'s extension.
///
/// # Errors
///
/// A usage error for an extension that names none.
pub(crate) fn format_of(path: &Path) -> Result<Format, Failure> {
    Format::of(path).ok_or_else(|| {
        let ending = path.extension().map_or_else(
            || "has no extension".to_owned(),
            |e| format!("ends in .{}", e.to_string_lossy()),
        );
        Failure::new(
            "UsageError",
            format!(
                "Cannot tell the format of {}: its name {ending}.",
                path.display()
            ),
            failure::USAGE,
        )
        .ways(vec![(
            format!("a name ending in {}", Format::EXTENSIONS),
            String::new(),
        )])
    })
}

/// Removes a `.partial` file unless it was renamed into place.
pub(crate) struct Partial(pub(crate) Option<PathBuf>);

impl Drop for Partial {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Appends `value` to `out` with a tab, a newline, a carriage return and a backslash
/// written `\t`, `\n`, `\r` and `\\`, as PostgreSQL's text `COPY` does
/// (`docs/api-sketch.md` § 5.3).
fn escape(value: &str, out: &mut String) {
    for c in value.chars() {
        match c {
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_tell_the_values_shown_apart() {
        let memory = Memory::unlimited();
        let values = [0.123_456_7, 0.123_456_8, 0.5];
        let v = NodeArray::try_from_fn(&memory, "t", 3, |i| values[i]).unwrap();
        assert_eq!(decimals(None, &Column::F64(v), &[0, 1, 2]), 7);
    }

    #[test]
    fn identifiers_are_shortened_in_the_middle() {
        let style = Style {
            unicode: true,
            colour: false,
            terminal: true,
            piped: false,
        };
        let id = "0x28c6c06298d514db089934071355e5743bf21d60";
        assert_eq!(shorten(id, 11, style), "0x28c6…1d60");
        assert_eq!(shorten("short", 11, style), "short");
        let ascii = Style {
            unicode: false,
            ..style
        };
        assert_eq!(shorten(id, 11, ascii), "0x28...1d60");
    }
}
