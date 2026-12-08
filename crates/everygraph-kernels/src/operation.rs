// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The declaration of a whole-graph operation (ADR 0032): one [`Entry`] beside each
//! kernel, listed by its crate's `operations()`. `everygraph-engine` collects the
//! lists, dispatches and plans through them, and the command line and Python derive
//! their forms from them. One entry declares one algorithm.
//!
//! An entry says:
//!
//! - what the operation is: its name, its version, its [`Category`], its [`Param`]eters
//!   with their types and ranges, and its result columns ([`Schema`]);
//! - what it can do: its capability [`Capabilities`];
//! - what it reads of a graph besides its out-lists ([`Needs`]): a set of
//!   representations ([`Representation`]), each with how it is used ([`Usage`]). The engine builds
//!   what the file lacks;
//! - what it costs ([`Work`]): the bytes each [`Holder`] of its state needs at the least
//!   and can reach, per node, per entry and per worker, whether it works in less, and its
//!   [`Pass`]es over the lists. These are formulas over the graph's counts ([`Counts`]), never machine
//!   constants;
//! - whether its kernel counts before it takes the holders that are not exact, and says
//!   what it counted at a [`Checkpoint`];
//! - how it runs ([`Kernel`]), on any source of the framework.
//!
//! The registry checks a call's values against the parameters' types and ranges before
//! anything plans or runs it ([`Entry::call`]). A kernel reads a value by an [`Arg`],
//! which is checked against the parameters when the crate compiles.
//!
//! The types of a call ([`Call`], [`KernelInput`]) are here too, and those of its result
//! ([`crate::result`]), so that every crate of algorithms declares its operations
//! without depending on the engine.

use std::fmt;
use std::marker::PhantomData;
use std::ops::Range as Span;

use everygraph_core::{InsufficientBudget, Memory, NodeArray};

use crate::edge_map::{
    Compressed, EdgeMap, Error, PART_ENTRIES, Raw, Settings, Source, Traversed as Done, View, WAVE,
};

// ---- Parameters ---------------------------------------------------------------------

/// The value of a parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// No value: an optional parameter left out.
    Unset,
    /// A flag.
    Bool(bool),
    /// A count.
    Count(u32),
    /// A signed 64-bit integer.
    Int(i64),
    /// A real number.
    Real(f64),
    /// A node, by its dense id.
    Node(u32),
    /// Nodes, by their dense ids.
    Nodes(Vec<u32>),
    /// One of the parameter's choices.
    Choice(&'static str),
    /// A name chosen by the caller: an edge property.
    Text(String),
}

/// The type of a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// [`Value::Bool`].
    Bool,
    /// [`Value::Count`].
    Count,
    /// [`Value::Int`].
    Int,
    /// [`Value::Real`].
    Real,
    /// [`Value::Node`].
    Node,
    /// [`Value::Nodes`].
    Nodes,
    /// [`Value::Choice`], one of these.
    Choice(&'static [&'static str]),
    /// [`Value::Text`]: the name of an edge property of the graph, whose values the call
    /// reads as one weight per entry ([`Representation::Property`]).
    Property,
}

/// A value an entry declares: a default, a lighter value, the value a key leaves out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Literal {
    /// [`Value::Unset`].
    Unset,
    /// [`Value::Bool`].
    Bool(bool),
    /// [`Value::Count`].
    Count(u32),
    /// [`Value::Int`].
    Int(i64),
    /// [`Value::Real`].
    Real(f64),
    /// [`Value::Choice`].
    Choice(&'static str),
}

impl From<Literal> for Value {
    fn from(l: Literal) -> Self {
        match l {
            Literal::Unset => Self::Unset,
            Literal::Bool(b) => Self::Bool(b),
            Literal::Count(x) => Self::Count(x),
            Literal::Int(x) => Self::Int(x),
            Literal::Real(x) => Self::Real(x),
            Literal::Choice(c) => Self::Choice(c),
        }
    }
}

/// The values a number parameter takes, both ends included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Range {
    /// Of a [`Type::Count`] or a [`Type::Int`].
    Whole(i64, i64),
    /// Of a [`Type::Real`]; NaN is never in it.
    Real(f64, f64),
}

impl Range {
    /// Every whole number from `least`.
    #[must_use]
    pub const fn at_least(least: i64) -> Self {
        Self::Whole(least, i64::MAX)
    }

    /// Whether `value` is in it. A range has its parameter's type ([`Param::range`]),
    /// and a value of another type is refused before this check; `Unset` has no range.
    fn holds(self, value: &Value) -> bool {
        match (self, value) {
            (Self::Whole(a, b), Value::Count(x)) => (a..=b).contains(&i64::from(*x)),
            (Self::Whole(a, b), Value::Int(x)) => (a..=b).contains(x),
            (Self::Real(a, b), Value::Real(x)) => (a..=b).contains(x),
            _ => true,
        }
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Whole(a, i64::MAX) => write!(f, "at least {a}"),
            Self::Whole(i64::MIN, b) => write!(f, "at most {b}"),
            Self::Whole(a, b) => write!(f, "between {a} and {b}"),
            Self::Real(a, b) if b == f64::INFINITY => write!(f, "at least {a}"),
            Self::Real(a, b) if a == f64::NEG_INFINITY => write!(f, "at most {b}"),
            Self::Real(a, b) => write!(f, "between {a} and {b}"),
        }
    }
}

/// How a parameter enters the key a stored result is found by
/// (`docs/spec/eg-container.md` § 6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    /// Always.
    Always,
    /// Except at this value, the one every earlier version used, so that their keys
    /// stay the same.
    Unless(Literal),
}

