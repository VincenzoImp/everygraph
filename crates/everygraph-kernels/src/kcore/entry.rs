// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `kcore` operation (ADR 0032).

use everygraph_core::Memory;

use super::{Sampler, kcore};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Args, Bytes, Category, Column, ColumnSpec, ColumnType, Counts, Entry, Fact, FactSpec, FactType,
    Holder, Kernel, Lanes, Needs, Output, Pass, Rep, Returns, Schema, Sheet, Times, Use, Work,
    settled,
};

/// Core numbers. A directed graph's core numbers are those of its undirected projection.
pub(crate) static ENTRY: Entry = Entry::new(
    "kcore",
    Category::Structure,
    "the core number of each node",
    Returns::Fixed(
        Schema::nodes(&[ColumnSpec::new(
            "core",
            ColumnType::U32,
            "the core number of the node",
        )])
        .facts(&[
            FactSpec::new("largest_core", FactType::Count, "the largest core number")
                .phrase("largest core number {}", "largest core number {}")
                .summary(),
            FactSpec::new(
                "subrounds",
                FactType::Count,
                "the subrounds of the peel, each a read of the lists of the nodes it peeled",
            )
            .phrase("{} subround", "{} subrounds"),
        ]),
    ),
    work,
    &Cores,
)
.sheet(Sheet::STABLE)
.needs(|_, _| Ok(Needs::OUT.with(Rep::Projection, Use::Needs)));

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
        step: "peel cores",
        holders: vec![Holder::upper(
            "degrees, cores and buckets",
            Bytes::nodes(8 + sampled + 36)
                .and(4 * c.node_set() + 40 * Counts::SMALLEST_LIST + c.long_lists()),
        )],
        readers: 2,
        // The degrees, then every list once as its node is peeled.
        passes: vec![
            Pass::scan("degrees", Times::exactly(1)),
            Pass::mixed("peeling", Times::exactly(1)),
        ],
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
        let peeled = kcore(lanes.out, memory)?;
        let core = settled(&peeled.core, memory)?;
        let largest = core.segments().flatten().copied().max().unwrap_or(0);
        Ok(Output::column("core", Column::U32(core)).with_facts(vec![
            ("largest_core", Fact::Count(u64::from(largest))),
            ("subrounds", Fact::Count(peeled.subrounds)),
        ]))
    }
}
