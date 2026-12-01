// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `communities` operation (ADR 0032): Leiden, deterministic, with direction ignored.
//! It is `experimental` and has no counted work yet: `f3-01-leiden-registry` gives it its
//! holders, the rest of its parameters and its community tables.

use std::num::NonZeroU32;

use everygraph_core::{Memory, NodeArray};
use everygraph_kernels::edge_map::{Error, Source};
use everygraph_kernels::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, Kernel, Key,
    Lanes, Needs, Output, Param, REGIMES, Schema, Shape, Sheet, Stability, Type, Value, Work,
};

use crate::leiden::{Iterations, Options, leiden};

static PARAMS: [Param; 2] = [
    Param {
        name: "resolution",
        ty: Type::Real,
        default: Some(Value::Real(1.0)),
        doc: "larger gives more, smaller communities",
        key: Key::Always,
        lighter: None,
    },
    Param {
        name: "iterations",
        ty: Type::Count,
        default: Some(Value::Count(1)),
        doc: "iterations of Leiden",
        key: Key::Always,
        lighter: None,
    },
];

/// Communities, by Leiden.
pub(crate) static ENTRY: Entry = Entry {
    name: "communities",
    version: 1,
    doc: "the community of each node, by Leiden",
    params: &PARAMS,
    sheet: Sheet {
        class: Class::OrderSensitive,
        exact: true,
        deterministic: true,
        order_free: false,
        regimes: REGIMES,
        stability: Stability::Experimental,
        exempt: true,
    },
    result,
    needs,
    work,
    kernel: &Communities,
};

fn result(_: &Args, _: Shape) -> Schema {
    Schema {
        columns: vec![ColumnSpec {
            name: "community",
            ty: ColumnType::U32,
        }],
        // The communities of a graph file are kept as its hierarchy
        // (`docs/spec/eg-communities.md`), not as a column.
        stored: false,
    }
}

/// Direction is ignored: a directed graph's communities are those of its projection.
fn needs(_: &Args, _: bool) -> Result<Needs, &'static str> {
    Ok(Needs {
        projection: true,
        ..Needs::OUT
    })
}

/// The membership column, and the rest of its state, which is not counted yet.
fn work(_: &Args, c: &Counts) -> Work {
    Work {
        holders: vec![
            Holder {
                name: "membership",
                per_node: 4,
                per_entry: 0,
                fixed: 0,
                bound: Bound::Exact,
                purposes: &["result column"],
            },
            Holder {
                name: "levels and quotients",
                per_node: 0,
                per_entry: 0,
                fixed: 0,
                bound: Bound::Spillable,
                purposes: &[],
            },
        ],
        access: Access::Scan,
        readers: 1,
        output: 4 * u64::from(c.nodes),
        passes: None,
        step: ("find communities", "levels until none merges".to_owned()),
    }
}

struct Communities;

impl Kernel for Communities {
    fn run<S: Source>(
        &self,
        args: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let iterations =
            NonZeroU32::new(args.count("iterations")).ok_or(Error::Argument("iterations: 0"))?;
        let options = Options {
            resolution: args.real("resolution"),
            iterations: Iterations::Fixed(iterations),
            ..Options::default()
        };
        let found = leiden(lanes.out.source(), memory, lanes.settings, &options)?;
        let membership = &found.membership;
        let n = membership.len();
        let values = NodeArray::try_from_fn(memory, "result column", n, |i| membership[i])?;
        Ok(Output {
            iterations: Some(found.iterations),
            ..Output::column("community", Column::labels(values))
        })
    }
}