/// A parameter of an operation. The constructors give the defaults: in the key always,
/// no lighter value, any value of its type.
#[derive(Clone, Copy, Debug)]
pub struct Param {
    /// The name, as Python spells it (`docs/api-sketch.md` § 3.2).
    pub name: &'static str,
    /// Its type.
    pub ty: Type,
    /// The value when a call gives none; `None`: every call gives it.
    pub default: Option<Literal>,
    /// One line for help and docstrings.
    pub doc: &'static str,
    /// How it enters the key of a stored result.
    pub key: Key,
    /// A value that needs less memory, and what it gives up: a refusal offers it when it
    /// fits (P-15). It is never chosen for the caller (DESIGN D14).
    pub lighter: Option<(Literal, &'static str)>,
    /// The values it takes, when not every value of its type.
    pub range: Option<Range>,
}

impl Param {
    const fn new(
        name: &'static str,
        ty: Type,
        default: Option<Literal>,
        doc: &'static str,
    ) -> Self {
        Self {
            name,
            ty,
            default,
            doc,
            key: Key::Always,
            lighter: None,
            range: None,
        }
    }

    /// A flag, `default` when a call does not give it.
    #[must_use]
    pub const fn flag(name: &'static str, default: bool, doc: &'static str) -> Self {
        Self::new(name, Type::Bool, Some(Literal::Bool(default)), doc)
    }

    /// A count.
    #[must_use]
    pub const fn count(name: &'static str, default: u32, doc: &'static str) -> Self {
        Self::new(name, Type::Count, Some(Literal::Count(default)), doc)
    }

    /// A count that a call may leave unset.
    #[must_use]
    pub const fn maybe_count(name: &'static str, doc: &'static str) -> Self {
        Self::new(name, Type::Count, Some(Literal::Unset), doc)
    }

    /// A signed integer.
    #[must_use]
    pub const fn int(name: &'static str, default: i64, doc: &'static str) -> Self {
        Self::new(name, Type::Int, Some(Literal::Int(default)), doc)
    }

    /// A real number.
    #[must_use]
    pub const fn real(name: &'static str, default: f64, doc: &'static str) -> Self {
        Self::new(name, Type::Real, Some(Literal::Real(default)), doc)
    }

    /// A node that every call gives.
    #[must_use]
    pub const fn node(name: &'static str, doc: &'static str) -> Self {
        Self::new(name, Type::Node, None, doc)
    }

    /// Nodes that a call may leave unset.
    #[must_use]
    pub const fn nodes(name: &'static str, doc: &'static str) -> Self {
        Self::new(name, Type::Nodes, Some(Literal::Unset), doc)
    }

    /// One of `choices`.
    #[must_use]
    pub const fn choice(
        name: &'static str,
        choices: &'static [&'static str],
        default: &'static str,
        doc: &'static str,
    ) -> Self {
        Self::new(
            name,
            Type::Choice(choices),
            Some(Literal::Choice(default)),
            doc,
        )
    }

    /// An edge property, which a call may leave unset: every entry weighs 1.
    #[must_use]
    pub const fn property(name: &'static str, doc: &'static str) -> Self {
        Self::new(name, Type::Property, Some(Literal::Unset), doc)
    }

    /// The same, taking only the values of `range`.
    ///
    /// # Panics
    ///
    /// When `range` is of another type than the parameter, or its default is outside
    /// it: in a static, the crate does not compile.
    ///
    /// ```compile_fail
    /// use everygraph_kernels::operation::{Param, Range};
    /// static P: Param = Param::count("n", 1, "").range(Range::Real(0.0, 1.0));
    /// ```
    ///
    /// ```compile_fail
    /// use everygraph_kernels::operation::{Param, Range};
    /// static P: Param = Param::real("d", 1.5, "").range(Range::Real(0.0, 1.0));
    /// ```
    #[must_use]
    pub const fn range(self, range: Range) -> Self {
        let typed = matches!(
            (self.ty, range),
            (Type::Count | Type::Int, Range::Whole(..)) | (Type::Real, Range::Real(..))
        );
        assert!(typed, "a range of another type than its parameter");
        let inside = match (self.default, range) {
            (Some(Literal::Count(x)), Range::Whole(a, b)) => a <= x as i64 && x as i64 <= b,
            (Some(Literal::Int(x)), Range::Whole(a, b)) => a <= x && x <= b,
            (Some(Literal::Real(x)), Range::Real(a, b)) => a <= x && x <= b,
            _ => true,
        };
        assert!(inside, "a default outside its range");
        Self {
            range: Some(range),
            ..self
        }
    }

    /// The same, left out of the key at `value`.
    #[must_use]
    pub const fn key_unless(self, value: Literal) -> Self {
        Self {
            key: Key::Unless(value),
            ..self
        }
    }

    /// The same, with a `value` that needs less memory and what it gives up.
    #[must_use]
    pub const fn lighter(self, value: Literal, why: &'static str) -> Self {
        Self {
            lighter: Some((value, why)),
            ..self
        }
    }

    /// Whether `value` is of its type, and one of its choices.
    fn takes(&self, value: &Value) -> bool {
        match (self.ty, value) {
            (_, Value::Unset) => self.default == Some(Literal::Unset),
            (Type::Bool, Value::Bool(_))
            | (Type::Count, Value::Count(_))
            | (Type::Int, Value::Int(_))
            | (Type::Real, Value::Real(_))
            | (Type::Node, Value::Node(_))
            | (Type::Nodes, Value::Nodes(_))
            | (Type::Property, Value::Text(_)) => true,
            (Type::Choice(choices), Value::Choice(c)) => choices.contains(c),
            _ => false,
        }
    }
}

/// Why a call's parameters were not taken.
#[derive(Clone, Debug, PartialEq)]
pub enum ArgError {
    /// The operation has no parameter of this name.
    Unknown(String),
    /// The parameter has no default, and the call gave none.
    Missing(&'static str),
    /// The value is not of the parameter's type, or not one of its choices.
    Type(&'static str),
    /// The value is outside the parameter's range.
    Range {
        /// The parameter.
        name: &'static str,
        /// The value given.
        value: Value,
        /// Its range.
        range: Range,
    },
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "no parameter {name}"),
            Self::Missing(name) => write!(f, "{name} is required"),
            Self::Type(name) => write!(f, "{name} has a value of another type"),
            Self::Range { name, value, range } => {
                let value = match value {
                    Value::Count(x) => x.to_string(),
                    Value::Int(x) => x.to_string(),
                    Value::Real(x) => x.to_string(),
                    other => format!("{other:?}"),
                };
                write!(f, "{name} must be {range}, not {value}")
            }
        }
    }
}

