// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The result of an operation (ADR 0033): named, typed columns over a declared
//! [`Domain`], with the facts of its run.
//!
//! - Before the run, an entry declares its [`Schema`] from the call's parameters: the
//!   domain, each column ([`ColumnSpec`]) and each fact the kernel measures
//!   ([`FactSpec`]), each with a doc line.
//! - A kernel returns an [`Output`]: its columns and facts by name. [`Table::new`]
//!   checks it against the schema, so a result always has the schema its entry
//!   declared.
//! - The executor adds what it measured of the run ([`RunFacts`]). The facts never enter
//!   the key of a stored result; they are stored beside it (`docs/spec/eg-container.md`
//!   § 6), and [`Table::record`] and [`Table::recorded`] write and read them.
//! - Ranking and top-k ([`Table::top`]) are written once, here.
//!
//! A column is held in memory as one array of its type, one value per row. A null of a
//! nullable column is the type's [`Column::NULL`] value in memory, and a cleared
//! validity bit when it is stored.

use std::collections::BTreeMap;
use std::fmt;

use everygraph_core::{
    InsufficientBudget, Memory, MemoryKind, MemoryReport, NodeArray, Reservation,
};
pub use everygraph_format::container::{Domain, Role};

use crate::edge_map::Error;
use crate::operation::{REGIMES, Regime};

/// The type of a result column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    /// Node ids of the graph, graph-order numbers ([`Column::Node`]).
    Node,
    /// [`Column::U32`].
    U32,
    /// [`Column::U64`].
    U64,
    /// [`Column::I64`].
    I64,
    /// [`Column::F32`].
    F32,
    /// [`Column::F64`].
    F64,
    /// [`Column::Bool`].
    Bool,
}

impl ColumnType {
    /// Bytes of a value in memory.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        match self {
            Self::Bool => 1,
            Self::Node | Self::U32 | Self::F32 => 4,
            Self::U64 | Self::I64 | Self::F64 => 8,
        }
    }
}

/// A column of a result, before the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnSpec {
    /// The name (`docs/api-sketch.md` § 3.2).
    pub name: &'static str,
    /// Its type.
    pub ty: ColumnType,
    /// Whether a row may have no value in it (a node a search did not reach).
    pub nullable: bool,
    /// Whether it is the group key of the rows of the domain `rows`.
    pub group: bool,
    /// One line for help, docstrings and the reference.
    pub doc: &'static str,
}

impl ColumnSpec {
    /// A column `name` of `ty`, never null, described by `doc`.
    #[must_use]
    pub const fn new(name: &'static str, ty: ColumnType, doc: &'static str) -> Self {
        Self {
            name,
            ty,
            nullable: false,
            group: false,
            doc,
        }
    }

    /// The same, nullable.
    #[must_use]
    pub const fn nullable(self) -> Self {
        Self {
            nullable: true,
            ..self
        }
    }

    /// The same, the group key of its rows.
    #[must_use]
    pub const fn group(self) -> Self {
        Self {
            group: true,
            ..self
        }
    }

    /// Its role in the stored descriptor.
    #[must_use]
    pub const fn role(&self) -> Role {
        match (self.group, self.ty) {
            (true, _) => Role::Group,
            (false, ColumnType::Node) => Role::Node,
            _ => Role::Value,
        }
    }
}

/// The type of a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactType {
    /// [`Fact::Count`].
    Count,
    /// [`Fact::Real`].
    Real,
    /// [`Fact::Bool`].
    Bool,
}

/// A fact of a run that the entry declares and its kernel measures: the iterations of
/// a convergence, the number of components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactSpec {
    /// The name, a key of the result's `meta`: lowercase words with underscores.
    pub name: &'static str,
    /// Its type.
    pub ty: FactType,
    /// One line for help, docstrings and the reference.
    pub doc: &'static str,
    /// How a person reads it, for one and for more than one, with `{}` for the value:
    /// the detail of the phase line; `None` for a fact not shown there.
    pub phrase: Option<(&'static str, &'static str)>,
    /// Whether it is in the `summary` of the result document and above the table.
    pub summary: bool,
}

