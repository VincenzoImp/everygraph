// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Counts of a graph that the build cannot make, from the results its file keeps: the
//! nodes of the largest component, and the levels a frontier kernel ran. Only a result
//! the file would serve gives one: of the graph the file holds, with none of its inputs
//! changed, and of the operation's current version. A count that no such result gives is
//! unknown, never 0 and never guessed.

use everygraph_core::ByteSource;
use everygraph_format::container::{Container, ContainerError, FACTS, Form};

/// A count of the graph, and the kept result it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    /// The count.
    pub value: u64,
    /// The result, `results/<operation>/<key>`.
    pub from: String,
}

/// The counts of a graph that its kept results give; `None` where none gives one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    /// The nodes of the largest (weak) component: `largest` of a `components()` result.
    pub largest_component: Option<Hint>,
    /// The most levels a frontier kernel ran, the largest seen: those of a BFS (its
    /// `hops`, and one), or the `subrounds` of a k-core peel. A streamed run of either
    /// reads its lists once a level.
    pub levels: Option<Hint>,
}

impl Hints {
    /// The counts that the kept results of `file` give. Reads the record of each result
    /// and of the columns it read, not the values.
    ///
    /// # Errors
    ///
    /// As [`Container::results`]: the source fails.
    pub fn of<S: ByteSource>(file: &Container<S>) -> Result<Self, ContainerError> {
        let mut hints = Self::default();
        for listed in file.results()? {
            if listed.form != Form::Columns || !listed.of_this_graph || !listed.changed.is_empty() {
                continue;
            }
            let p = &listed.provenance;
            let parameters = p.parameters.iter().map(|(k, v)| (k.as_str(), v.as_str()));
            let Some(entry) = crate::operation(&p.operation, parameters) else {
                continue;
            };
            if p.parameters.get("version") != Some(&entry.version.to_string()) {
                continue;
            }
            let fact = |name: &str| {
                p.parameters
                    .get(&format!("{FACTS}{name}"))?
                    .parse::<u64>()
                    .ok()
            };
            let (slot, value) = match (entry.name, entry.flag) {
                ("components", None) => (&mut hints.largest_component, fact("largest")),
                ("bfs", None) => (&mut hints.levels, fact("hops").map(|h| h + 1)),
                ("kcore", None) => (&mut hints.levels, fact("subrounds")),
                _ => continue,
            };
            if let Some(value) = value
                && slot.as_ref().is_none_or(|h| value > h.value)
            {
                *slot = Some(Hint {
                    value,
                    from: listed.name,
                });
            }
        }
        Ok(hints)
    }
}
