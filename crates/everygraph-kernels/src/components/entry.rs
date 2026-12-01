// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The `components` operation (ADR 0032): weak components.

use everygraph_core::Memory;

use super::{WccOptions, number, wcc};
use crate::edge_map::{Error, Source};
use crate::operation::{
    Args, Bytes, Category, Column, ColumnSpec, Counts, Entry, Holder, Kernel, Lanes, Output, Pass,
    Returns, Schema, Sheet, Times, Work,
};

/// Weakly connected components, numbered by decreasing size.
pub(crate) static ENTRY: Entry = Entry::new(
    "components",
    Category::Structure,
    "the connected component of each node, numbered from 0 by decreasing size",
    Returns::Fixed(Schema::stored(&[ColumnSpec::u32("component")])),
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
        let numbered = number(&wcc(lanes.out, memory, options)?, memory)?;
        Ok(Output::column(
            "component",
            Column::labels(numbered.component),
        ))
    }
}