impl FactSpec {
    /// A fact `name` of `ty`, described by `doc`, not shown.
    #[must_use]
    pub const fn new(name: &'static str, ty: FactType, doc: &'static str) -> Self {
        Self {
            name,
            ty,
            doc,
            phrase: None,
            summary: false,
        }
    }

    /// The same, shown as `one` or `many`.
    #[must_use]
    pub const fn phrase(self, one: &'static str, many: &'static str) -> Self {
        Self {
            phrase: Some((one, many)),
            ..self
        }
    }

    /// The same, in the summary.
    #[must_use]
    pub const fn summary(self) -> Self {
        Self {
            summary: true,
            ..self
        }
    }
}

/// The value of a fact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fact {
    /// A count.
    Count(u64),
    /// A real number.
    Real(f64),
    /// Yes or no.
    Bool(bool),
}

impl Fact {
    /// Its type.
    #[must_use]
    pub const fn ty(self) -> FactType {
        match self {
            Self::Count(_) => FactType::Count,
            Self::Real(_) => FactType::Real,
            Self::Bool(_) => FactType::Bool,
        }
    }

    /// The fact of `ty` that `text` writes, as [`Display`](fmt::Display) writes it.
    #[must_use]
    pub fn parse(ty: FactType, text: &str) -> Option<Self> {
        match ty {
            FactType::Count => text.parse().ok().map(Self::Count),
            FactType::Real => text.parse().ok().map(Self::Real),
            FactType::Bool => text.parse().ok().map(Self::Bool),
        }
    }
}

/// Counts in decimal, reals as the shortest decimal that reads back to the same bits
/// (`docs/spec/eg-container.md` § 6).
impl fmt::Display for Fact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count(x) => write!(f, "{x}"),
            Self::Real(x) => write!(f, "{x}"),
            Self::Bool(x) => write!(f, "{x}"),
        }
    }
}

/// The result of a call before it runs: its domain, its columns and the facts its run
/// measures, and whether a result on the whole graph is kept in the graph file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schema {
    /// What its rows are.
    pub domain: Domain,
    /// The columns, in order.
    pub columns: &'static [ColumnSpec],
    /// The facts, in order.
    pub facts: &'static [FactSpec],
    /// Whether it is kept in the graph file (`docs/api-sketch.md` § 2.8).
    pub stored: bool,
}

impl Schema {
    /// One row per node, of `columns`, kept in the graph file, with no fact.
    #[must_use]
    pub const fn nodes(columns: &'static [ColumnSpec]) -> Self {
        Self {
            domain: Domain::Nodes,
            columns,
            facts: &[],
            stored: true,
        }
    }

    /// The same, with `facts`.
    #[must_use]
    pub const fn facts(self, facts: &'static [FactSpec]) -> Self {
        Self { facts, ..self }
    }

    /// The same, not kept.
    #[must_use]
    pub const fn unstored(self) -> Self {
        Self {
            stored: false,
            ..self
        }
    }

    /// Bytes of its columns on `nodes` nodes, for the domain `nodes`. The rows of
    /// another domain are not known before the run: its entry counts them in its holders.
    #[must_use]
    pub fn bytes(&self, nodes: u32) -> u64 {
        match self.domain {
            Domain::Nodes => self
                .columns
                .iter()
                .map(|c| c.ty.bytes() * u64::from(nodes))
                .sum(),
            _ => 0,
        }
    }
}

/// One column of a result in memory, one value per row in the order of its domain.
#[derive(Debug)]
pub enum Column {
    /// Node ids.
    Node(NodeArray<u32>),
    /// 32-bit integers.
    U32(NodeArray<u32>),
    /// 64-bit integers.
    U64(NodeArray<u64>),
    /// Signed 64-bit integers.
    I64(NodeArray<i64>),
    /// f32 values.
    F32(NodeArray<f32>),
    /// f64 values.
    F64(NodeArray<f64>),
    /// Yes or no; never null.
    Bool(NodeArray<bool>),
}

impl Column {
    /// The value of a null row of a nullable column of node ids or `u32`: no node, no
    /// value. Of `u64`, `u64::MAX`; of `i64`, `i64::MIN`; of a real, NaN.
    pub const NULL: u32 = u32::MAX;

