// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `bfs` operation (ADR 0032).

use everygraph_core::Memory;

use super::{Bfs, UNREACHED, bfs};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Arg, Args, Bytes, Category, Column, ColumnSpec, Counts, Entry, Holder, Kernel, Lanes, Literal,
    Needs, Output, Param, Pass, Rep, Returns, Schema, Sheet, Times, Use, Work, kind, settled,
};

static PARAMS: [Param; 3] = [
    Param::node("source", "the node to search from"),
    Param::maybe_count("max_hops", "stop at this distance"),
    Param::choice(
        "direction",
        &["out", "in", "both"],
        "out",
        "the edges followed on a directed graph",
    )
    .key_unless(Literal::Choice("out")),
];

const SOURCE: Arg<kind::Node> = Arg::new(&PARAMS, "source");
const MAX_HOPS: Arg<kind::MaybeCount> = Arg::new(&PARAMS, "max_hops");
const DIRECTION: Arg<kind::Choice> = Arg::new(&PARAMS, "direction");

/// Hops from one node.
pub(crate) static ENTRY: Entry = Entry::new(
    "bfs",
    Category::Paths,
    "hops from a node to every node",
    // One table per source (`docs/api-sketch.md` § 2.8).
    Returns::Fixed(Schema::unstored(&[
        ColumnSpec::u32("distance"),
        ColumnSpec::u32("parent"),
    ])),
    work,
    &Search,
)
.params(&PARAMS)
.sheet(Sheet::STABLE)
.needs(needs);

/// A search along the out-lists steps bottom-up along the in-lists when the file holds
/// them; one along the in-lists needs them; one in both directions follows the
/// projection. A search of the whole graph reads a raw copy the session holds.
fn needs(args: &Args, _: bool) -> Result<Needs, &'static str> {
    let needs = match args.get(DIRECTION) {
        "in" => Needs::OUT.with(Rep::InLists, Use::Needs),
        "both" => Needs::OUT.with(Rep::Projection, Use::Needs),
        _ => Needs::OUT.with(Rep::InLists, Use::Helps),
    };
    Ok(if args.get(MAX_HOPS).is_none() {
        needs.with(Rep::Raw, Use::Helps)
    } else {
        needs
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
        step: "search from the source",
        holders: vec![Holder::upper(
            "distances, parents and frontiers",
            Bytes::nodes(32).and(sets * c.node_set() + 24 + Counts::SMALLEST_LIST),
        )],
        readers: if bottom_up { 2 } else { 1 },
        passes: vec![Pass::mixed("levels", Times::Open("a level at a time"))],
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
        let (lists, back) = match (args.get(DIRECTION), inn) {
            _ if !lanes.directed => (out, Some(out)),
            ("in", Some(inn)) => (inn, Some(out)),
            (_, back) => (out, back),
        };
        let p = Bfs {
            max_hops: args.get(MAX_HOPS),
            parents: true,
        };
        let hops = bfs(lists, back, args.get(SOURCE), &p, memory)?;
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
        Ok(Output::columns(columns))
    }
}
