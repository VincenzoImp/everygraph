// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The declaration of a whole-graph operation (ADR 0032): one [`Entry`] beside each
//! kernel, listed by its crate's `operations()`. `everygraph-engine` collects the
//! lists, dispatches and plans through them, and the command line and Python derive
//! their forms from them.
//!
//! An entry says:
//!
//! - what the operation is: its name, its version, its [`Param`]eters and its result
//!   columns ([`Schema`]);
//! - what it can do: its capability [`Sheet`];
//! - what it reads of a graph ([`Needs`]): the in-lists, the undirected projection, the
//!   weights of the entries, a raw copy. The engine builds what the file lacks;
//! - what it costs ([`Work`]): the bytes each holder of its state takes per node and per
//!   entry, and the passes over the lists. These are formulas over the graph's counts
//!   ([`Counts`]), never machine constants;
//! - how it runs ([`Kernel`]), on any source of the framework.
//!
//! The types of a call ([`Call`], [`Lanes`], [`Output`]) are here too, so that every crate
//! of algorithms declares its operations without depending on the engine.

use std::fmt;
use std::ops::Range;

use everygraph_core::{Memory, NodeArray, SegVec};

use crate::edge_map::{
    Compressed, Error, PART_ENTRIES, Plan, Raw, Settings, Source, View, WAVE, Work as Done,
};

/// The value of a parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// No value: an optional parameter left out.
    Unset,
    /// A flag.
    Bool(bool),
    /// A count.
    Count(u32),
    /// A real number.
    Real(f64),
    /// A node, by its dense id.
    Node(u32),
    /// Nodes, by their dense ids.
    Nodes(Vec<u32>),
    /// One of the parameter's choices.
    Choice(&'static str),
}

/// The type of a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// [`Value::Bool`].
    Bool,
    /// [`Value::Count`].
    Count,
    /// [`Value::Real`].
    Real,
    /// [`Value::Node`].
    Node,
    /// [`Value::Nodes`].
    Nodes,
    /// [`Value::Choice`], one of these.
    Choice(&'static [&'static str]),
}

/// How a parameter enters the key a stored result is found by
/// (`docs/spec/eg-container.md` § 6).
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    /// Always.
    Always,
    /// Except at this value, the one every earlier version used, so that their keys
    /// stay the same.
    Unless(Value),
}

/// A parameter of an operation.
#[derive(Clone, Debug)]
pub struct Param {
    /// The name, as Python spells it (`docs/api-sketch.md` § 3.2).
    pub name: &'static str,
    /// Its type.
    pub ty: Type,
    /// The value when a call gives none; `None`: every call gives it.
    pub default: Option<Value>,
    /// One line for help and docstrings.
    pub doc: &'static str,
    /// How it enters the key of a stored result.
    pub key: Key,
    /// A value that needs less memory, and what it gives up: a refusal offers it when it
    /// fits (P-15). It is never chosen for the caller (DESIGN D14).
    pub lighter: Option<(Value, &'static str)>,
}

/// Why a call's parameters were not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgError {
    /// The operation has no parameter of this name.
    Unknown(String),
    /// The parameter has no default, and the call gave none.
    Missing(&'static str),
    /// The value is not of the parameter's type, or not one of its choices.
    Type(&'static str),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "no parameter {name}"),
            Self::Missing(name) => write!(f, "{name} is required"),
            Self::Type(name) => write!(f, "{name} has a value of another type"),
        }
    }
}

impl std::error::Error for ArgError {}

/// The parameters of a call, each with its value, in the order of the entry's list.
#[derive(Clone, Debug)]
pub struct Args {
    params: &'static [Param],
    values: Vec<Value>,
}

impl Args {
    /// The value of `name`.
    ///
    /// # Panics
    ///
    /// If the operation has no parameter `name`: a bug of its entry.
    #[must_use]
    pub fn get(&self, name: &str) -> &Value {
        let i = self.params.iter().position(|p| p.name == name);
        &self.values[i.unwrap_or_else(|| panic!("no parameter {name}"))]
    }