impl std::error::Error for ArgError {}

/// What a kernel reads a parameter as ([`Arg`]).
pub trait Kind {
    /// The type and the default the parameter must have.
    const WANTS: Wants;
    /// What the kernel gets.
    type Out<'a>;
    /// The value `value` of a parameter that [`WANTS`](Self::WANTS) says, as the kernel
    /// gets it; `None` for a value of another type, which [`Entry::call`] never keeps.
    fn read(value: &Value) -> Option<Self::Out<'_>>;
}

/// The parameter a [`Kind`] reads: its type, and whether a call may leave it unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wants {
    ty: Type,
    unset: bool,
}

/// The kinds of [`Arg`].
pub mod kind {
    use super::{Kind, Type, Value, Wants};

    macro_rules! kind {
        ($(#[$doc:meta])* $name:ident, $ty:expr, $unset:expr, $out:ty, |$v:ident| $read:expr) => {
            $(#[$doc])*
            #[derive(Clone, Copy, Debug)]
            pub struct $name;

            impl Kind for $name {
                const WANTS: Wants = Wants { ty: $ty, unset: $unset };
                type Out<'a> = $out;
                fn read($v: &Value) -> Option<Self::Out<'_>> {
                    $read
                }
            }
        };
    }

    kind!(
        /// A flag.
        Flag,
        Type::Bool,
        false,
        bool,
        |v| if let Value::Bool(b) = v {
            Some(*b)
        } else {
            None
        }
    );
    kind!(
        /// A count that every call has.
        Count,
        Type::Count,
        false,
        u32,
        |v| if let Value::Count(x) = v {
            Some(*x)
        } else {
            None
        }
    );
    kind!(
        /// A count that a call may leave unset.
        MaybeCount,
        Type::Count,
        true,
        Option<u32>,
        |v| match v {
            Value::Count(x) => Some(Some(*x)),
            Value::Unset => Some(None),
            _ => None,
        }
    );
    kind!(
        /// A signed integer.
        Int,
        Type::Int,
        false,
        i64,
        |v| if let Value::Int(x) = v {
            Some(*x)
        } else {
            None
        }
    );
    kind!(
        /// A real number.
        Real,
        Type::Real,
        false,
        f64,
        |v| if let Value::Real(x) = v {
            Some(*x)
        } else {
            None
        }
    );
    kind!(
        /// A node that every call gives.
        Node,
        Type::Node,
        false,
        u32,
        |v| if let Value::Node(x) = v {
            Some(*x)
        } else {
            None
        }
    );
    kind!(
        /// Nodes that a call may leave unset.
        Nodes,
        Type::Nodes,
        true,
        Option<&'a [u32]>,
        |v| match v {
            Value::Nodes(x) => Some(Some(x.as_slice())),
            Value::Unset => Some(None),
            _ => None,
        }
    );
    kind!(
        /// One of the choices.
        Choice,
        Type::Choice(&[]),
        false,
        &'static str,
        |v| if let Value::Choice(c) = v {
            Some(*c)
        } else {
            None
        }
    );
    kind!(
        /// An edge property that a call may leave unset.
        Property,
        Type::Property,
        true,
        Option<&'a str>,
        |v| match v {
            Value::Text(x) => Some(Some(x.as_str())),
            Value::Unset => Some(None),
            _ => None,
        }
    );
}

/// A parameter of an entry as its kernel reads it: its place in the entry's list. It is
/// made in a constant, so that a name the list does not have, or a parameter of another
/// type, fails to compile:
///
/// ```
/// use everygraph_kernels::operation::{Arg, Param, kind};
/// static PARAMS: [Param; 1] = [Param::real("damping", 0.85, "")];
/// const DAMPING: Arg<kind::Real> = Arg::new(&PARAMS, "damping");
/// ```
///
/// ```compile_fail
/// use everygraph_kernels::operation::{Arg, Param, kind};
/// static PARAMS: [Param; 1] = [Param::real("damping", 0.85, "")];
/// const DAMPING: Arg<kind::Real> = Arg::new(&PARAMS, "dampnig");
/// ```
///
/// ```compile_fail
/// use everygraph_kernels::operation::{Arg, Param, kind};
/// static PARAMS: [Param; 1] = [Param::real("damping", 0.85, "")];
/// const DAMPING: Arg<kind::Count> = Arg::new(&PARAMS, "damping");
/// ```
#[derive(Debug)]
pub struct Arg<K> {
    index: usize,
    kind: PhantomData<K>,
}

impl<K> Clone for Arg<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K> Copy for Arg<K> {}

impl<K: Kind> Arg<K> {
    /// The parameter `name` of `params`.
    ///
    /// # Panics
    ///
    /// When `params` has no parameter `name` that `K` reads: in a constant, the crate
    /// does not compile.
    #[must_use]
    pub const fn new(params: &[Param], name: &str) -> Self {
        let mut i = 0;
        while i < params.len() {
            if same(params[i].name, name) {
                assert!(wants(K::WANTS, &params[i]), "a parameter of another type");
                return Self {
                    index: i,
                    kind: PhantomData,
                };
            }
            i += 1;
        }
        panic!("no parameter of this name")
    }
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `p` is a parameter that `w` reads.
const fn wants(w: Wants, p: &Param) -> bool {
    let unset = matches!(p.default, Some(Literal::Unset));
    let ty = matches!(
        (w.ty, p.ty),
        (Type::Bool, Type::Bool)
            | (Type::Count, Type::Count)
            | (Type::Int, Type::Int)
            | (Type::Real, Type::Real)
            | (Type::Node, Type::Node)
            | (Type::Nodes, Type::Nodes)
            | (Type::Choice(_), Type::Choice(_))
            | (Type::Property, Type::Property)
    );
    ty && unset == w.unset
}

/// The parameters of a call, each with its value, in the order of the entry's list.
#[derive(Clone, Debug)]
pub struct Args {
    params: &'static [Param],
    values: Vec<Value>,
}

impl Args {
    /// The value of `arg`.
    ///
    /// # Panics
    ///
    /// If `arg` is of another entry's list: its value may be of another type.
    #[must_use]
    pub fn get<K: Kind>(&self, arg: Arg<K>) -> K::Out<'_> {
        K::read(&self.values[arg.index]).expect("an argument of this entry")
    }

