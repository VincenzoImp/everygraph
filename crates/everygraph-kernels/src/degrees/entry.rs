// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `degrees` operation (ADR 0032).

use everygraph_core::Memory;

use super::{Loop, degrees};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, InLists,
    Kernel, Lanes, Needs, Output, REGIMES, Schema, Shape, Sheet, Stability, Work,
};

/// The degree of each node: the entries of its list, a kept loop counted twice on an
/// undirected graph (`docs/spec/graph-semantics.md` § 3). On a directed one its in- and
/// out-degree, and its degree in the undirected projection; only the out-degree when the
/// file has no in-adjacency.
pub(crate) static ENTRY: Entry = Entry {
    name: "degrees",
    version: 1,
    doc: "the edges at each node, a kept loop counted twice; on a directed graph, the edges out of it",
    params: &[],
    sheet: Sheet {
        class: Class::UniqueAnswer,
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
    kernel: &Degrees,
};

fn result(_: &Args, shape: Shape) -> Schema {
    let names: &[&'static str] = match (shape.directed, shape.in_lists) {
        (false, _) => &["degree"],
        (true, false) => &["out_degree"],
        (true, true) => &["in_degree", "out_degree", "degree"],
    };
    Schema {
        columns: names
            .iter()
            .map(|&name| ColumnSpec {
                name,
                ty: ColumnType::U32,
            })
            .collect(),
        // The file holds one column per result.
        stored: !shape.directed,
    }
}

fn needs(_: &Args, _: bool) -> Result<Needs, &'static str> {
    Ok(Needs {
        in_lists: InLists::Reads,
        projection_degrees: Some("degree"),
        ..Needs::OUT
    })
}

/// One column, or three on a directed graph with in-lists. A directed graph's out- and
/// in-degrees come from the indexes alone; an undirected graph's degrees read the lists
/// for their loops, and a directed graph's degrees in the projection read both lists.
fn work(_: &Args, c: &Counts) -> Work {
    let columns = if c.directed && c.in_lists { 3 } else { 1 };
    let passes = u64::from(!c.directed || c.in_lists);
    Work {
        holders: vec![Holder {
            name: "degree columns",
            per_node: 4 * columns,
            per_entry: 0,
            fixed: 0,
            bound: Bound::Exact,
            purposes: &["degrees"],
        }],
        access: Access::Scan,
        readers: u64::from(!c.directed),
        output: 4 * columns * u64::from(c.nodes),
        passes: Some((passes, passes)),
        step: ("count degrees", "1 pass".to_owned()),
    }
}

struct Degrees;

impl Kernel for Degrees {
    fn run<S: Source>(
        &self,
        _: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let own = if lanes.directed {
            Loop::Once
        } else {
            Loop::Twice
        };
        let mut columns = Vec::new();
        if let Some(inn) = lanes.inn {
            columns.push(("in_degree", Column::labels(degrees(inn, memory, own)?)));
        }
        let name = if lanes.directed {
            "out_degree"
        } else {
            "degree"
        };
        columns.push((name, Column::labels(degrees(lanes.out, memory, own)?)));
        Ok(Output {
            columns,
            iterations: None,
            converged: None,
        })
    }
}