    /// The flag `name`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a flag.
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        match self.get(name) {
            Value::Bool(b) => *b,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// The count `name`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a count.
    #[must_use]
    pub fn count(&self, name: &str) -> u32 {
        self.maybe_count(name)
            .unwrap_or_else(|| panic!("{name} is unset"))
    }

    /// The count `name`, `None` if it is unset.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is neither a count nor unset.
    #[must_use]
    pub fn maybe_count(&self, name: &str) -> Option<u32> {
        match self.get(name) {
            Value::Count(x) => Some(*x),
            Value::Unset => None,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// The real number `name`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a real number.
    #[must_use]
    pub fn real(&self, name: &str) -> f64 {
        match self.get(name) {
            Value::Real(x) => *x,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// The node `name`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a node.
    #[must_use]
    pub fn node(&self, name: &str) -> u32 {
        match self.get(name) {
            Value::Node(v) => *v,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// The nodes `name`, `None` if it is unset.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a list of nodes.
    #[must_use]
    pub fn nodes(&self, name: &str) -> Option<&[u32]> {
        match self.get(name) {
            Value::Nodes(v) => Some(v),
            Value::Unset => None,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// The choice `name`.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and if it is not a choice.
    #[must_use]
    pub fn choice(&self, name: &str) -> &'static str {
        match self.get(name) {
            Value::Choice(c) => c,
            other => panic!("{name} is {other:?}"),
        }
    }
}

/// The kernel classes of ADR 0014: what makes each deterministic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// One answer, in a canonical form: BFS levels, components, core numbers, degrees.
    UniqueAnswer,
    /// One of several answers, by a priority rule: BFS parents.
    ChoiceBearing,
    /// Floating-point sums and rounds whose order is fixed: `PageRank`, Leiden.
    OrderSensitive,
}

/// How far an operation has passed the quality gates of CLAUDE.md § 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    /// Not all of them yet.
    Experimental,
    /// All of them.
    Stable,
}

/// How an operation reads its lists (DESIGN D11, ux-contract § 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// The state and the compressed edges fit the budget.
    InMemory,
    /// The state fits; the edges are read from the map as needed.
    Mapped,
    /// The state fits; the edges are read in passes, in windows in the budget.
    Streamed,
}

/// Every regime.
pub const REGIMES: &[Regime] = &[Regime::InMemory, Regime::Mapped, Regime::Streamed];

/// What an operation can do, whatever its parameters.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// Its kernel class (ADR 0014).
    pub class: Class,
    /// Exact, or an approximation.
    pub exact: bool,
    /// The same bits at any thread count, chunking and source (DESIGN D14).
    pub deterministic: bool,
    /// Its passes read the lists in any order (r11 § 2.5).
    pub order_free: bool,
    /// The regimes it runs in.
    pub regimes: &'static [Regime],
    /// Its tier.
    pub stability: Stability,
    /// Exempt from the check that its run stays within its memory bound: it has no
    /// counted work yet. Only an `experimental` entry may be.
    pub exempt: bool,
}

/// What an operation does with the in-lists of a directed graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InLists {
    /// It never reads them.
    Never,
    /// It reads them when the file holds them, and gives the same result without.
    Helps,
    /// It reads them when the file holds them, and gives more with them.
    Reads,
    /// It reads them; the engine builds them when the file does not hold them.
    Needs,
}

/// What a call reads of a graph besides its out-lists: the representations the engine
/// provides, building those the file lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Needs {
    /// The in-lists of a directed graph.
    pub in_lists: InLists,
    /// On a directed graph, the undirected projection in place of both lists.
    pub projection: bool,
    /// A result column that is each node's degree in the undirected projection of a
    /// directed graph, which the engine counts from both lists, after the kernel.
    pub projection_degrees: Option<&'static str>,
    /// The weights of the entries: their events, when a pair repeats.
    pub weights: bool,
    /// A raw copy of the out-lists that the session holds: a traversal of the whole
    /// graph reads it (ADR 0004).
    pub raw: bool,
}

impl Needs {
    /// The out-lists alone.
    pub const OUT: Self = Self {
        in_lists: InLists::Never,
        projection: false,
        projection_degrees: None,
        weights: false,
        raw: false,
    };

    /// Whether a run on a directed graph reads its in-lists, or the projection made with
    /// them, when the graph has them.
    #[must_use]
    pub fn reads_in(&self) -> bool {
        self.projection || matches!(self.in_lists, InLists::Reads | InLists::Needs)
    }

    /// Whether a run on a directed graph cannot do without its in-lists.
    #[must_use]
    pub fn requires_in(&self) -> bool {
        self.projection || self.in_lists == InLists::Needs
    }
}

/// The type of a result column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    /// [`Column::U32`].
    U32,
    /// [`Column::F64`].
    F64,
    /// [`Column::F32`].
    F32,
}

/// A column of a result, before the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnSpec {
    /// The name (`docs/api-sketch.md` § 3.2).
    pub name: &'static str,
    /// Its type.
    pub ty: ColumnType,
}