    /// The value of the parameter `name`, if the entry has one.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&Value> {
        let i = self.params.iter().position(|p| p.name == name)?;
        Some(&self.values[i])
    }

    /// Each parameter with its value.
    pub fn iter(&self) -> impl Iterator<Item = (&'static Param, &Value)> {
        self.params.iter().zip(&self.values)
    }
}

// ---- What an operation is and can do ---------------------------------------------------

/// What an operation computes, by which help and the reference documentation group it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// How central each node is.
    Centrality,
    /// Groups of nodes denser inside than between.
    Community,
    /// Distances and paths.
    Paths,
    /// The structure of the graph: degrees, components, cores.
    Structure,
}

/// How far an operation has passed the quality gates of CLAUDE.md § 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    /// Not all of them yet.
    Experimental,
    /// All of them. Its memory has a bound: every holder of its state has a `most`.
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

/// The flag parameter by which a call gives up the same bits for speed: a call that sets
/// it to false is not deterministic ([`Call::deterministic`]).
pub const DETERMINISTIC: &str = "deterministic";

/// What an operation can do, whatever its parameters.
#[derive(Clone, Copy, Debug)]
pub struct Capabilities {
    /// The same bits at any thread count, chunking and source (DESIGN D14), for every
    /// call that does not set its flag [`DETERMINISTIC`] to false.
    pub deterministic: bool,
    /// The regimes it runs in.
    pub regimes: &'static [Regime],
    /// Its tier.
    pub stability: Stability,
}

impl Capabilities {
    /// Deterministic, in every regime, and stable.
    pub const STABLE: Self = Self {
        deterministic: true,
        regimes: REGIMES,
        stability: Stability::Stable,
    };

    /// Deterministic, in every regime, and experimental: where an operation lands.
    pub const EXPERIMENTAL: Self = Self {
        stability: Stability::Experimental,
        ..Self::STABLE
    };
}

// ---- What an operation reads ------------------------------------------------------------

/// A representation of a graph that a call reads besides its out-lists. The engine
/// provides it from the file, from what the session keeps, or by building it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Representation {
    /// A raw copy of the out-lists, decoded into the budget (ADR 0004).
    Raw,
    /// The in-lists of a directed graph.
    InLists,
    /// The undirected projection of a directed graph, in place of both lists: the
    /// kernel reads it as the lists of an undirected graph.
    Projection,
    /// Each node's degree in the undirected projection of a directed graph, counted from
    /// both lists without merging them. The engine adds it to the result as the column
    /// [`Representation::DEGREE`].
    Degrees,
    /// The events of each entry, when a pair repeats: [`KernelInput::weights`].
    Events,
    /// The values of the edge property that the call's [`Type::Property`] parameter
    /// names: [`KernelInput::weights`].
    Property,
}

impl Representation {
    /// Every representation.
    pub const ALL: [Self; 6] = [
        Self::Raw,
        Self::InLists,
        Self::Projection,
        Self::Degrees,
        Self::Events,
        Self::Property,
    ];

    /// The column of [`Representation::Degrees`] (`docs/spec/graph-semantics.md` § 9:
    /// `degree` of a directed graph).
    pub const DEGREE: &'static str = "degree";
}

/// How a call uses a representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// It never reads it.
    Never,
    /// It reads it when the file or the session has it, and gives the same result
    /// without.
    Helps,
    /// It reads it when the file has it, and gives more with it.
    Reads,
    /// It reads it; the engine provides it.
    Needs,
}

/// Why a call cannot run on a graph, and the way forward its entry declares: the same
/// call with `instead` set, which runs (`docs/ux-contract.md` T-5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unsupported {
    /// Why, as a clause.
    pub reason: &'static str,
    /// The parameters, or the flag, to set instead, by name.
    pub instead: &'static [(&'static str, Literal)],
    /// What the call with them gives.
    pub gives: &'static str,
}

/// What a call reads of a graph besides its out-lists: how it uses each [`Representation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Needs([Usage; Representation::ALL.len()]);

impl Needs {
    /// The out-lists alone.
    pub const OUT: Self = Self([Usage::Never; Representation::ALL.len()]);

    /// The same, using `rep` as `how` says.
    #[must_use]
    pub const fn with(self, rep: Representation, how: Usage) -> Self {
        let mut uses = self.0;
        uses[rep as usize] = how;
        Self(uses)
    }

    /// How it uses `rep`.
    #[must_use]
    pub const fn get(&self, rep: Representation) -> Usage {
        self.0[rep as usize]
    }

    /// Whether it reads `rep` at all.
    #[must_use]
    pub const fn reads(&self, rep: Representation) -> bool {
        !matches!(self.get(rep), Usage::Never)
    }

    /// Whether a run on a directed graph reads its in-lists, or the projection made with
    /// them, when the graph has them.
    #[must_use]
    pub fn reads_in(&self) -> bool {
        self.reads(Representation::Projection)
            || matches!(
                self.get(Representation::InLists),
                Usage::Reads | Usage::Needs
            )
    }

    /// Whether a run on a directed graph cannot do without its in-lists.
    #[must_use]
    pub fn requires_in(&self) -> bool {
        self.reads(Representation::Projection) || self.get(Representation::InLists) == Usage::Needs
    }
}

// ---- Its result -----------------------------------------------------------------------

pub use crate::result::{
    Column, ColumnSpec, Domain, Fact, FactSpec, FactType, Output, ResultColumnType, Schema,
};

/// The graph a call's result and needs depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// Whether the graph is directed.
    pub directed: bool,
    /// Whether the run reads its in-lists.
    pub in_lists: bool,
}

/// The result of an entry's calls.
#[derive(Clone, Copy, Debug)]
pub enum Returns {
    /// The same for every call.
    Fixed(Schema),
    /// By the call and the graph.
    Of(fn(&Args, Shape) -> Schema),
}

// ---- What it costs -----------------------------------------------------------------------

/// The counts the counted work is a formula of: what the graph file's index says, and
/// the workers of the run.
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
    /// The threads that run the kernel.
    pub workers: u64,
}

