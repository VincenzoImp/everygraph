// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `pagerank` operation (ADR 0032).

use everygraph_core::{Memory, SegVec};

use super::{Graph, PageRank, pagerank, strength};
use crate::edge_map::{Error, Source, one_segment};
use crate::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, InLists,
    Kernel, Key, Lanes, Needs, Output, Param, REGIMES, Schema, Shape, Sheet, Stability, Type,
    Value, Work,
};

const PRECISIONS: &[&str] = &["full", "low"];
const WEIGHTS: &[&str] = &["pairs", "edges"];

static PARAMS: [Param; 6] = [
    Param {
        name: "damping",
        ty: Type::Real,
        default: Some(Value::Real(0.85)),
        doc: "the probability of following an edge",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "max_iter",
        ty: Type::Count,
        default: Some(Value::Count(100)),
        doc: "iterations at most",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "personalize",
        ty: Type::Nodes,
        default: Some(Value::Unset),
        doc: "restart at these nodes only; such a result is not kept in the file",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "precision",
        ty: Type::Choice(PRECISIONS),
        default: Some(Value::Choice("full")),
        doc: "64-bit or 32-bit state",
        key: Key::Always,
        lighter: Some((
            Value::Choice("low"),
            "32-bit state: about half the memory, slightly less exact",
        )),
    },
    Param {
        name: "tol",
        ty: Type::Real,
        default: Some(Value::Real(1e-6)),
        doc: "stop when the sum of changes is below it",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "weight",
        ty: Type::Choice(WEIGHTS),
        default: Some(Value::Choice("pairs")),
        doc: "what a connected pair counts: 1, or its number of edges",
        key: Key::Unless(Value::Choice("pairs")),
        lighter: None,
    },
];

/// `PageRank`.
pub(crate) static ENTRY: Entry = Entry {
    name: "pagerank",
    version: 1,
    doc: "the PageRank of each node",
    params: &PARAMS,
    sheet: Sheet {
        class: Class::OrderSensitive,
        exact: true,
        deterministic: true,
        order_free: true,
        regimes: REGIMES,
        stability: Stability::Stable,
        exempt: false,
    },
    result,
    needs,
    work,
    kernel: &Ranks,
};

fn low(args: &Args) -> bool {
    args.choice("precision") == "low"
}

fn edges(args: &Args) -> bool {
    args.choice("weight") == "edges"
}

fn result(args: &Args, _: Shape) -> Schema {
    let ty = if low(args) {
        ColumnType::F32
    } else {
        ColumnType::F64
    };
    Schema {
        columns: vec![ColumnSpec {
            name: "pagerank",
            ty,
        }],
        stored: args.nodes("personalize").is_none(),
    }
}

/// A directed graph's ranks pull along its in-lists.
fn needs(args: &Args, _: bool) -> Result<Needs, &'static str> {
    Ok(Needs {
        in_lists: InLists::Needs,
        weights: edges(args),
        ..Needs::OUT
    })
}

/// Strengths (f64), the set of nodes with a kept loop of an undirected graph and a
/// personalized run's seeds, and three rank arrays (`pagerank::pagerank`); the result is one of them. Counted edges are
/// one f64 per entry of each list it reads, when some pair repeats.
fn work(args: &Args, c: &Counts) -> Work {
    let f = if low(args) { 4 } else { 8 };
    let max_iter = args.count("max_iter");
    let personal = args.nodes("personalize").is_some();
    let mut holders = vec![
        Holder {
            name: "strengths",
            per_node: 8,
            per_entry: 0,
            fixed: 0,
            bound: Bound::Exact,
            purposes: &["strengths"],
        },
        Holder {
            name: "ranks",
            per_node: 3 * f,
            per_entry: 0,
            fixed: 0,
            bound: Bound::Exact,
            purposes: &["pagerank", "pagerank next", "pagerank contributions"],
        },
        Holder {
            name: "node sets",
            per_node: 0,
            per_entry: 0,
            fixed: (u64::from(!c.directed) + u64::from(personal)) * c.node_set(),
            bound: Bound::Exact,
            purposes: &["node set"],
        },
    ];
    if edges(args) && c.repeats {
        holders.push(Holder {
            name: "pair weights",
            per_node: 0,
            per_entry: 8 * (1 + u64::from(c.in_lists)),
            fixed: 0,
            bound: Bound::Exact,
            purposes: &["pair weights"],
        });
    }
    // An iteration reads the lists once; one may be enough when it may stop early. The
    // strengths read them unless the graph is directed and counts pairs (its degrees come
    // from the index), and an undirected graph that counts edges reads them once more
    // for its loops (`pagerank::pagerank`).
    let undirected = u64::from(!c.directed);
    let counted = u64::from(edges(args));
    let tol = args.real("tol");
    let first = if tol > 0.0 { 1 } else { u64::from(max_iter) };
    let all = u64::from(max_iter) + (counted | undirected) + counted * undirected;
    let rounds = if tol > 0.0 {
        format!("{max_iter} iterations at most")
    } else {
        format!("{max_iter} iterations")
    };
    Work {
        holders,
        access: Access::Scan,
        readers: 1,
        output: f * u64::from(c.nodes),
        passes: Some((first + undirected, all)),
        step: ("compute ranks", rounds),
    }
}

struct Ranks;

impl Kernel for Ranks {
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let params = PageRank {
            damping: args.real("damping"),
            tol: args.real("tol"),
            max_iter: args.count("max_iter"),
            personalize: args.nodes("personalize"),
        };
        let (pull, pull_weights) = match lanes.inn {
            Some(inn) => (inn, lanes.weights[1]),
            None => (lanes.out, lanes.weights[0]),
        };
        let g = Graph {
            lists: pull,
            weights: one(pull_weights)?,
            directed: lanes.directed,
        };
        let strength = strength(lanes.out, one(lanes.weights[0])?, lanes.directed, memory)?;
        let strength = one_segment(&strength)?;
        let (column, iterations, change) = if low(args) {
            let r = pagerank::<_, f32>(&g, strength, &params, memory)?;
            (Column::F32(r.values), r.iterations, r.change)
        } else {
            let r = pagerank::<_, f64>(&g, strength, &params, memory)?;
            (Column::F64(r.values), r.iterations, r.change)
        };
        Ok(Output {
            iterations: Some(iterations),
            converged: Some(change < params.tol),
            ..Output::column("pagerank", column)
        })
    }
}

/// The values of `weights` in one slice.
fn one(weights: Option<&SegVec<f64>>) -> Result<Option<&[f64]>, Error> {
    weights.map(one_segment).transpose()
}