/// The result of a call before it runs: its columns after `node`, and whether it is kept
/// in the graph file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
    /// The columns, in order.
    pub columns: Vec<ColumnSpec>,
    /// Whether a result on the whole graph is kept in the graph file, which holds one
    /// column per result (`docs/api-sketch.md` § 2.8).
    pub stored: bool,
}

/// The graph a call's result and needs depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// Whether the graph is directed.
    pub directed: bool,
    /// Whether the run reads its in-lists.
    pub in_lists: bool,
}

/// The counts the counted work is a formula of: what the graph file's index says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Nodes.
    pub nodes: u32,
    /// Entries of the lists the kernel reads.
    pub entries: u64,
    /// The longest of those lists.
    pub max_degree: u32,
    /// Whether the graph is directed.
    pub directed: bool,
    /// Whether the run reads the in-lists of a directed graph.
    pub in_lists: bool,
    /// Whether some pair repeats: the entries have events, which a call that counts
    /// edges reads as weights.
    pub repeats: bool,
}

impl Counts {
    /// The most a node list of a small graph holds beyond its bound in nodes: its first
    /// buffer of 4 ids (`SegVec`'s `MIN_GROWTH`), beside the next while that one is made.
    pub const SMALLEST_LIST: u64 = 2 * 4 * 4;

    /// Bytes of a `NodeSet`: a word per 64 nodes, and a summary word per 64 words
    /// (`edge_map::node`).
    #[must_use]
    pub fn node_set(&self) -> u64 {
        let words = u64::from(self.nodes).div_ceil(64);
        (words + words.div_ceil(64)) * 8
    }

    /// What `Plan::push_with` holds for the long lists of one wave: their copy (no more
    /// entries than the longest list, or `WAVE`), and a range and a result per part.
    #[must_use]
    pub fn long_lists(&self) -> u64 {
        let entries = u64::from(self.max_degree).max(WAVE as u64);
        let parts = 2 * entries / PART_ENTRIES as u64 + 1;
        let part = size_of::<(usize, Range<usize>)>() + size_of::<Option<(u64, Done)>>();
        4 * entries + parts * part as u64
    }
}

/// The kind of a holder's bound (ADR 0032).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    /// The bytes are known before the run.
    Exact,
    /// The run stays under them.
    Upper,
    /// The least the run needs; it takes more when the graph's structure asks for it.
    /// No kernel spills the rest to scratch yet (`f1-18-registry-shape`).
    Spillable,
}

/// One holder of an operation's state: its bytes per node, per entry and besides, and the
/// kind of their bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holder {
    /// What it holds.
    pub name: &'static str,
    /// Bytes per node.
    pub per_node: u64,
    /// Bytes per entry of the lists read.
    pub per_entry: u64,
    /// Bytes besides.
    pub fixed: u64,
    /// The kind of the bound.
    pub bound: Bound,
    /// The purposes its reservations are made under: an exact holder's bytes are their
    /// peaks (`Budget::report`), and a spillable holder's are left out when the other
    /// holders are checked.
    pub purposes: &'static [&'static str],
}

impl Holder {
    /// Its bytes on a graph of these counts.
    #[must_use]
    pub fn bytes(&self, counts: &Counts) -> u64 {
        self.per_node
            .saturating_mul(u64::from(counts.nodes))
            .saturating_add(self.per_entry.saturating_mul(counts.entries))
            .saturating_add(self.fixed)
    }
}

/// How a kernel reads its lists (ADR 0029).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Whole passes in node order.
    Scan,
    /// Frontiers by random access, and scans.
    Mixed,
}