    /// Its type.
    #[must_use]
    pub const fn ty(&self) -> ColumnType {
        match self {
            Self::Node(_) => ColumnType::Node,
            Self::U32(_) => ColumnType::U32,
            Self::U64(_) => ColumnType::U64,
            Self::I64(_) => ColumnType::I64,
            Self::F32(_) => ColumnType::F32,
            Self::F64(_) => ColumnType::F64,
            Self::Bool(_) => ColumnType::Bool,
        }
    }

    /// Its rows.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Node(v) | Self::U32(v) => v.len(),
            Self::U64(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::F32(v) => v.len(),
            Self::F64(v) => v.len(),
            Self::Bool(v) => v.len(),
        }
    }

    /// Whether it has no row.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether row `i` holds the null value of the type (meaningful in a nullable
    /// column only).
    #[must_use]
    pub fn is_null_value(&self, i: usize) -> bool {
        match self {
            Self::Node(v) | Self::U32(v) => v[i] == Self::NULL,
            Self::U64(v) => v[i] == u64::MAX,
            Self::I64(v) => v[i] == i64::MIN,
            Self::F32(v) => v[i].is_nan(),
            Self::F64(v) => v[i].is_nan(),
            Self::Bool(_) => false,
        }
    }

    /// Row `i` as a number, for ordering and printing: `None` for a node id and for a
    /// null of a `nullable` column. A `bool` is 0 or 1.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "an order or a printed figure; integers above 2^53 round"
    )]
    pub fn number(&self, i: usize, nullable: bool) -> Option<f64> {
        if nullable && self.is_null_value(i) {
            return None;
        }
        match self {
            Self::Node(_) => None,
            Self::U32(v) => Some(f64::from(v[i])),
            Self::U64(v) => Some(v[i] as f64),
            Self::I64(v) => Some(v[i] as f64),
            Self::F32(v) => Some(f64::from(v[i])),
            Self::F64(v) => Some(v[i]),
            Self::Bool(v) => Some(f64::from(u8::from(v[i]))),
        }
    }

    /// Row `i` of an integer column or of node ids, `None` for a real, a `bool` and a
    /// null of a `nullable` column.
    #[must_use]
    pub fn integer(&self, i: usize, nullable: bool) -> Option<i128> {
        if nullable && self.is_null_value(i) {
            return None;
        }
        match self {
            Self::Node(v) | Self::U32(v) => Some(i128::from(v[i])),
            Self::U64(v) => Some(i128::from(v[i])),
            Self::I64(v) => Some(i128::from(v[i])),
            Self::F32(_) | Self::F64(_) | Self::Bool(_) => None,
        }
    }
}

