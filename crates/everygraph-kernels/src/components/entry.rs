// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `components` operation (ADR 0032): weak components, and with `strong` the strong
//! components of a directed graph ([`crate::scc`]).

use everygraph_core::Memory;

use super::{WccOptions, number, wcc};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, InLists,
    Kernel, Key, Lanes, Needs, Output, Param, REGIMES, Schema, Shape, Sheet, Stability, Type,
    Value, Work,
};
use crate::scc::scc;

static PARAMS: [Param; 1] = [Param {
    name: "strong",
    ty: Type::Bool,
    default: Some(Value::Bool(false)),
    doc: "strongly connected components, of a directed graph",
    key: Key::Unless(Value::Bool(false)),
    lighter: None,
}];

/// Connected components, numbered by decreasing size.
pub(crate) static ENTRY: Entry = Entry {
    name: "components",
    version: 1,
    doc: "the connected component of each node, numbered from 0 by decreasing size",
    params: &PARAMS,
    sheet: Sheet {
        class: Class::UniqueAnswer,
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
    kernel: &Components,
};

fn result(_: &Args, _: Shape) -> Schema {
    Schema {
        columns: vec![ColumnSpec {
            name: "component",
            ty: ColumnType::U32,
        }],
        stored: true,
    }
}

/// Weak components read the out-lists only; strong ones search both ways.
fn needs(args: &Args, directed: bool) -> Result<Needs, &'static str> {
    if !args.flag("strong") {
        return Ok(Needs::OUT);
    }
    if !directed {
        return Err(
            "an undirected graph has no direction to use: its strong components are its components",
        );
    }
    Ok(Needs {
        in_lists: InLists::Needs,
        ..Needs::OUT
    })
}

fn work(args: &Args, c: &Counts) -> Work {
    let n = u64::from(c.nodes);
    let output = 4 * n;
    if args.flag("strong") {
        // The parts (8), the parent cells (4) and the batch of each node (1), the two
        // searches of the first round at once (as BFS, 2 × 32), and four node sets; and
        // the set of pairs the searches find, which grows with the graph's structure.
        return Work {
            holders: vec![
                Holder {
                    name: "per-node state",
                    per_node: 77,
                    per_entry: 0,
                    fixed: 4 * c.node_set(),
                    bound: Bound::Upper,
                    purposes: &[],
                },
                Holder {
                    name: "pairs found",
                    per_node: 0,
                    per_entry: 0,
                    fixed: 0,
                    bound: Bound::Spillable,
                    purposes: &["strong components: pairs"],
                },
            ],
            access: Access::Mixed,
            readers: 1,
            output,
            passes: None,
            step: (
                "search both ways from sources",
                "rounds that double".to_owned(),
            ),
        };
    }
    // At numbering, the labels, the sizes by node and the numbers (4 bytes each), and per
    // component a root (8), a size (4) and a count by size (4, up to the largest):
    // `12 c + 4 (largest + 2)`, at most `12 n + 12` since a graph of `c` components has
    // one of at most `n + 1 - c` nodes; and the roots' offsets, two words per range of
    // 2^14 nodes and one more (`components::number`).
    let ranges = n.div_ceil(1 << 14);
    // A sample of every list when the graph has 3 entries a node, then a scan that skips
    // the largest component found (`components::wcc`).
    let sampled = u64::from(c.entries >= 3 * n);
    Work {
        holders: vec![Holder {
            name: "labels, sizes and numbers",
            per_node: 24,
            per_entry: 0,
            fixed: 12 + (2 * ranges + 1) * 8,
            bound: Bound::Upper,
            purposes: &[],
        }],
        access: Access::Scan,
        readers: 1,
        output,
        passes: Some((1, 1 + sampled)),
        step: ("join components", "2 passes".to_owned()),
    }
}

struct Components;

impl Kernel for Components {
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let found = match lanes.inn {
            Some(inn) if args.flag("strong") => scc(lanes.out, inn, memory)?,
            _ => {
                let options = WccOptions {
                    symmetric: !lanes.directed,
                    sample: true,
                };
                wcc(lanes.out, memory, options)?
            }
        };
        let numbered = number(&found, memory)?;
        Ok(Output::column(
            "component",
            Column::labels(numbered.component),
        ))
    }
}
