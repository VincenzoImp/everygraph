// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `components` operation (ADR 0032): weak components.

use everygraph_core::Memory;

use super::{WccOptions, number, wcc};
use crate::edge_map::{Error, Source};
use everygraph_core::NodeArray;

use crate::operation::{
    Args, Bytes, Category, Column, ColumnSpec, ColumnType, Counts, Entry, Fact, FactSpec, FactType,
    Holder, Kernel, Lanes, Output, Pass, Returns, Schema, Sheet, Times, Work,
};

/// The facts of a numbering of components, which the strong components share.
pub(crate) static FACTS: [FactSpec; 2] = [
    FactSpec::new("components", FactType::Count, "the number of components")
        .phrase("{} component", "{} components")
        .summary(),
    FactSpec::new(
        "largest",
        FactType::Count,
        "the nodes of the largest component",
    )
    .phrase("the largest has {} node", "the largest has {} nodes")
    .summary(),
];

/// The column `component` of `labels`, numbered from 0 by decreasing size, with
/// [`FACTS`].
pub(crate) fn numbered(labels: NodeArray<u32>) -> Output {
    let (mut count, mut largest) = (0, 0);
    for &c in labels.segments().flatten() {
        count = count.max(u64::from(c) + 1);
        largest += u64::from(c == 0);
    }
    Output::column("component", Column::U32(labels)).with_facts(vec![
        ("components", Fact::Count(count)),
        ("largest", Fact::Count(largest)),
    ])
}

/// Weakly connected components, numbered by decreasing size.
pub(crate) static ENTRY: Entry = Entry::new(
    "components",
    Category::Structure,
    "the connected component of each node, numbered from 0 by decreasing size",
    Returns::Fixed(
        Schema::nodes(&[ColumnSpec::new(
            "component",
            ColumnType::U32,
            "the number of the node's component, from 0 by decreasing size",
        )])
        .facts(&FACTS),
    ),
    work,
    &Components,
)
.sheet(Sheet::STABLE);

/// At numbering, the labels, the sizes by node and the numbers (4 bytes each), and per
/// component a root (8), a size (4) and a count by size (4, up to the largest):
/// `12 c + 4 (largest + 2)`, at most `12 n + 12` since a graph of `c` components has one
/// of at most `n + 1 - c` nodes; and the roots' offsets, two words per range of 2^14
/// nodes and one more (`components::number`).
fn work(_: &Args, c: &Counts) -> Work {
    let ranges = u64::from(c.nodes).div_ceil(1 << 14);
    // A sample of every list when the graph has 3 entries a node, then a scan that skips
    // the largest component found (`components::wcc`).
    let sampled = u64::from(c.entries >= 3 * u64::from(c.nodes));
    let fixed = 12 + (2 * ranges + 1) * 8;
    Work {
        step: "join components",
        holders: vec![Holder::upper(
            "labels, sizes and numbers",
            Bytes::nodes(24).and(fixed),
        )],
        readers: 1,
        passes: vec![Pass::scan("labels", Times::Between(1, 1 + sampled))],
    }
}

struct Components;

impl Kernel for Components {
    fn run<S: Source>(
        &self,
        _: &Args,
        lanes: &Lanes<'_, '_, '_, S>,
        memory: &Memory,
    ) -> Result<Output, Error> {
        let options = WccOptions {
            symmetric: !lanes.directed,
            sample: true,
        };
        Ok(numbered(
            number(&wcc(lanes.out, memory, options)?, memory)?.component,
        ))
    }
}
