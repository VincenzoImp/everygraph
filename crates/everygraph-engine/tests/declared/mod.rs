// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Entries declared in the tests, for the goldens of the text and the document of a plan:
//! their holders are fixed here, so a golden changes only when the planner or its text
//! changes, never when a kernel's entry or the ingest's plan does. They are planned,
//! never run.

#![allow(dead_code, reason = "each test binary plans some of the entries")]

use everygraph_core::Memory;
use everygraph_kernels::edge_map::{Error, Source};
use everygraph_kernels::operation::{
    Arg, Args, Bytes, Category, ColumnSpec, ColumnType, Entry, Holder, Kernel, Lanes, Needs,
    Output, Param, Pass, Rep, Returns, Schema, Sheet, Times, Use, Work, kind,
};

static RANKS: [ColumnSpec; 1] = [ColumnSpec::new("rank", ColumnType::F64, "a rank")];

static RANKING_PARAMS: [Param; 2] = [
    Param::real(
        "damping",
        0.85,
        "the share of a rank that follows the edges",
    ),
    Param::count("max_iter", 100, "the most passes"),
];

const MAX_ITER: Arg<kind::Count> = Arg::new(&RANKING_PARAMS, "max_iter");

/// A stable entry of exact holders, 32 bytes a node, that reads the lists in up to
/// `max_iter` + 1 scans with one reader a thread, and the in-lists of a directed graph.
pub static RANKING: Entry = Entry::new(
    "ranking",
    Category::Centrality,
    "a rank for each node",
    Returns::Fixed(Schema::nodes(&RANKS)),
    |args, _| Work {
        step: "compute ranks",
        holders: vec![
            Holder::exact("strengths", Bytes::nodes(8), &["strengths"]),
            Holder::exact("ranks", Bytes::nodes(24), &["ranks"]),
        ],
        readers: 1,
        passes: vec![Pass::scan(
            "ranks",
            Times::Between(1, 1 + u64::from(args.get(MAX_ITER))),
        )],
    },
    &Planned,
)
.params(&RANKING_PARAMS)
.sheet(Sheet::STABLE)
.needs(|_, directed| {
    Ok(if directed {
        Needs::OUT.with(Rep::InLists, Use::Needs)
    } else {
        Needs::OUT
    })
});

static LABELS: [ColumnSpec; 1] = [ColumnSpec::new("label", ColumnType::U32, "a label")];

/// A stable entry of one exact holder, 12 bytes a node and 24 besides, that reads the
/// lists once.
pub static JOINING: Entry = Entry::new(
    "joining",
    Category::Community,
    "a label for each node",
    Returns::Fixed(Schema::nodes(&LABELS)),
    |_, _| Work {
        step: "join labels",
        holders: vec![Holder::exact(
            "labels and roots",
            Bytes::nodes(12).and(24),
            &["labels"],
        )],
        readers: 1,
        passes: vec![Pass::scan("labels", Times::exactly(1))],
    },
    &Planned,
)
.sheet(Sheet::STABLE);

static GROUPS: [ColumnSpec; 1] = [ColumnSpec::new("group", ColumnType::U32, "a group")];

/// An experimental entry whose holders are upper bounds: 36 bytes a node, 24 an entry,
/// and a table of 200 MB for each thread, with two readers a thread.
pub static GROUPING: Entry = Entry::new(
    "grouping",
    Category::Community,
    "a group for each node",
    Returns::Fixed(Schema::nodes(&GROUPS)),
    |_, _| Work {
        step: "find groups",
        holders: vec![
            Holder::upper("levels", Bytes::nodes(36)),
            Holder::upper("quotient graphs", Bytes::ZERO.and_entries(24)),
            Holder::upper("group tables", Bytes::ZERO.and_workers(200_000_000)),
        ],
        readers: 2,
        passes: vec![Pass::scan("groups", Times::Between(1, 24))],
    },
    &Planned,
);

/// The kernel of the declared entries, which the tests only plan.
struct Planned;

impl Kernel for Planned {
    fn run<S: Source>(
        &self,
        _: &Args,
        _: &Lanes<'_, '_, '_, S>,
        _: &Memory,
    ) -> Result<Output, Error> {
        unreachable!("a declared entry is planned, never run")
    }
}
