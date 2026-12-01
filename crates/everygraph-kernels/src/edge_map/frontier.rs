// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The frontier layer above the drivers (Ligra's vertex subset and `edgeMap`, Shun and
//! Blelloch, `PPoPP` 2013): [`Frontier`], the nodes of one round and the set that collects
//! those of the next, and [`Traversal`], whose steps go in the direction that the
//! frontier's size favours.
//!
//! A round's nodes are in increasing order, whatever order the round before found them
//! in. So the frontier drivers read consecutive lists together, and a round's cuts
//! (module `edge_map`, "Frontiers") depend on the graph and the kernel alone.

#![forbid(unsafe_code)]

use std::num::NonZeroUsize;
use std::ops::ControlFlow;

use everygraph_core::{Memory, par};

use super::{Error, Node, NodeList, NodeSet, Plan, Source};

/// The nodes of one round of a frontier kernel, and the set that collects the next
/// round's. Made by [`Frontier::new`], empty. A round holds each node at most once, so
/// its list has room for every node from the start and never grows: the frontier holds
/// 4 bytes a node and a node set, whatever the rounds.
#[derive(Debug)]
pub struct Frontier<'g> {
    /// This round's nodes; [`Buckets::pop`](super::Buckets::pop) writes them too.
    pub(super) now: NodeList<'g>,
    /// The next round's nodes.
    next: NodeSet<'g>,
}

impl<'g> Frontier<'g> {
    /// An empty frontier over the nodes of `plan`.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if its list and its set do not fit in the budget.
    pub fn new<S: Source>(plan: &Plan<'_, 'g, S>, memory: &Memory) -> Result<Self, Error> {
        Ok(Self {
            now: plan.node_list(memory)?,
            next: plan.node_set(memory)?,
        })
    }

    /// This round's nodes.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] if they are in more than one segment (on wasm32, more than
    /// 2^28 nodes).
    pub fn nodes(&self) -> Result<&[Node<'g>], Error> {
        self.now.as_slice()
    }

