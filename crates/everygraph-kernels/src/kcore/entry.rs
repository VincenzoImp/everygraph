// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `kcore` operation (ADR 0032).

use everygraph_core::Memory;

use super::{Sampler, kcore};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Access, Args, Bound, Class, Column, ColumnSpec, ColumnType, Counts, Entry, Holder, Kernel,
    Lanes, Needs, Output, REGIMES, Schema, Shape, Sheet, Stability, Work, settled,
};

/// Core numbers, direction ignored.
pub(crate) static ENTRY: Entry = Entry {
    name: "kcore",
    version: 1,
    doc: "the core number of each node",
    params: &[],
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
    kernel: &Cores,
};

fn result(_: &Args, _: Shape) -> Schema {
    Schema {
        columns: vec![ColumnSpec {
            name: "core",
            ty: ColumnType::U32,
        }],
        stored: true,
    }
}

/// A directed graph's core numbers are those of its undirected projection.
fn needs(_: &Args, _: bool) -> Result<Needs, &'static str> {
    Ok(Needs {
        projection: true,
        ..Needs::OUT
    })
}

/// Degrees and core numbers, the sample counters when a list is long enough to sample,
/// and four node sets (`kcore::peel`, `Buckets`). The buckets hold each node once, in
/// vectors that double (2 n ids), while one more list moves (n), with the list of moved
/// nodes (n) and its distribution's scratch (2 n); the frontier, its next list, and
/// their move (3 n). 9 n ids, and for a small graph the least of each of the 33 buckets
/// and 7 lists.
fn work(_: &Args, c: &Counts) -> Work {
    let sampled = if c.max_degree >= Sampler::for_nodes(c.nodes).min_degree {
        8
    } else {
        0
    };
    Work {
        holders: vec![Holder {
            name: "degrees, cores and buckets",
            per_node: 8 + sampled + 36,
            per_entry: 0,
            fixed: 4 * c.node_set() + 40 * Counts::SMALLEST_LIST + c.long_lists(),
            bound: Bound::Upper,
            purposes: &[],
        }],
        access: Access::Mixed,
        readers: 2,
        output: 4 * u64::from(c.nodes),
        // The degrees, then every list once as its node is peeled.
        passes: Some((2, 2)),
        step: ("peel cores", "a round per core number".to_owned()),
    }
}

struct Cores;

impl Kernel for Cores {
    fn run<S: Source>(
        &self,
        _: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let core = kcore(lanes.out, memory)?;
        Ok(Output::column(
            "core",
            Column::labels(settled(&core, memory)?),
        ))
    }
}