/// The counted work of a call on a graph of given counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    /// The holders of its state.
    pub holders: Vec<Holder>,
    /// How it reads.
    pub access: Access,
    /// The readers each worker holds on each list it reads.
    pub readers: u64,
    /// Bytes of its result columns.
    pub output: u64,
    /// Whole passes over the lists it reads: the fewest and the most, a bound for a
    /// convergence kernel. `None` for a search, whose levels set its passes.
    pub passes: Option<(u64, u64)>,
    /// What it does and how often, as `explain` writes it: `compute ranks`, `100
    /// iterations at most`.
    pub step: (&'static str, String),
}

impl Work {
    /// The bytes of its holders.
    #[must_use]
    pub fn state(&self, counts: &Counts) -> u64 {
        self.holders.iter().map(|h| h.bytes(counts)).sum()
    }

    /// Whether every holder has a bound the run stays under.
    #[must_use]
    pub fn bounded(&self) -> bool {
        self.holders.iter().all(|h| h.bound != Bound::Spillable)
    }
}

/// One column of a result, one value per node in node order.
#[derive(Debug)]
pub enum Column {
    /// Integers; `null` is the value that stands for none (`bfs` where a node is not
    /// reached).
    U32 {
        /// The values.
        values: NodeArray<u32>,
        /// The value that means null, if any.
        null: Option<u32>,
        /// Whether the values are nodes, by their number (`bfs`'s `parent`).
        nodes: bool,
    },
    /// f64 values.
    F64(NodeArray<f64>),
    /// f32 values.
    F32(NodeArray<f32>),
}

impl Column {
    /// Integers that are not nodes, with no null.
    #[must_use]
    pub fn labels(values: NodeArray<u32>) -> Self {
        Self::U32 {
            values,
            null: None,
            nodes: false,
        }
    }
}

/// What an operation computed.
#[derive(Debug)]
pub struct Output {
    /// The columns after `node`, by name (`docs/api-sketch.md` § 3.2).
    pub columns: Vec<(&'static str, Column)>,
    /// Iterations run, for an iteration.
    pub iterations: Option<u32>,
    /// Whether it stopped below its tolerance, for an iteration.
    pub converged: Option<bool>,
}

impl Output {
    /// One column, and no facts.
    #[must_use]
    pub fn column(name: &'static str, column: Column) -> Self {
        Self {
            columns: vec![(name, column)],
            iterations: None,
            converged: None,
        }
    }
}

/// The lists a kernel reads, by plans of one brand: the out-lists, and the in-lists of a
/// directed graph when the call reads them; with one weight per entry of each, when the
/// call counts them; and the settings the plans were made with.
#[derive(Clone, Copy, Debug)]
pub struct Lanes<'p, 's, 'g, S: Source> {
    /// The out-lists; the lists of an undirected graph.
    pub out: &'p Plan<'s, 'g, S>,
    /// The in-lists of a directed graph.
    pub inn: Option<&'p Plan<'s, 'g, S>>,
    /// Whether the graph is directed.
    pub directed: bool,
    /// The weights of the entries of `out` and of `inn`.
    pub weights: [Option<&'p SegVec<f64>>; 2],
    /// How the plans cut and read, for a kernel that makes plans of its own.
    pub settings: Settings,
}

impl<'p, 's, 'g, S: Source> Lanes<'p, 's, 'g, S> {
    /// The out-lists `out` of a graph that is `directed` or not, alone, made with the
    /// default settings.
    #[must_use]
    pub fn out(out: &'p Plan<'s, 'g, S>, directed: bool) -> Self {
        Self {
            out,
            inn: None,
            directed,
            weights: [None; 2],
            settings: Settings::default(),
        }
    }

    /// The same, with `weights`.
    #[must_use]
    pub fn weighted(self, weights: [Option<&'p SegVec<f64>>; 2]) -> Self {
        Self { weights, ..self }
    }

    /// The same, made with `settings`.
    #[must_use]
    pub fn with_settings(self, settings: Settings) -> Self {
        Self { settings, ..self }
    }
}

/// The call into a kernel, on any source.
pub trait Kernel: Sync {
    /// Runs the kernel with `args` on `lanes` within `memory`. The engine has checked
    /// the call against its [`Needs`]: a directed graph's lanes hold the in-lists when
    /// it needs them, and a call that reads the projection gets it as the lists of an
    /// undirected graph.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

/// A [`Kernel`] for each source the engine reads, so that an entry holds its kernel as a
/// value. Every kernel has it.
pub trait Run: Sync {
    /// [`Kernel::run`] on raw arrays.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn raw(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Raw<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on the compressed lists.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn compressed(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Compressed<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on a view of raw arrays.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn raw_view(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, View<'_, Raw<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error>;