impl Counts {
    /// Bytes of a `NodeSet`: a word per 64 nodes, then levels of marks, each a word per
    /// 64 words of the level below, up to a level of one word (`edge_map::node`).
    #[must_use]
    pub fn node_set(&self) -> u64 {
        let mut words = u64::from(self.nodes).div_ceil(64);
        let mut level = words.div_ceil(64);
        loop {
            words += level;
            if level <= 1 {
                break 8 * words;
            }
            level = level.div_ceil(64);
        }
    }

    /// What `EdgeMap::push_set` holds for the long lists of a round: their list, a node for
    /// each list of more than `PART_ENTRIES` entries; and for one wave, their copy (no
    /// more entries than the longest list, or `WAVE`), and a range and a result per part.
    #[must_use]
    pub fn long_lists(&self) -> u64 {
        let lists = (self.entries / (PART_ENTRIES as u64 + 1)).min(self.nodes.into());
        let entries = u64::from(self.max_degree).max(WAVE as u64);
        let parts = 2 * entries / PART_ENTRIES as u64 + 1;
        let part = size_of::<(usize, Span<usize>)>() + size_of::<Option<(u64, Done)>>();
        4 * lists + 4 * entries + parts * part as u64
    }
}

/// Bytes as a formula of [`Counts`]: per node, per entry of the lists read, per worker,
/// and besides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bytes {
    /// Per node.
    pub per_node: u64,
    /// Per entry of the lists read.
    pub per_entry: u64,
    /// Per worker.
    pub per_worker: u64,
    /// Besides.
    pub fixed: u64,
}

impl Bytes {
    /// None.
    pub const ZERO: Self = Self {
        per_node: 0,
        per_entry: 0,
        per_worker: 0,
        fixed: 0,
    };

    /// `bytes` per node.
    #[must_use]
    pub const fn nodes(bytes: u64) -> Self {
        Self {
            per_node: bytes,
            ..Self::ZERO
        }
    }

    /// `bytes` besides.
    #[must_use]
    pub const fn fixed(bytes: u64) -> Self {
        Self {
            fixed: bytes,
            ..Self::ZERO
        }
    }

    /// The same, and `bytes` per entry.
    #[must_use]
    pub const fn and_entries(self, bytes: u64) -> Self {
        Self {
            per_entry: bytes,
            ..self
        }
    }

    /// The same, and `bytes` per worker.
    #[must_use]
    pub const fn and_workers(self, bytes: u64) -> Self {
        Self {
            per_worker: bytes,
            ..self
        }
    }

    /// The same, and `bytes` besides.
    #[must_use]
    pub const fn and(self, bytes: u64) -> Self {
        Self {
            fixed: bytes,
            ..self
        }
    }

    /// Its value on a graph of `counts`.
    #[must_use]
    pub fn of(&self, counts: &Counts) -> u64 {
        self.per_node
            .saturating_mul(u64::from(counts.nodes))
            .saturating_add(self.per_entry.saturating_mul(counts.entries))
            .saturating_add(self.per_worker.saturating_mul(counts.workers))
            .saturating_add(self.fixed)
    }

    /// Its value on a graph of `counts` as one count times the bytes of each, when it has
    /// one term: per node, per entry or per worker, and nothing besides.
    #[must_use]
    pub fn term(&self, counts: &Counts) -> Option<(u64, u64)> {
        match (self.per_node, self.per_entry, self.per_worker, self.fixed) {
            (b, 0, 0, 0) if b > 0 => Some((u64::from(counts.nodes), b)),
            (0, b, 0, 0) if b > 0 => Some((counts.entries, b)),
            (0, 0, b, 0) if b > 0 => Some((counts.workers, b)),
            _ => None,
        }
    }

    /// The most blocks of `from` bytes or more that these bytes are held in, on a graph of
    /// `counts`: the blocks a page backend rounds (`everygraph_core::Rounding`). An array
    /// sized by the nodes or the entries holds at least a byte per node or entry, so
    /// there are at most `per_node + per_entry` of them; the rest holds at most one
    /// block per `from` bytes, and so do all the bytes.
    #[must_use]
    pub fn blocks(&self, counts: &Counts, from: u64) -> u64 {
        let from = from.max(1);
        let rest = self
            .per_worker
            .saturating_mul(counts.workers)
            .saturating_add(self.fixed);
        let sized = self
            .per_node
            .saturating_add(self.per_entry)
            .saturating_add(rest / from);
        (self.of(counts) / from).min(sized)
    }
}

/// One holder of an operation's state (ADR 0031, step 1): the bytes it needs at the
/// least, the bytes it can reach, and whether it works in less than those. An exact
/// holder needs all it reaches: its `least` is its `most`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holder {
    /// What it holds.
    pub name: &'static str,
    /// The bytes it needs at the least.
    pub least: Bytes,
    /// The bytes it can reach; `None` when no bound is known before the run. A stable
    /// entry has no such holder.
    pub most: Option<Bytes>,
    /// When it works in less than `most` (it spills or shrinks), the most it then writes
    /// to scratch; `None` when it can need all it reaches.
    pub elastic: Option<Bytes>,
    /// The purposes its reservations are made under. An exact holder's bytes are their
    /// peaks (`Budget::report`). The reservations of a holder without a bound are left
    /// out when the others are checked; one that names none leaves the run unchecked: its
    /// state is not counted yet.
    pub purposes: &'static [&'static str],
}

