// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The frontier layer above the drivers (Ligra's vertex subset and `edgeMap`, Shun and
//! Blelloch, `PPoPP` 2013): [`Frontier`], the nodes of one round and the set that collects
//! those of the next, and [`Traversal`], whose steps go in the direction that the
//! frontier's size favours.
//!
//! A round's nodes are read in increasing order, whatever order the round before found
//! them in. So the frontier drivers read consecutive lists together, and a round's cuts
//! (module `edge_map`, "Frontiers") depend on the graph and the kernel alone.

#![forbid(unsafe_code)]

use std::ops::ControlFlow;

use everygraph_core::Memory;

use super::{Error, Node, NodeList, NodeSet, Plan, Source, frontier_set_bytes};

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

/// Beamer's switch to pulling: when the frontier's out-entries exceed the entries of the
/// nodes not reached over `ALPHA` (GAP's and the lab's 15, FINDINGS § B1).
const ALPHA: u64 = 15;
/// Back to pushing when a shrinking frontier holds at most `n / BETA` nodes (GAP's and
/// the lab's 18).
const BETA: u64 = 18;

/// The sum of a push step: the out-entries of the nodes it claims, and their number.
type Push = (u64, u64);

/// The most that a step of a [`Traversal`] reserves besides its two sets, on a graph of
/// `nodes` nodes: the tasks of a push step (`Plan::frontier_set`).
pub(crate) fn traversal_tasks(nodes: u32) -> u64 {
    frontier_set_bytes::<Push>(nodes)
}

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
/// which call claims a node or when: hop counts, reachability, and the smallest frontier
/// node with an edge to each claimed node (BFS parents: a push offers every such node, a
/// pull the first of a list in increasing order). A float kernel adds in another order
/// in each direction, and does not use it.
///
/// `inn` holds the in-lists of `out`'s graph: those of a directed graph, or `out` itself
/// on an undirected one. Without `inn` every step pushes. The two plans share their
/// brand ([`Plan::with_pair`]).
///
/// The frontier is a node set, and so is the next one: a push step reads the frontier
/// straight from its set (`Plan::frontier_set`), and a pull step asks it whether a node
/// is in it. So no step lists the set's nodes on the calling thread; the task cut of a
/// push step walks the marks there, and so does a pull step's `clear` of a sparse set.
#[derive(Debug)]
pub struct Traversal<'p, 'g, S: Source> {
    out: &'p Plan<'p, 'g, S>,
    inn: Option<&'p Plan<'p, 'g, S>>,
    /// This round's nodes, and the next round's, which are empty between steps; in the
    /// other order when `flip`. A step flips them instead of moving sets.
    sets: [NodeSet<'g>; 2],
    flip: bool,
    pulling: bool,
    /// The number of this round's nodes.
    len: u64,
    /// The out-entries of this round's nodes, counted as they were claimed by a push
    /// (Beamer's `m_f`).
    scout: u64,
    /// The out-entries of the nodes not yet pushed from (Beamer's `m_u`).
    unexplored: u64,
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
            sets: [out.node_set(memory)?, out.node_set(memory)?],
            flip: false,
            pulling: false,
            len: 0,
            scout: 0,
            unexplored: out.source().entries(),
        })
    }

    /// Makes `nodes` the frontier, and empties the next round's set, which a step that
    /// failed may have left part full. The kernel has claimed them.
    pub fn start(&mut self, nodes: &[Node<'g>]) {
        self.pulling = false;
        self.sets.iter_mut().for_each(NodeSet::clear);
        let now = &self.sets[usize::from(self.flip)];
        for &v in nodes {
            now.insert(v);
        }
        self.len = nodes.len() as u64;
        self.scout = nodes.iter().map(|&v| u64::from(self.out.degree(v))).sum();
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
    /// when `v` is claimed, or between steps. `claim(v, u)`: called on an open node `v`
    /// with a frontier node `u` whose list in `out` holds `v`; true for the one call
    /// that takes `v`. A push calls it for every such `u` while `v` is open, at once on
    /// several workers. A pull calls it once, with the first such `u` in `v`'s list in
    /// `inn`: the smallest when the lists are in increasing order.
    ///
    /// # Errors
    ///
    /// From the plans' sources, or a push step's tasks do not fit in the budget.
    pub fn step(
        &mut self,
        open: impl Fn(Node<'g>) -> bool + Sync,
        claim: impl Fn(Node<'g>, Node<'g>) -> bool + Sync,
    ) -> Result<(), Error> {
        let (out, len) = (self.out, self.len);
        let pull = self.pulling || self.scout > self.unexplored / ALPHA;
        let [a, b] = &mut self.sets;
        let (now, next) = if self.flip { (b, a) } else { (a, b) };
        match self.inn {
            Some(inn) if pull => {
                self.pulling = true;
                let front = &*now;
                let next = &*next;
                let found = inn.scan_until((), &open, |found: &mut u64, (), _, row| {
                    let Some(&u) = row.list.iter().find(|&&u| front.contains(u)) else {
                        return ControlFlow::Continue(());
                    };
                    if claim(row.node, u) && next.insert(row.node) {
                        *found += 1;
                    }
                    ControlFlow::Break(())
                })?;
                now.clear();
                self.flip = !self.flip;
                let shrunk = found < len && found <= u64::from(out.nodes()) / BETA;
                self.len = found;
                if found == 0 || shrunk {
                    // As GAP's BFS: the next step pushes, and the entries of the steps
                    // that pulled are not taken from the unexplored ones.
                    self.pulling = false;
                    self.scout = 1;
                }
            }
            _ => {
                let next = &*next;
                let (scout, found) =
                    out.frontier_set(now, len, |(scout, found): &mut Push, row, _| {
                        for &v in row.list {
                            if open(v) && claim(v, row.node) && next.insert(v) {
                                *scout += u64::from(out.degree(v));
                                *found += 1;
                            }
                        }
                    })?;
                self.flip = !self.flip;
                self.unexplored = self.unexplored.saturating_sub(self.scout);
                self.scout = scout;
                self.len = found;
            }
        }
        Ok(())
    }
}