    /// [`Kernel::run`] on a view of the compressed lists.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn compressed_view(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, View<'_, Compressed<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl<K: Kernel> Run for K {
    fn raw(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Raw<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Compressed<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn raw_view(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, View<'_, Raw<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed_view(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, View<'_, Compressed<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }
}

mod sealed {
    #[expect(
        unnameable_types,
        reason = "it seals `Lists`: no other crate implements it"
    )]
    pub trait Sealed {}
}

/// A source an entry's kernel runs on: one of the methods of [`Run`].
pub trait Lists: Source + Sized + sealed::Sealed {
    /// `kernel` on `lanes`.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn run(
        kernel: &dyn Run,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl sealed::Sealed for Raw<'_> {}
impl sealed::Sealed for Compressed<'_> {}
impl sealed::Sealed for View<'_, Raw<'_>> {}
impl sealed::Sealed for View<'_, Compressed<'_>> {}

impl Lists for Raw<'_> {
    fn run(
        kernel: &dyn Run,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw(args, lanes, memory)
    }
}

impl Lists for Compressed<'_> {
    fn run(
        kernel: &dyn Run,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed(args, lanes, memory)
    }
}

impl Lists for View<'_, Raw<'_>> {
    fn run(
        kernel: &dyn Run,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw_view(args, lanes, memory)
    }
}

impl Lists for View<'_, Compressed<'_>> {
    fn run(
        kernel: &dyn Run,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed_view(args, lanes, memory)
    }
}

/// An operation, declared once beside its kernel (ADR 0032).
pub struct Entry {
    /// The name (`docs/api-sketch.md` § 3.2): `g.NAME()`, `everygraph run NAME`.
    pub name: &'static str,
    /// The version of its algorithm: a stored result of another version is not served.
    pub version: u32,
    /// One line for help and docstrings.
    pub doc: &'static str,
    /// Its parameters, in the order a key and a plan list them.
    pub params: &'static [Param],
    /// What it can do.
    pub sheet: Sheet,
    /// Its result on a graph of this shape.
    pub result: fn(&Args, Shape) -> Schema,
    /// What it reads of a graph that is directed or not; the reason it cannot run on it.
    pub needs: fn(&Args, bool) -> Result<Needs, &'static str>,
    /// Its counted work on a graph of these counts.
    pub work: fn(&Args, &Counts) -> Work,
    /// Its kernel.
    pub kernel: &'static dyn Run,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("name", &self.name)
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl Entry {
    /// A call of this operation with the values `given` by name, the others at their
    /// defaults.
    ///
    /// # Errors
    ///
    /// [`ArgError`] for a name it does not have, a value of another type or choice, or a
    /// parameter without a default that is not given.
    pub fn call<'n>(
        &'static self,
        given: impl IntoIterator<Item = (&'n str, Value)>,
    ) -> Result<Call, ArgError> {
        let mut values: Vec<Option<Value>> =
            self.params.iter().map(|p| p.default.clone()).collect();
        for (name, value) in given {
            let i = self
                .params
                .iter()
                .position(|p| p.name == name)
                .ok_or_else(|| ArgError::Unknown(name.to_owned()))?;
            let p = &self.params[i];
            let fits = match (p.ty, &value) {
                (_, Value::Unset) => p.default == Some(Value::Unset),
                (Type::Bool, Value::Bool(_))
                | (Type::Count, Value::Count(_))
                | (Type::Real, Value::Real(_))
                | (Type::Node, Value::Node(_))
                | (Type::Nodes, Value::Nodes(_)) => true,
                (Type::Choice(choices), Value::Choice(c)) => choices.contains(c),
                _ => false,
            };
            if !fits {
                return Err(ArgError::Type(p.name));
            }
            values[i] = Some(value);
        }
        let values = values
            .into_iter()
            .zip(self.params)
            .map(|(v, p)| v.ok_or(ArgError::Missing(p.name)))
            .collect::<Result<_, _>>()?;
        Ok(Call {
            entry: self,
            args: Args {
                params: self.params,
                values,
            },
        })
    }
}

impl Entry {
    /// Its calls with every choice of every choice parameter and both values of every
    /// flag, the other parameters at their defaults, and a parameter without a default at
    /// the node `node`: what the determinism grid and the bound checks run.
    #[must_use]
    pub fn variants(&'static self, node: u32) -> Vec<Call> {
        let mut calls: Vec<Vec<(&str, Value)>> = vec![Vec::new()];
        for p in self.params {
            let values: Vec<Value> = match p.ty {
                Type::Choice(choices) => choices.iter().map(|c| Value::Choice(c)).collect(),
                Type::Bool => vec![Value::Bool(false), Value::Bool(true)],
                Type::Node if p.default.is_none() => vec![Value::Node(node)],
                _ => continue,
            };
            calls = calls
                .into_iter()
                .flat_map(|given| {
                    values.iter().map(move |v| {
                        let mut given = given.clone();
                        given.push((p.name, v.clone()));
                        given
                    })
                })
                .collect();
        }
        calls
            .into_iter()
            .filter_map(|given| self.call(given).ok())
            .collect()
    }
}

/// An operation with the value of each of its parameters.
#[derive(Clone, Debug)]
pub struct Call {
    entry: &'static Entry,
    args: Args,
}

impl Call {
    /// The operation.
    #[must_use]
    pub fn entry(&self) -> &'static Entry {
        self.entry
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.entry.name
    }