    /// The number of this round's nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.now.len()
    }

    /// Whether this round has no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.now.is_empty()
    }

    /// The set that collects the next round's nodes; workers add to it at once.
    #[must_use]
    pub fn next(&self) -> &NodeSet<'g> {
        &self.next
    }

    /// Makes `nodes` this round's nodes.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if they do not fit in the budget.
    pub fn start(&mut self, nodes: &[Node<'g>]) -> Result<(), Error> {
        self.now.clear();
        self.now.extend_from_slice(nodes)
    }

    /// The next round starts: the nodes collected in [`next`](Self::next) become this
    /// round's, in increasing order, and the set is empty again.
    ///
    /// # Errors
    ///
    /// As [`NodeSet::drain_into`].
    pub fn advance(&mut self) -> Result<(), Error> {
        self.next.drain_into(&mut self.now)
    }

    /// Calls `round(nodes, next)` with this round's nodes and the set that collects the
    /// next round's, then [`advance`](Self::advance)s, while the round has nodes and
    /// `round` continues. A round that breaks leaves its `next` as it is.
    ///
    /// # Errors
    ///
    /// The first error of `round` or of [`advance`](Self::advance).
    pub fn rounds(
        &mut self,
        mut round: impl FnMut(&[Node<'g>], &NodeSet<'g>) -> Result<ControlFlow<()>, Error>,
    ) -> Result<(), Error> {
        while !self.now.is_empty() {
            if round(self.now.as_slice()?, &self.next)?.is_break() {
                return Ok(());
            }
            self.advance()?;
        }
        Ok(())
    }
}

/// Frontier nodes per task when a frontier becomes a set.
const GRAIN: NonZeroUsize = NonZeroUsize::new(4096).expect("non-zero");

/// Beamer's switch to pulling: when the frontier's out-entries exceed the entries of the
/// nodes not reached over `ALPHA` (GAP's and the lab's 15, FINDINGS § B1).
const ALPHA: u64 = 15;
/// Back to pushing when a shrinking frontier holds at most `n / BETA` nodes (GAP's and
/// the lab's 18).
const BETA: u64 = 18;

/// A traversal by rounds whose steps go in the direction the frontier favours (Beamer,
/// Asanović and Patterson, SC'12, with the thresholds of the GAP Benchmark Suite):
///
/// - a **push** step goes from each node of the frontier along its list in `out`, and
///   claims each node of the list that is still open;
/// - a **pull** step goes over the open nodes, and each claims itself if its list in
///   `inn` holds a frontier node. It stops reading a list at the first one.
///
/// Both claim the same nodes, the open neighbours of the frontier, in another order and
/// by other workers. So a traversal suits only kernels whose answer does not depend on
/// which node claims a node or when: hop counts, reachability. A float kernel adds in
/// another order in each direction, and does not use it.
///
/// `inn` holds the in-lists of `out`'s graph: those of a directed graph, or `out` itself
/// on an undirected one. Without `inn` every step pushes. The two plans share their
/// brand ([`Plan::with_pair`]).
#[derive(Debug)]
pub struct Traversal<'p, 'g, S: Source> {
    out: &'p Plan<'p, 'g, S>,
    inn: Option<&'p Plan<'p, 'g, S>>,
    frontier: Frontier<'g>,
    /// This round's nodes as a set while the steps pull; with `inn` only.
    pulled: Option<NodeSet<'g>>,
    pulling: bool,
    /// The number of this round's nodes.
    len: u64,
    /// The out-entries of this round's nodes, counted as they were claimed by a push
    /// (Beamer's `m_f`).
    scout: u64,
    /// The out-entries of the nodes not yet pushed from (Beamer's `m_u`).
    unexplored: u64,
    #[cfg(feature = "frontier-counters")]
    steps: u64,
}

impl<'p, 'g, S: Source> Traversal<'p, 'g, S> {
    /// A traversal along `out`, and along `inn` when it pulls, with an empty frontier.
    /// Its state is made here, so that a budget too small for it refuses before the
    /// work.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if its sets do not fit in the budget.
    pub fn new(
        out: &'p Plan<'p, 'g, S>,
        inn: Option<&'p Plan<'p, 'g, S>>,
        memory: &Memory,
    ) -> Result<Self, Error> {
        Ok(Self {
            out,
            inn,
            frontier: Frontier::new(out, memory)?,
            pulled: inn.map(|_| out.node_set(memory)).transpose()?,
            pulling: false,
            len: 0,
            scout: 0,
            unexplored: out.source().entries(),
            #[cfg(feature = "frontier-counters")]
            steps: 0,
        })
    }

    /// Makes `nodes` the frontier. The kernel has claimed them.
    ///
    /// # Errors
    ///
    /// [`Error::Memory`] if they do not fit in the budget.
    pub fn start(&mut self, nodes: &[Node<'g>]) -> Result<(), Error> {
        if let (true, Some(pulled)) = (self.pulling, &mut self.pulled) {
            pulled.clear();
        }
        self.pulling = false;
        self.frontier.start(nodes)?;
        self.len = nodes.len() as u64;
        self.scout = nodes.iter().map(|&v| u64::from(self.out.degree(v))).sum();
        Ok(())
    }

    /// The number of nodes of the frontier.
    #[must_use]
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Whether the frontier has no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// One step: the nodes that the frontier's nodes reach and that `claim` takes become
    /// the frontier. `open(v)`: whether `v` may still be claimed; it may change only
    /// when `v` is claimed. `claim(v)`: called on an open node, at once by several
    /// workers when pushing; true for the one call that takes `v`.
    ///
    /// # Errors
    ///
    /// From the plans' sources, or the next frontier does not fit in the budget.
    pub fn step(
        &mut self,
        open: impl Fn(Node<'g>) -> bool + Sync,
        claim: impl Fn(Node<'g>) -> bool + Sync,
    ) -> Result<(), Error> {
        #[cfg(feature = "frontier-counters")]
        {
            self.steps += 1;
        }
        match (self.inn, self.pulled.as_mut()) {
            (Some(inn), Some(pulled)) if self.pulling || self.scout > self.unexplored / ALPHA => {
                if !self.pulling {
                    let nodes = self.frontier.nodes()?;
                    par::for_each_range(nodes.len(), GRAIN, |r| {
                        for &u in &nodes[r] {
                            pulled.insert(u);
                        }
                    });
                    self.pulling = true;
                }
                let next = &self.frontier.next;
                let front = &*pulled;
                let found = inn.scan_until((), &open, |found: &mut u64, (), _, row| {
                    let hit = row.list.iter().position(|&u| front.contains(u));
                    #[cfg(feature = "frontier-counters")]
                    super::counters::examined(hit.map_or(row.list.len(), |i| i + 1));
                    if hit.is_none() {
                        return ControlFlow::Continue(());
                    }
                    if claim(row.node) {
                        next.insert(row.node);
                        *found += 1;
                    }
                    ControlFlow::Break(())
                })?;
                #[cfg(feature = "frontier-counters")]
                super::counters::mark("frontier.pull", self.steps);
                std::mem::swap(pulled, &mut self.frontier.next);
                self.frontier.next.clear();
                let shrunk = found < self.len && found <= u64::from(self.out.nodes()) / BETA;
                self.len = found;
                if found == 0 || shrunk {
                    // As GAP's BFS: the next step pushes, and the entries of the steps
                    // that pulled are not taken from the unexplored ones.
                    pulled.drain_into(&mut self.frontier.now)?;
                    self.pulling = false;
                    self.scout = 1;
                }
            }
            _ => {
                let out = self.out;
                self.unexplored = self.unexplored.saturating_sub(self.scout);
                let next = &self.frontier.next;
                #[cfg(feature = "frontier-counters")]
                super::counters::tag("frontier.push", self.steps);
                self.scout = out.frontier(self.frontier.nodes()?, |scout: &mut u64, row, _| {
                    #[cfg(feature = "frontier-counters")]
                    super::counters::examined(row.list.len());
                    for &v in row.list {
                        if open(v) && claim(v) {
                            next.insert(v);
                            *scout += u64::from(out.degree(v));
                        }
                    }
                })?;
                #[cfg(feature = "frontier-counters")]
                super::counters::mark("frontier.push", self.steps);
                self.frontier.advance()?;
                self.len = self.frontier.len() as u64;
            }
        }
        Ok(())
    }
}