impl Holder {
    /// `bytes`, exactly, reserved under `purposes`.
    #[must_use]
    pub const fn exact(
        name: &'static str,
        bytes: Bytes,
        purposes: &'static [&'static str],
    ) -> Self {
        Self {
            name,
            least: bytes,
            most: Some(bytes),
            elastic: None,
            purposes,
        }
    }

    /// At most `bytes`; at the least none, unless [`at_least`](Self::at_least) says
    /// more.
    #[must_use]
    pub const fn upper(name: &'static str, bytes: Bytes) -> Self {
        Self {
            name,
            least: Bytes::ZERO,
            most: Some(bytes),
            elastic: None,
            purposes: &[],
        }
    }

    /// The same, needing at least `bytes`.
    #[must_use]
    pub const fn at_least(self, bytes: Bytes) -> Self {
        Self {
            least: bytes,
            ..self
        }
    }

    /// At least `least`, at most `most` in memory, and when it has less, at most
    /// `scratch` on disk.
    #[must_use]
    pub const fn elastic(
        name: &'static str,
        least: Bytes,
        most: Bytes,
        scratch: Bytes,
        purposes: &'static [&'static str],
    ) -> Self {
        Self {
            name,
            least,
            most: Some(most),
            elastic: Some(scratch),
            purposes,
        }
    }

    /// No bound, reserved under `purposes`.
    #[must_use]
    pub const fn unknown(name: &'static str, purposes: &'static [&'static str]) -> Self {
        Self {
            name,
            least: Bytes::ZERO,
            most: None,
            elastic: None,
            purposes,
        }
    }

    /// The bytes it needs at the least on a graph of these counts.
    #[must_use]
    pub fn least(&self, counts: &Counts) -> u64 {
        self.least.of(counts)
    }

    /// The bytes it can reach on a graph of these counts, never below its least; `None`
    /// without a bound.
    #[must_use]
    pub fn most(&self, counts: &Counts) -> Option<u64> {
        self.most.map(|m| m.of(counts).max(self.least(counts)))
    }

    /// The most blocks of `from` bytes or more it holds on a graph of these counts
    /// ([`Bytes::blocks`]).
    #[must_use]
    pub fn blocks(&self, counts: &Counts, from: u64) -> u64 {
        let least = self.least.blocks(counts, from);
        self.most
            .map_or(least, |m| m.blocks(counts, from).max(least))
    }

    /// The most it writes to scratch on a graph of these counts.
    #[must_use]
    pub fn scratch(&self, counts: &Counts) -> u64 {
        self.elastic.map_or(0, |s| s.of(counts))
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

/// How many times a pass reads the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Times {
    /// Whole passes: the fewest and the most, a bound for a convergence kernel.
    Between(u64, u64),
    /// As the graph's structure sets, in words for `explain`: a search's levels read
    /// only their frontiers.
    Open(&'static str),
}

impl Times {
    /// Exactly `n` whole passes.
    #[must_use]
    pub const fn exactly(n: u64) -> Self {
        Self::Between(n, n)
    }
}

/// One pass of a kernel over its lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pass {
    /// What it computes.
    pub what: &'static str,
    /// How it reads.
    pub access: Access,
    /// How often.
    pub times: Times,
}

impl Pass {
    /// `what`, by whole scans in node order, `times`.
    #[must_use]
    pub const fn scan(what: &'static str, times: Times) -> Self {
        Self {
            what,
            access: Access::Scan,
            times,
        }
    }

    /// `what`, by frontiers and scans, `times`.
    #[must_use]
    pub const fn mixed(what: &'static str, times: Times) -> Self {
        Self {
            what,
            access: Access::Mixed,
            times,
        }
    }
}

/// The counted work of a call on a graph of given counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    /// What it does, as `explain` writes it: `compute ranks`.
    pub step: &'static str,
    /// The holders of its state.
    pub holders: Vec<Holder>,
    /// The readers each worker holds on each list it reads.
    pub readers: u64,
    /// Its passes over the lists it reads, in order.
    pub passes: Vec<Pass>,
}

impl Work {
    /// The most blocks of `from` bytes or more its holders hold ([`Holder::blocks`]).
    #[must_use]
    pub fn blocks(&self, counts: &Counts, from: u64) -> u64 {
        self.holders.iter().map(|h| h.blocks(counts, from)).sum()
    }

    /// How it reads: by frontiers when one pass does.
    #[must_use]
    pub fn access(&self) -> Access {
        if self.passes.iter().any(|p| p.access == Access::Mixed) {
            Access::Mixed
        } else {
            Access::Scan
        }
    }

    /// All its passes: their sum, or the first that the structure sets.
    #[must_use]
    pub fn times(&self) -> Times {
        self.passes
            .iter()
            .try_fold((0_u64, 0_u64), |(low, high), p| match p.times {
                Times::Between(a, b) => Ok((low.saturating_add(a), high.saturating_add(b))),
                open @ Times::Open(_) => Err(open),
            })
            .map_or_else(|open| open, |(low, high)| Times::Between(low, high))
    }
}

// ---- Its run ------------------------------------------------------------------------------

/// The lists a kernel reads, by plans of one brand: the out-lists, and the in-lists of a
/// directed graph when the call reads them; with one weight per entry of each, when the
/// call reads [`Representation::Events`] or [`Representation::Property`]; the settings the
/// plans were made with; and the checkpoint of the run.
#[derive(Clone, Copy, Debug)]
pub struct KernelInput<'p, 's, 'g, S: Source> {
    /// The out-lists; the lists of an undirected graph.
    pub out: &'p EdgeMap<'s, 'g, S>,
    /// The in-lists of a directed graph.
    pub inn: Option<&'p EdgeMap<'s, 'g, S>>,
    /// Whether the graph is directed.
    pub directed: bool,
    /// The weight of each entry of `out` and of `inn`: its events, or its value of the
    /// edge property the call names.
    pub weights: [Option<&'p NodeArray<f64>>; 2],
    /// How the plans cut and read, for a kernel that makes plans of its own.
    pub settings: Settings,
    /// Where a kernel whose entry declares a checkpoint says what it counted.
    pub checkpoint: &'p dyn Checkpoint,
}

/// The checkpoint of a run (ADR 0031, step 1; `docs/ux-contract.md` P-22): the point
/// where a kernel has counted what its holders will hold, and holds only its exact
/// holders. A kernel whose entry declares one ([`Entry::checkpoint`]) calls
/// [`reached`](Self::reached) there, once, before it reserves a holder that is not exact.
pub trait Checkpoint: Sync + fmt::Debug {
    /// Says what the kernel `counted`. The engine plans the run again with it.
    ///
    /// # Errors
    ///
    /// [`InsufficientBudget`] when the run does not fit its budget with these holders:
    /// the kernel returns it, having reserved nothing more.
    fn reached(&self, counted: Counted<'_>) -> Result<(), InsufficientBudget>;
}

/// What a kernel counted at its [`Checkpoint`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counted<'a> {
    /// The bytes each holder named here holds from here on.
    pub holders: &'a [(&'static str, u64)],
    /// The lists it counted, which its entry names ([`Entry::checkpoint`]): a refusal
    /// there says them as the reason for what the run needs.
    pub lists: ListCounts,
}

