// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The strong components of a directed graph (ADR 0032), called as
//! `components(strong=True)`.

use everygraph_core::Memory;

use super::{PAIRS, scc};
use crate::components::entry::{FACTS, numbered, numbering};
use crate::components::number;
use crate::edge_map::{Error, Source, set_tasks_bytes};
use crate::operation::{
    Args, Bytes, Capabilities, Category, ColumnSpec, Counts, Entry, Holder, Kernel, KernelInput,
    Literal, Needs, Output, Pass, Representation, ResultColumnType, Returns, Schema, Times,
    Unsupported, Usage, Work,
};

/// Strongly connected components, numbered by decreasing size. Experimental: the pairs
/// its searches find have no bound.
pub(crate) static ENTRY: Entry = Entry::new(
    "components",
    Category::Structure,
    "the strongly connected component of each node of a directed graph, numbered from 0 \
     by decreasing size; of two of equal size, the one with the earlier node first",
    Returns::Fixed(
        Schema::nodes(&[ColumnSpec::new(
            "component",
            ResultColumnType::U32,
            "the number of the node's strong component, from 0 by decreasing size",
        )])
        .facts(&FACTS),
    ),
    work,
    &Strong,
)
.flag("strong")
.sheet(Capabilities::EXPERIMENTAL)
.needs(|_, directed| {
    if directed {
        Ok(Needs::OUT.with(Representation::InLists, Usage::Needs))
    } else {
        Err(Unsupported {
            reason: "there is no direction to use: an undirected graph's strong components are \
                     its components",
            instead: &[("strong", Literal::Bool(false))],
            gives: "the components",
        })
    }
});

/// The parts (8), the parent cells (4) and the batch of each node (1), and a node set of
/// the nodes done, at the least. The two searches of the first round, one after the
/// other: the distances of both (8), and the two node sets of one (`traversal::bfs`).
/// Later rounds hold less per node: the sources of a batch, with room for every node
/// (4), and three node sets, the batch's and the frontier's two. Then the numbering
/// ([`numbering`]): the rounds' state is freed by then but the parent cells, which are
/// its labels, so its 12 bytes a node fit in the rounds' 21 and only its fixed bytes are
/// added. The set of pairs the searches find grows with the graph's structure. A step's
/// tasks over the batch's and the frontier's node sets hold a few bytes each
/// (`set_tasks_bytes`).
fn work(_: &Args, c: &Counts) -> Work {
    let rounds = Bytes::nodes(21).and(4 * c.node_set());
    let most = Bytes {
        fixed: rounds.fixed + numbering(c).fixed,
        ..rounds
    };
    Work {
        step: "search both ways from sources",
        holders: vec![
            Holder::upper("per-node state", most).at_least(Bytes::nodes(13).and(c.node_set())),
            Holder::unknown("pairs found", &[PAIRS]),
            Holder::upper(
                "node set tasks",
                Bytes::fixed(set_tasks_bytes::<u64>(c.nodes, 3)),
            ),
        ],
        readers: 1,
        passes: vec![Pass::mixed("rounds", Times::Open("rounds that double"))],
    }
}

struct Strong;

impl Kernel for Strong {
    fn run<S: Source>(
        &self,
        _: &Args,
        lanes: &KernelInput<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let inn = lanes
            .inn
            .ok_or(Error::Invalid("strong components without in-lists"))?;
        Ok(numbered(number(&scc(lanes.out, inn, memory)?, memory)?))
    }
}