/// What a kernel computed: its columns and the facts of its run, by name. A call's
/// [`Table`] checks them against the entry's [`Schema`].
#[derive(Debug, Default)]
pub struct Output {
    /// The columns.
    pub columns: Vec<(&'static str, Column)>,
    /// The facts its run measured.
    pub facts: Vec<(&'static str, Fact)>,
}

impl Output {
    /// One column, and no fact.
    #[must_use]
    pub fn column(name: &'static str, column: Column) -> Self {
        Self::columns(vec![(name, column)])
    }

    /// `columns`, and no fact.
    #[must_use]
    pub fn columns(columns: Vec<(&'static str, Column)>) -> Self {
        Self {
            columns,
            facts: Vec::new(),
        }
    }

    /// The same, with `facts`.
    #[must_use]
    pub fn with_facts(self, facts: Vec<(&'static str, Fact)>) -> Self {
        Self { facts, ..self }
    }
}

/// A change the executor made at a pass boundary (`f1-07-planner-v2` emits them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adaptation {
    /// The pass after which it changed.
    pub pass: u64,
    /// What changed.
    pub what: String,
    /// Why.
    pub why: String,
}

/// What the executor measured of a run, one record per result. A fact not measured is
/// absent, never 0; no field holds a predicted time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunFacts {
    /// How the run read its lists.
    pub regime: Option<Regime>,
    /// How its data was read: mapped, read into the heap, direct (`f2-01`).
    pub read_mode: Option<String>,
    /// The share of the data part that was resident in memory when it began (`f2-01`).
    pub resident_share: Option<f64>,
    /// The threads it ran on.
    pub threads: Option<u32>,
    /// The bytes reserved for each purpose, at its peak, in name order.
    pub reserved: Vec<(String, u64)>,
    /// The memory the plan estimated for it.
    pub estimate: Option<u64>,
    /// The most bytes its budget held (`Budget::peak`).
    pub peak: Option<u64>,
    /// The passes over the lists its plan counted, at most.
    pub passes_counted: Option<u64>,
    /// The passes it made.
    pub passes: Option<u64>,
    /// The bytes it read.
    pub bytes_read: Option<u64>,
    /// The rates measured during the run, per second, in name order (`f1-06`).
    pub rates: Vec<(String, f64)>,
    /// Each change at a pass boundary, in order.
    pub adaptations: Vec<Adaptation>,
    /// Its wall time, in nanoseconds.
    pub wall_ns: Option<u64>,
    /// Its CPU time over every thread, in nanoseconds.
    pub cpu_ns: Option<u64>,
}

/// The names under which [`RunFacts`] are recorded, which no fact of an entry takes.
pub const RUN_FACTS: [&str; 12] = [
    "regime",
    "read_mode",
    "resident_share",
    "threads",
    "reserved",
    "memory",
    "passes",
    "bytes_read",
    "rate",
    "adaptation",
    "wall_ns",
    "cpu_ns",
];

impl RunFacts {
    /// Records what `report`, the budget of the run, saw: its peak, and the peak of each
    /// purpose of anonymous memory.
    pub fn measured(&mut self, report: &MemoryReport) {
        self.peak = Some(report.peak);
        self.reserved = report
            .purposes
            .iter()
            .filter(|p| p.kind == MemoryKind::Anonymous && p.peak > 0)
            .map(|p| (p.purpose.to_owned(), p.peak))
            .collect();
    }

    /// The relative error of the memory estimate (`docs/ux-contract.md` P-9):
    /// `(actual − estimate) / actual`; 0 when both are 0; `None` when the actual is 0
    /// and the estimate is not, or when either was not measured.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "a ratio of byte counts")]
    pub fn estimate_error(&self) -> Option<f64> {
        let (estimate, actual) = (self.estimate?, self.peak?);
        match (estimate, actual) {
            (0, 0) => Some(0.0),
            (_, 0) => None,
            _ => Some((actual as f64 - estimate as f64) / actual as f64),
        }
    }

    /// The facts as the parameters of a record, by name without the record's prefix.
    fn write(&self, out: &mut BTreeMap<String, String>) {
        let mut put = |k: String, v: Option<String>| {
            if let Some(v) = v {
                out.insert(k, v);
            }
        };
        put(
            "regime".into(),
            self.regime.map(|r| regime_name(r).to_owned()),
        );
        put("read_mode".into(), self.read_mode.clone());
        put(
            "resident_share".into(),
            self.resident_share.map(|x| x.to_string()),
        );
        put("threads".into(), self.threads.map(|x| x.to_string()));
        for (purpose, bytes) in &self.reserved {
            put(format!("reserved.{purpose}"), Some(bytes.to_string()));
        }
        put(
            "memory.estimate".into(),
            self.estimate.map(|x| x.to_string()),
        );
        put("memory.peak".into(), self.peak.map(|x| x.to_string()));
        put(
            "passes.counted".into(),
            self.passes_counted.map(|x| x.to_string()),
        );
        put("passes.made".into(), self.passes.map(|x| x.to_string()));
        put("bytes_read".into(), self.bytes_read.map(|x| x.to_string()));
        for (name, rate) in &self.rates {
            put(format!("rate.{name}"), Some(rate.to_string()));
        }
        for (k, a) in self.adaptations.iter().enumerate() {
            put(format!("adaptation.{k}.pass"), Some(a.pass.to_string()));
            put(format!("adaptation.{k}.what"), Some(a.what.clone()));
            put(format!("adaptation.{k}.why"), Some(a.why.clone()));
        }
        put("wall_ns".into(), self.wall_ns.map(|x| x.to_string()));
        put("cpu_ns".into(), self.cpu_ns.map(|x| x.to_string()));
    }

    /// The facts a record holds, by name without its prefix, as [`Table::record`] writes
    /// them; another name is left out, and a fact that does not read back is absent.
    pub fn recorded<'a>(facts: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut run = Self::default();
        let mut adaptations: BTreeMap<u64, (Option<u64>, String, String)> = BTreeMap::new();
        for (k, v) in facts {
            let count = || v.parse::<u64>().ok();
            match k {
                "regime" => run.regime = REGIMES.iter().copied().find(|r| regime_name(*r) == v),
                "read_mode" => run.read_mode = Some(v.to_owned()),
                "resident_share" => run.resident_share = v.parse().ok(),
                "threads" => run.threads = v.parse().ok(),
                "memory.estimate" => run.estimate = count(),
                "memory.peak" => run.peak = count(),
                "passes.counted" => run.passes_counted = count(),
                "passes.made" => run.passes = count(),
                "bytes_read" => run.bytes_read = count(),
                "wall_ns" => run.wall_ns = count(),
                "cpu_ns" => run.cpu_ns = count(),
                _ => {
                    if let Some(purpose) = k.strip_prefix("reserved.") {
                        run.reserved
                            .extend(count().map(|b| (purpose.to_owned(), b)));
                    } else if let Some(name) = k.strip_prefix("rate.") {
                        run.rates
                            .extend(v.parse().ok().map(|r| (name.to_owned(), r)));
                    } else if let Some((i, field)) = k
                        .strip_prefix("adaptation.")
                        .and_then(|rest| rest.split_once('.'))
                        .and_then(|(i, f)| Some((i.parse::<u64>().ok()?, f)))
                    {
                        let a = adaptations.entry(i).or_default();
                        match field {
                            "pass" => a.0 = count(),
                            "what" => v.clone_into(&mut a.1),
                            "why" => v.clone_into(&mut a.2),
                            _ => {}
                        }
                    }
                }
            }
        }
        run.adaptations = adaptations
            .into_values()
            .filter_map(|(pass, what, why)| {
                Some(Adaptation {
                    pass: pass?,
                    what,
                    why,
                })
            })
            .collect();
        run
    }
}

/// A regime by its name in a plan document (`docs/ux-contract.md` § 3.6).
#[must_use]
pub const fn regime_name(r: Regime) -> &'static str {
    match r {
        Regime::InMemory => "in_memory",
        Regime::Mapped => "mapped",
        Regime::Streamed => "streamed",
    }
}