/// Lists a kernel counted: of how many nodes, holding how many entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListCounts {
    /// The nodes whose lists they are.
    pub nodes: u64,
    /// The entries the lists hold.
    pub entries: u64,
}

/// The checkpoint of a run that nothing plans: every count passes.
#[derive(Clone, Copy, Debug)]
pub struct Unplanned;

impl Checkpoint for Unplanned {
    fn reached(&self, _: Counted<'_>) -> Result<(), InsufficientBudget> {
        Ok(())
    }
}

impl<'p, 's, 'g, S: Source> KernelInput<'p, 's, 'g, S> {
    /// The out-lists `out` of a graph that is `directed` or not, alone, made with the
    /// default settings.
    #[must_use]
    pub fn out(out: &'p EdgeMap<'s, 'g, S>, directed: bool) -> Self {
        Self {
            out,
            inn: None,
            directed,
            weights: [None; 2],
            settings: Settings::default(),
            checkpoint: &Unplanned,
        }
    }

    /// The same, with `weights`.
    #[must_use]
    pub fn weighted(self, weights: [Option<&'p NodeArray<f64>>; 2]) -> Self {
        Self { weights, ..self }
    }

    /// The same, made with `settings`.
    #[must_use]
    pub fn with_settings(self, settings: Settings) -> Self {
        Self { settings, ..self }
    }

    /// The same, in a run whose checkpoint is `checkpoint`.
    #[must_use]
    pub fn with_checkpoint(self, checkpoint: &'p dyn Checkpoint) -> Self {
        Self { checkpoint, ..self }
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
        lanes: &KernelInput<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

/// A [`Kernel`] for each source the engine reads, so that an entry holds its kernel as a
/// value. Every kernel has it.
pub trait KernelRunner: Sync {
    /// [`Kernel::run`] on raw arrays.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn raw(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Raw<'_>>,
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
        lanes: &KernelInput<'_, '_, '_, Compressed<'_>>,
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
        lanes: &KernelInput<'_, '_, '_, View<'_, Raw<'_>>>,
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
        lanes: &KernelInput<'_, '_, '_, View<'_, Compressed<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl<K: Kernel> KernelRunner for K {
    fn raw(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Raw<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Compressed<'_>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn raw_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Raw<'_>>>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        self.run(args, lanes, memory)
    }

    fn compressed_view(
        &self,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, View<'_, Compressed<'_>>>,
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

/// A source an entry's kernel runs on: one of the methods of [`KernelRunner`].
pub trait KernelSource: Source + Sized + sealed::Sealed {
    /// `kernel` on `lanes`.
    ///
    /// # Errors
    ///
    /// The kernel's.
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error>;
}

impl sealed::Sealed for Raw<'_> {}
impl sealed::Sealed for Compressed<'_> {}
impl sealed::Sealed for View<'_, Raw<'_>> {}
impl sealed::Sealed for View<'_, Compressed<'_>> {}

impl KernelSource for Raw<'_> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw(args, lanes, memory)
    }
}

impl KernelSource for Compressed<'_> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed(args, lanes, memory)
    }
}

impl KernelSource for View<'_, Raw<'_>> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.raw_view(args, lanes, memory)
    }
}

impl KernelSource for View<'_, Compressed<'_>> {
    fn run(
        kernel: &dyn KernelRunner,
        args: &Args,
        lanes: &KernelInput<'_, '_, '_, Self>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        kernel.compressed_view(args, lanes, memory)
    }
}

// ---- The entry ------------------------------------------------------------------------------

