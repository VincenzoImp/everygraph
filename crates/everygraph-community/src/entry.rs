// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `communities` operation (ADR 0032): Leiden, deterministic, with direction ignored.
//! It is `experimental`, and its state beyond the membership is not counted yet:
//! `f3-01-leiden-registry` gives it its holders, the rest of its parameters and its
//! community tables.

use std::num::NonZeroU32;

use everygraph_core::Memory;
use everygraph_kernels::edge_map::{Error, Source};
use everygraph_kernels::operation::{
    Arg, Args, Bytes, Category, Column, ColumnSpec, ColumnType, Counts, Entry, Fact, FactSpec,
    FactType, Holder, Kernel, Lanes, Needs, Output, Param, Pass, Range, Rep, Returns, Schema,
    Times, Use, Work, kind,
};

use crate::leiden::{Iterations, Options, leiden};

static PARAMS: [Param; 2] = [
    Param::real("resolution", 1.0, "larger gives more, smaller communities")
        .range(Range::Real(0.0, f64::INFINITY)),
    Param::count("iterations", 1, "iterations of Leiden").range(Range::at_least(1)),
];

const RESOLUTION: Arg<kind::Real> = Arg::new(&PARAMS, "resolution");
const ITERATIONS: Arg<kind::Count> = Arg::new(&PARAMS, "iterations");

/// Communities, by Leiden. Direction is ignored: a directed graph's communities are
/// those of its projection.
pub(crate) static ENTRY: Entry = Entry::new(
    "communities",
    Category::Community,
    "the community of each node, by Leiden",
    // The communities of a graph file are kept as its hierarchy
    // (`docs/spec/eg-communities.md`), not as a column.
    Returns::Fixed(
        Schema::nodes(&[ColumnSpec::new(
            "community",
            ColumnType::U32,
            "the number of the node's community",
        )])
        .facts(&[
            FactSpec::new("iterations", FactType::Count, "the iterations run")
                .phrase("{} iteration", "{} iterations"),
        ])
        .unstored(),
    ),
    work,
    &Communities,
)
.params(&PARAMS)
.needs(|_, _| Ok(Needs::OUT.with(Rep::Projection, Use::Needs)));

/// The membership column, and the rest of its state, not counted yet: its run is not
/// checked against a bound.
fn work(_: &Args, _: &Counts) -> Work {
    Work {
        step: "find communities",
        holders: vec![
            Holder::exact("membership", Bytes::nodes(4), &["membership"]),
            Holder::unknown("levels", &[]),
        ],
        readers: 1,
        passes: vec![Pass::scan(
            "levels",
            Times::Open("levels until none merges"),
        )],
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
        // The range of `iterations` starts at 1.
        let iterations = NonZeroU32::new(args.get(ITERATIONS)).unwrap_or(NonZeroU32::MIN);
        let options = Options {
            resolution: args.get(RESOLUTION),
            iterations: Iterations::Fixed(iterations),
            ..Options::default()
        };
        let found = leiden(lanes.out.source(), memory, lanes.settings, &options)?;
        Ok(
            Output::column("community", Column::U32(found.membership)).with_facts(vec![(
                "iterations",
                Fact::Count(u64::from(found.iterations)),
            )]),
        )
    }
}
