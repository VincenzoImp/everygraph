// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The engine: whole-graph operations by name, and the planner that decides how each
//! runs. It sits above the crates of algorithms (`everygraph-kernels` and
//! `everygraph-community`), and the command line and Python reach every operation
//! through it.
//!
//! What lives here:
//!
//! - The registry (ADR 0032): [`operations`] collects the entries each crate of
//!   algorithms declares beside its kernels (`everygraph_kernels::operation::Entry`), and
//!   [`call`] makes a call of one by name. The engine has no code per operation: it
//!   dispatches, plans and keeps results through the entries.
//! - [`run`]: a call's run on the lists of a graph file, and its result kept in the file.
//! - [`represent`]: the representations a call needs that a file may not hold (the
//!   in-lists, the undirected projection, the raw copy), each declared once with its
//!   counted work, and built under the budget.
//! - [`planner`]: how each call runs within its memory budget (regime, decode tier,
//!   threads, access advice, the representations to build), its estimate, its refusal
//!   with the smallest budget, and the plan documents of `docs/ux-contract.md` § 3. The
//!   cost of each kernel is its entry's counted work. It reads no file and starts no
//!   thread: the caller probes the machine (`everygraph_io::physical_cores`, `storage`,
//!   `ProcMemoryProbe`).
//!
//! The crate builds for wasm32, under the portability lists of the core and the
//! allocation rule (`clippy.toml`), as the kernels do.

// `forbid`: the portability and allocation lists in `clippy.toml` cannot be allowed
// away.
#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::fmt;

use everygraph_kernels::operation::{ArgError, Call, ColumnSpec, Entry, Shape, Value};

pub mod planner;
pub mod represent;
pub mod run;

/// Every operation, in the order the help lists them: each crate's `operations()`.
#[must_use]
pub fn operations() -> Vec<&'static Entry> {
    let mut all = everygraph_kernels::operations();
    all.extend(everygraph_community::operations());
    all
}

/// The operation named `name`.
#[must_use]
pub fn operation(name: &str) -> Option<&'static Entry> {
    operations().into_iter().find(|e| e.name == name)
}

/// Why a call could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallError {
    /// No operation has this name.
    Operation(String),
    /// Its parameters were not taken.
    Args(ArgError),
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Operation(name) => write!(f, "no operation {name}"),
            Self::Args(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for CallError {}

/// A call of the operation `name` with the parameters `given` by name, the others at
/// their defaults.
///
/// # Errors
///
/// [`CallError`] for a name no operation has, or parameters its entry does not take.
pub fn call<'n>(
    name: &str,
    given: impl IntoIterator<Item = (&'n str, Value)>,
) -> Result<Call, CallError> {
    let entry = operation(name).ok_or_else(|| CallError::Operation(name.to_owned()))?;
    entry.call(given).map_err(CallError::Args)
}

/// One operation as the interfaces list it: its entry (name, version, doc line,
/// parameters with their defaults and doc lines, capability sheet) and its result
/// columns on an undirected graph and on a directed one with in-lists, for a call at its
/// defaults.
#[derive(Clone, Debug)]
pub struct Listed {
    /// The entry.
    pub entry: &'static Entry,
    /// The columns of its result on an undirected graph.
    pub undirected: Vec<ColumnSpec>,
    /// The columns of its result on a directed graph whose file holds its in-lists.
    pub directed: Vec<ColumnSpec>,
}

/// Every operation, as the command line and Python derive their forms from it.
#[must_use]
pub fn listing() -> Vec<Listed> {
    list(operations())
}

/// `entries`, as [`listing`] lists them.
#[must_use]
pub fn list(entries: Vec<&'static Entry>) -> Vec<Listed> {
    entries
        .into_iter()
        .map(|entry| {
            // A parameter without a default takes any value of its type: the columns do
            // not depend on it.
            let given = entry
                .params
                .iter()
                .filter(|p| p.default.is_none())
                .map(|p| (p.name, placeholder(p.ty)));
            let columns = |directed| match entry.call(given.clone()) {
                Ok(call) => {
                    call.result(Shape {
                        directed,
                        in_lists: directed,
                    })
                    .columns
                }
                Err(_) => Vec::new(),
            };
            Listed {
                entry,
                undirected: columns(false),
                directed: columns(true),
            }
        })
        .collect()
}

/// A value of type `ty`.
fn placeholder(ty: everygraph_kernels::operation::Type) -> Value {
    use everygraph_kernels::operation::Type;
    match ty {
        Type::Bool => Value::Bool(false),
        Type::Count => Value::Count(0),
        Type::Real => Value::Real(0.0),
        Type::Node => Value::Node(0),
        Type::Nodes => Value::Nodes(Vec::new()),
        Type::Choice(choices) => Value::Choice(choices.first().copied().unwrap_or("")),
    }
}