/// A result: its schema, its columns in the schema's order, the facts its kernel
/// measured, and the facts the executor measured of its run.
#[derive(Debug)]
pub struct Table {
    schema: Schema,
    columns: Vec<Column>,
    facts: Vec<(&'static str, Fact)>,
    /// What the executor measured.
    pub run: RunFacts,
}

impl Table {
    /// The result of `output` under `schema`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when the columns are not the schema's, by name, type and
    /// order, with as many rows each (one per node of a `nodes` result of `nodes`
    /// nodes; one of a `one` result), or a fact is not one of the schema's, of its type.
    pub fn new(schema: Schema, output: Output, nodes: u32) -> Result<Self, Error> {
        let names = output.columns.iter().map(|(n, c)| (*n, c.ty()));
        if !names.eq(schema.columns.iter().map(|c| (c.name, c.ty))) {
            return Err(Error::Invalid(
                "a result whose columns are not its schema's",
            ));
        }
        let rows = output.columns.first().map(|(_, c)| c.len());
        let fits = match schema.domain {
            Domain::Nodes => rows.is_none_or(|r| r as u64 == u64::from(nodes)),
            Domain::One => rows.is_none_or(|r| r == 1),
            _ => true,
        };
        if !fits || output.columns.iter().any(|(_, c)| Some(c.len()) != rows) {
            return Err(Error::Invalid("a result whose rows are not its domain's"));
        }
        for (name, fact) in &output.facts {
            if !schema
                .facts
                .iter()
                .any(|f| f.name == *name && f.ty == fact.ty())
            {
                return Err(Error::Invalid("a fact its schema does not declare"));
            }
        }
        Ok(Self {
            schema,
            columns: output.columns.into_iter().map(|(_, c)| c).collect(),
            facts: output.facts,
            run: RunFacts::default(),
        })
    }