/// An operation, declared once beside its kernel (ADR 0032). [`Entry::new`] gives the
/// defaults: version 1, no parameter, experimental, the out-lists alone.
#[derive(Clone, Copy)]
pub struct Entry {
    /// The name (`docs/api-sketch.md` § 3.2): `g.NAME()`, `everygraph run NAME`.
    pub name: &'static str,
    /// The flag that selects this entry among the entries of its name, `None` for the
    /// entry a call without it reaches: `components(strong=True)` is the entry of strong
    /// components. The flag enters the key of its results.
    pub flag: Option<&'static str>,
    /// The version of its algorithm: a stored result of another version is not served.
    pub version: u32,
    /// One line for help and docstrings.
    pub doc: &'static str,
    /// What it computes.
    pub category: Category,
    /// Its parameters, in the order a key and a plan list them.
    pub params: &'static [Param],
    /// What it can do.
    pub sheet: Capabilities,
    /// Its result.
    pub returns: Returns,
    /// What it reads of a graph that is directed or not; the reason it cannot run on it.
    pub needs: fn(&Args, bool) -> Result<Needs, Unsupported>,
    /// Its counted work on a graph of these counts.
    pub work: fn(&Args, &Counts) -> Work,
    /// The lists its kernel counts before its [`Checkpoint`], in words for `explain` and
    /// for a refusal there (`the forward lists`); `None` when it has none. Such a kernel
    /// counts first, holding only its exact holders, and says what the others will hold
    /// before it reserves them. A call of such an entry is admitted when its least
    /// memory fits, and decided at the checkpoint.
    pub checkpoint: Option<&'static str>,
    /// Its [`Type::Nodes`] parameter that selects the rows of its result: the rows of
    /// those nodes, in that order. It does not change what the kernel computes, so it
    /// is not in the key of a stored result.
    pub rows: Option<&'static str>,
    /// Its kernel.
    pub kernel: &'static dyn KernelRunner,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("name", &self.name)
            .field("flag", &self.flag)
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl Entry {
    /// The operation `name` of `category`, described by `doc`, whose calls return what
    /// `returns` says, counted by `work` and run by `kernel`.
    #[must_use]
    pub const fn new(
        name: &'static str,
        category: Category,
        doc: &'static str,
        returns: Returns,
        work: fn(&Args, &Counts) -> Work,
        kernel: &'static dyn KernelRunner,
    ) -> Self {
        Self {
            name,
            flag: None,
            version: 1,
            doc,
            category,
            params: &[],
            sheet: Capabilities::EXPERIMENTAL,
            returns,
            needs: |_, _| Ok(Needs::OUT),
            work,
            checkpoint: None,
            rows: None,
            kernel,
        }
    }

    /// The same, with `params`.
    #[must_use]
    pub const fn params(self, params: &'static [Param]) -> Self {
        Self { params, ..self }
    }

    /// The same, with `sheet`.
    #[must_use]
    pub const fn sheet(self, sheet: Capabilities) -> Self {
        Self { sheet, ..self }
    }

    /// The same, selected by `flag` among the entries of its name.
    #[must_use]
    pub const fn flag(self, flag: &'static str) -> Self {
        Self {
            flag: Some(flag),
            ..self
        }
    }

    /// The same, reading what `needs` says.
    #[must_use]
    pub const fn needs(self, needs: fn(&Args, bool) -> Result<Needs, Unsupported>) -> Self {
        Self { needs, ..self }
    }

    /// The same, whose result's rows its parameter `param`, of [`Type::Nodes`],
    /// selects.
    ///
    /// # Panics
    ///
    /// When it has no such parameter: in a static, the crate does not compile.
    #[must_use]
    pub const fn rows(self, param: &'static str) -> Self {
        let mut i = 0;
        while i < self.params.len() {
            let p = &self.params[i];
            if same(p.name, param) && matches!(p.ty, Type::Nodes) {
                return Self {
                    rows: Some(param),
                    ..self
                };
            }
            i += 1;
        }
        panic!("the rows of a parameter it does not have");
    }

    /// The same, whose kernel has a [`Checkpoint`] and counts the lists `counts` before
    /// it.
    #[must_use]
    pub const fn checkpoint(self, counts: &'static str) -> Self {
        Self {
            checkpoint: Some(counts),
            ..self
        }
    }

    /// A call of this operation with the values `given` by name, the others at their
    /// defaults: each value of its parameter's type, and one of its choices or in its
    /// range.
    ///
    /// # Errors
    ///
    /// [`ArgError`] for a name it does not have, a value of another type or choice or
    /// outside its range, or a parameter without a default that is not given.
    pub fn call<'n>(
        &'static self,
        given: impl IntoIterator<Item = (&'n str, Value)>,
    ) -> Result<Call, ArgError> {
        let mut values: Vec<Option<Value>> = self
            .params
            .iter()
            .map(|p| p.default.map(Value::from))
            .collect();
        for (name, value) in given {
            let i = self
                .params
                .iter()
                .position(|p| p.name == name)
                .ok_or_else(|| ArgError::Unknown(name.to_owned()))?;
            let p = &self.params[i];
            if !p.takes(&value) {
                return Err(ArgError::Type(p.name));
            }
            if let Some(range) = p.range.filter(|r| !r.holds(&value)) {
                return Err(ArgError::Range {
                    name: p.name,
                    value,
                    range,
                });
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

/// An operation with the value of each of its parameters, each checked.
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
            .args
            .iter()
            .filter(|(p, _)| p.name != name)
            .map(|(p, v)| (p.name, v.clone()));
        self.entry.call(given.chain([(name, value)]))
    }

    /// Every parameter that enters the key of a stored result, with its value as the key
    /// holds it (`docs/spec/eg-container.md` § 6): the entry's flag first, then its
    /// parameters but the one that selects its rows ([`Entry::rows`]); a real number as
    /// Rust's `{}` writes it, a node by its number, nodes by their count and their
    /// digest.
    #[must_use]
    pub fn parameters(&self) -> Vec<(&'static str, String)> {
        let flag = self.entry.flag.map(|f| (f, true.to_string()));
        let params = self
            .args
            .iter()
            .filter(|(p, v)| !matches!(p.key, Key::Unless(at) if Value::from(at) == **v))
            .filter(|(p, _)| self.entry.rows != Some(p.name))
            .filter_map(|(p, v)| {
                let text = match v {
                    Value::Unset => return None,
                    Value::Bool(b) => b.to_string(),
                    Value::Count(x) | Value::Node(x) => x.to_string(),
                    Value::Int(x) => x.to_string(),
                    Value::Real(x) => x.to_string(),
                    Value::Nodes(v) => digest(v),
                    Value::Choice(c) => (*c).to_owned(),
                    Value::Text(t) => t.clone(),
                };
                Some((p.name, text))
            });
        flag.into_iter().chain(params).collect()
    }

    /// Its result on a graph of `shape`.
    #[must_use]
    pub fn result(&self, shape: Shape) -> Schema {
        match self.entry.returns {
            Returns::Fixed(schema) => schema,
            Returns::Of(result) => result(&self.args, shape),
        }
    }

    /// What it reads of a graph that is `directed` or not; the reason it cannot run on
    /// one.
    ///
    /// # Errors
    ///
    /// The reason.
    pub fn needs(&self, directed: bool) -> Result<Needs, Unsupported> {
        (self.entry.needs)(&self.args, directed)
    }

    /// Whether it gives the same bits at any thread count, chunking and source: its
    /// entry does, and it does not set [`DETERMINISTIC`] to false.
    #[must_use]
    pub fn deterministic(&self) -> bool {
        self.entry.sheet.deterministic
            && self.args.value(DETERMINISTIC) != Some(&Value::Bool(false))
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
    pub fn run<S: KernelSource>(
        &self,
        lanes: &KernelInput<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        S::run(self.entry.kernel, &self.args, lanes, memory)
    }
}

/// Nodes as a key holds them: their count, and the first 128 bits of the BLAKE3 hash of
/// their ids in order, each 4 bytes little-endian, in hexadecimal.
fn digest(nodes: &[u32]) -> String {
    let mut hasher = blake3::Hasher::new();
    for v in nodes {
        hasher.update(&v.to_le_bytes());
    }
    let hex: String = hasher.finalize().as_bytes()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{} nodes {hex}", nodes.len())
}