    /// The values of its parameters.
    #[must_use]
    pub fn args(&self) -> &Args {
        &self.args
    }

    /// The same call with `name` set to `value`.
    ///
    /// # Errors
    ///
    /// As [`Entry::call`].
    pub fn with(&self, name: &str, value: Value) -> Result<Self, ArgError> {
        let given = self
            .entry
            .params
            .iter()
            .zip(&self.args.values)
            .filter(|(p, _)| p.name != name)
            .map(|(p, v)| (p.name, v.clone()));
        self.entry.call(given.chain([(name, value)]))
    }

    /// Every parameter that enters the key of a stored result, with its value as the key
    /// holds it (`docs/spec/eg-container.md` § 6: a real number as Rust's `{}` writes
    /// it; nodes by their number).
    #[must_use]
    pub fn parameters(&self) -> Vec<(&'static str, String)> {
        self.entry
            .params
            .iter()
            .zip(&self.args.values)
            .filter(|(p, v)| !matches!(&p.key, Key::Unless(at) if at == *v))
            .filter_map(|(p, v)| {
                let text = match v {
                    Value::Unset => return None,
                    Value::Bool(b) => b.to_string(),
                    Value::Count(x) | Value::Node(x) => x.to_string(),
                    Value::Real(x) => x.to_string(),
                    Value::Nodes(v) => v.len().to_string(),
                    Value::Choice(c) => (*c).to_owned(),
                };
                Some((p.name, text))
            })
            .collect()
    }

    /// Its result on a graph of `shape`.
    #[must_use]
    pub fn result(&self, shape: Shape) -> Schema {
        (self.entry.result)(&self.args, shape)
    }

    /// What it reads of a graph that is `directed` or not; the reason it cannot run on
    /// one.
    ///
    /// # Errors
    ///
    /// The reason.
    pub fn needs(&self, directed: bool) -> Result<Needs, &'static str> {
        (self.entry.needs)(&self.args, directed)
    }

    /// Its counted work on a graph of `counts`.
    #[must_use]
    pub fn work(&self, counts: &Counts) -> Work {
        (self.entry.work)(&self.args, counts)
    }

    /// Runs its kernel on `lanes`, as [`Kernel::run`].
    ///
    /// # Errors
    ///
    /// The kernel's.
    pub fn run<S: Lists>(
        &self,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        S::run(self.entry.kernel, &self.args, lanes, memory)
    }
}

/// The values of `atomics`, in a column of the budget.
pub(crate) fn settled(
    atomics: &NodeArray<std::sync::atomic::AtomicU32>,
    memory: &Memory,
) -> Result<NodeArray<u32>, Error> {
    Ok(NodeArray::try_from_fn(
        memory,
        "result column",
        atomics.len(),
        |i| atomics[i].load(std::sync::atomic::Ordering::Relaxed),
    )?)
}