    /// Its schema.
    #[must_use]
    pub const fn schema(&self) -> &Schema {
        &self.schema
    }

    /// Each column with its spec, in order.
    pub fn columns(&self) -> impl ExactSizeIterator<Item = (&ColumnSpec, &Column)> {
        self.schema.columns.iter().zip(&self.columns)
    }

    /// Its columns, by value, in order.
    #[must_use]
    pub fn into_columns(self) -> Vec<(ColumnSpec, Column)> {
        self.schema
            .columns
            .iter()
            .copied()
            .zip(self.columns)
            .collect()
    }

    /// Its rows.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.columns.first().map_or(0, Column::len)
    }

    /// The facts its kernel measured, in the schema's order.
    pub fn facts(&self) -> impl Iterator<Item = (&FactSpec, Fact)> {
        self.schema
            .facts
            .iter()
            .filter_map(|f| Some((f, self.fact(f.name)?)))
    }

    /// Fact `name`, if measured.
    #[must_use]
    pub fn fact(&self, name: &str) -> Option<Fact> {
        self.facts.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
    }

    /// Every fact as the parameters of its record (`docs/spec/eg-container.md` § 6),
    /// by name without the prefix: the kernel's under their names, the executor's under
    /// the names of [`RUN_FACTS`].
    #[must_use]
    pub fn record(&self) -> BTreeMap<String, String> {
        let mut out: BTreeMap<String, String> = self
            .facts()
            .map(|(f, v)| (f.name.to_owned(), v.to_string()))
            .collect();
        self.run.write(&mut out);
        out
    }

    /// The same table with the facts `facts` hold, written by [`record`](Self::record): a
    /// fact of the schema that does not read back as its type is absent.
    #[must_use]
    pub fn recorded<'a>(mut self, facts: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let facts: Vec<(&str, &str)> = facts.into_iter().collect();
        self.facts = self
            .schema
            .facts
            .iter()
            .filter_map(|f| {
                let (_, text) = facts.iter().find(|(n, _)| *n == f.name)?;
                Some((f.name, Fact::parse(f.ty, text)?))
            })
            .collect();
        self.run = RunFacts::recorded(
            facts
                .into_iter()
                .filter(|(n, _)| !self.schema.facts.iter().any(|f| f.name == *n)),
        );
        self
    }

    /// The rows of the `n` largest values of column `by`, largest first, ties in row
    /// order, nulls left out (`docs/api-sketch.md` § 2.12): a selection and a sort of
    /// the `n`, in an array of the budget. A column of node ids has no order: its rows
    /// are left out.
    ///
    /// # Errors
    ///
    /// The array of every row does not fit the budget.
    pub fn top(&self, by: usize, n: usize, memory: &Memory) -> Result<Ranked, InsufficientBudget> {
        let (spec, column) = (&self.schema.columns[by], &self.columns[by]);
        let rows = column.len();
        let held = memory.reserve("the rows of a top", MemoryKind::Anonymous, rows as u64 * 8)?;
        let value = |i: u64| column.number(row(i), spec.nullable);
        let mut ids: Vec<u64> = (0..rows as u64).filter(|&i| value(i).is_some()).collect();
        let key = |i: u64| value(i).unwrap_or(f64::NEG_INFINITY);
        let order = |a: &u64, b: &u64| key(*b).total_cmp(&key(*a)).then(a.cmp(b));
        if n < ids.len() {
            ids.select_nth_unstable_by(n, order);
            ids.truncate(n);
        }
        ids.sort_unstable_by(order);
        Ok(Ranked {
            rows: ids,
            _held: held,
        })
    }
}

fn row(i: u64) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

/// Rows of a [`Table`] in the order of [`Table::top`], with the budget they hold.
#[derive(Debug)]
pub struct Ranked {
    /// The rows, largest first.
    pub rows: Vec<u64>,
    _held: Reservation,
}
