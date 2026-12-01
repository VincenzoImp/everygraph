// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `bfs` operation (ADR 0032).

use everygraph_core::Memory;

use super::{Bfs, UNREACHED, bfs};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, InLists,
    Kernel, Key, Lanes, Needs, Output, Param, REGIMES, Schema, Shape, Sheet, Stability, Type,
    Value, Work, settled,
};

const DIRECTIONS: &[&str] = &["out", "in", "both"];

static PARAMS: [Param; 3] = [
    Param {
        name: "source",
        ty: Type::Node,
        default: None,
        doc: "the node to search from",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "max_hops",
        ty: Type::Count,
        default: Some(Value::Unset),
        doc: "stop at this distance",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "direction",
        ty: Type::Choice(DIRECTIONS),
        default: Some(Value::Choice("out")),
        doc: "the edges followed on a directed graph",
        key: Key::Unless(Value::Choice("out")),
        lighter: None,
    },
];

/// Hops from one node.
pub(crate) static ENTRY: Entry = Entry {
    name: "bfs",
    version: 1,
    doc: "hops from a node to every node",
    params: &PARAMS,
    sheet: Sheet {
        class: Class::ChoiceBearing,
        exact: true,
        deterministic: true,
        order_free: false,
        regimes: REGIMES,
        stability: Stability::Stable,
        exempt: false,
    },
    result,
    needs,
    work,
    kernel: &Search,
};

fn result(_: &Args, _: Shape) -> Schema {
    let column = |name| ColumnSpec {
        name,
        ty: ColumnType::U32,
    };
    Schema {
        columns: vec![column("distance"), column("parent")],
        // One table per source (`docs/api-sketch.md` § 2.8).
        stored: false,
    }
}

/// A search along the out-lists steps bottom-up along the in-lists when the file holds
/// them; one along the in-lists needs them; one in both directions follows the
/// projection. A search of the whole graph reads a raw copy the session holds.
fn needs(args: &Args, _: bool) -> Result<Needs, &'static str> {
    let raw = args.maybe_count("max_hops").is_none();
    Ok(match args.choice("direction") {
        "in" => Needs {
            in_lists: InLists::Needs,
            raw,
            ..Needs::OUT
        },
        "both" => Needs {
            projection: true,
            raw,
            ..Needs::OUT
        },
        _ => Needs {
            in_lists: InLists::Helps,
            raw,
            ..Needs::OUT
        },
    })
}

/// Distances and parents (8), the next and the bottom-up set; the frontier of the
/// largest level `m` with its move (8 m) and the counts of `l` levels with their move
/// (24 l, a vector that doubles): `m + l <= n + 1`, so 24 (n + 1) at most, with the least
/// of a list on a small graph. The two result columns (8) come beside the state when the
/// frontiers are gone. A bottom-up step's later pieces of a list are read by a second
/// reader (`Plan::scan_until`).
fn work(_: &Args, c: &Counts) -> Work {
    let bottom_up = !c.directed || c.in_lists;
    let sets = if bottom_up { 2 } else { 1 };
    Work {
        holders: vec![Holder {
            name: "distances, parents and frontiers",
            per_node: 32,
            per_entry: 0,
            fixed: sets * c.node_set() + 24 + Counts::SMALLEST_LIST,
            bound: Bound::Upper,
            purposes: &[],
        }],
        access: Access::Mixed,
        readers: if bottom_up { 2 } else { 1 },
        output: 0,
        passes: None,
        step: ("search from the source", "a level at a time".to_owned()),
    }
}

struct Search;

impl Kernel for Search {
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let (out, inn) = (lanes.out, lanes.inn);
        let (lists, back) = match (args.choice("direction"), inn) {
            _ if !lanes.directed => (out, Some(out)),
            ("in", Some(inn)) => (inn, Some(out)),
            (_, back) => (out, back),
        };
        let p = Bfs {
            max_hops: args.maybe_count("max_hops"),
            parents: true,
        };
        let hops = bfs(lists, back, args.node("source"), &p, memory)?;
        let mut columns = vec![(
            "distance",
            Column::U32 {
                values: settled(&hops.distance, memory)?,
                null: Some(UNREACHED),
                nodes: false,
            },
        )];
        if let Some(parent) = &hops.parent {
            columns.push((
                "parent",
                Column::U32 {
                    values: settled(parent, memory)?,
                    null: Some(UNREACHED),
                    nodes: true,
                },
            ));
        }
        Ok(Output {
            columns,
            iterations: None,
            converged: None,
        })
    }
}
