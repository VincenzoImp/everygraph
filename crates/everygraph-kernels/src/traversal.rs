// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Breadth-first traversals: direction-optimizing BFS from one source, and
//! bit-parallel BFS from batches of sources. Weighted distances are in
//! [`crate::sssp`].
//!
//! Both follow the out-lists of a directed graph, or the lists of an undirected one.
//! A kept loop is never a step (`docs/spec/graph-semantics.md` § 5). Distances are the
//! unique hop counts, so they do not depend on the order in which racing updates land;
//! parents are chosen by a rule on the distances alone (§ 2.12 of `docs/api-sketch.md`).

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use everygraph_core::{Memory, NodeArray, SegVec, par, usize_of};

use crate::edge_map::{
    EdgeMap, Error, Node, PerNode, Reduce, Source, Traversal, one_segment, one_segment_mut,
};

mod entry;
pub(crate) use entry::ENTRY;

/// The distance and parent of a node that is not reached.
pub const UNREACHED: u32 = u32::MAX;

/// Nodes per task of the per-node passes outside the drivers.
const GRAIN: NonZeroUsize = NonZeroUsize::new(4096).expect("non-zero");

/// The parameters of [`bfs`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Bfs {
    /// Stop at this distance; `None`: go as far as the graph goes.
    pub max_hops: Option<u32>,
    /// Compute the parent of every reached node.
    pub parents: bool,
}

/// The result of [`bfs`].
#[derive(Debug)]
pub struct Hops {
    /// Hops from the source; [`UNREACHED`] where it is not reached.
    pub distance: NodeArray<u32>,
    /// With [`Bfs::parents`]: the smallest node one hop closer to the source with an
    /// edge to the node; [`UNREACHED`] at the source and where it is not reached. A
    /// bottom-up step takes the first such node of the node's in-list, so the in-lists
    /// must be in increasing order, as those of every graph file are
    /// (`docs/spec/eg-adjacency.md` § 1).
    pub parent: Option<NodeArray<u32>>,
}

/// Hop distances from `source` by direction-optimizing BFS (Beamer, SC'12), along the
/// lists of `out`: a [`Traversal`], which pulls along `inn` (the in-lists of a directed
/// graph, or `out` itself on an undirected one) when its frontier is large. Without
/// `inn` every step pushes. The two plans share their brand ([`EdgeMap::with_pair`]).
///
/// Parents are found during the search (GAP's design, with the rule of
/// `docs/api-sketch.md` § 2.12): a top-down step keeps the smallest frontier node that
/// reaches a node, by an atomic minimum; a bottom-up step stops at the first frontier
/// node of the in-list.
///
/// The state has a size that the node count alone sets, made before the search: the
/// distances and the parents (4 bytes a node each) and two node sets, the frontier and
/// the next nodes. A top-down step holds its tasks besides, for the length of the step.
/// The result is the distances and the parents themselves.
///
/// # Errors
///
/// From the plans' sources, or the state does not fit in the budget;
/// [`Error::Argument`] if `source` is not a node; [`Error::Invalid`] if `inn` has
/// another number of entries than `out`, so is not the in-lists of the same graph.
pub fn bfs<'g, S: Source>(
    out: &EdgeMap<'_, 'g, S>,
    inn: Option<&EdgeMap<'_, 'g, S>>,
    source: u32,
    p: &Bfs,
    memory: &Memory,
) -> Result<Hops, Error> {
    let n = out.nodes();
    let source = out
        .node(source)
        .ok_or(Error::Argument("bfs source: not a node"))?;
    if inn.is_some_and(|inn| inn.source().entries() != out.source().entries()) {
        return Err(Error::Invalid(
            "bfs: in-lists with another number of entries",
        ));
    }
    // Made before the search, so that a budget too small for them refuses before the
    // work: the distances, the parents, and the frontier.
    let mut depth = unreached(n, memory)?;
    let mut parent = if p.parents {
        Some(unreached(n, memory)?)
    } else {
        None
    };
    let mut walk = Traversal::new(out, inn, memory)?;
    let at = out.per_node(AtomicU32::from_mut_slice(one_segment_mut(&mut depth)?))?;
    let up = match &mut parent {
        Some(parent) => Some(out.per_node(AtomicU32::from_mut_slice(one_segment_mut(parent)?))?),
        None => None,
    };
    at[source].store(0, Relaxed);
    let max_hops = p.max_hops.unwrap_or(u32::MAX - 1);
    walk.start(&[source]);
    let mut level = 0;
    while !walk.is_empty() && level < max_hops {
        level += 1;
        let rule = Claim { at, up, level };
        walk.step(|v| rule.open(v), |v, u| rule.claim(v, u))?;
    }
    Ok(Hops {
        distance: depth,
        parent,
    })
}

/// The claim rule of one step of [`bfs`]: the step that reaches the nodes at distance
/// `level`.
#[derive(Clone, Copy)]
struct Claim<'a, 'g> {
    /// The distances.
    at: PerNode<'a, 'g, AtomicU32>,
    /// With parents: the parents.
    up: Option<PerNode<'a, 'g, AtomicU32>>,
    level: u32,
}

impl<'g> Claim<'_, 'g> {
    /// Whether `v` may still be claimed: it is not reached, or, with parents, this step
    /// reached it. So every frontier node with an edge to it offers itself, and the
    /// smallest stays: the parent does not depend on which claim lands first.
    fn open(&self, v: Node<'g>) -> bool {
        let open_from = if self.up.is_some() {
            self.level
        } else {
            UNREACHED
        };
        self.at[v].load(Relaxed) >= open_from
    }

    /// The frontier node `u` offers itself to the open node `v`: true for the one call
    /// that reaches `v`. With parents, the parent of `v` becomes `u` if `u` is smaller.
    fn claim(&self, v: Node<'g>, u: Node<'g>) -> bool {
        // Without parents, `open` has just seen `v` unreached.
        let won = (self.up.is_none() || self.at[v].load(Relaxed) == UNREACHED)
            && self.at[v]
                .compare_exchange(UNREACHED, self.level, Relaxed, Relaxed)
                .is_ok();
        if let Some(up) = &self.up {
            if up[v].load(Relaxed) > u.get() {
                up[v].fetch_min(u.get(), Relaxed);
            }
        }
        won
    }
}

/// `n` cells holding [`UNREACHED`], reserved against `memory`.
fn unreached(n: u32, memory: &Memory) -> Result<NodeArray<u32>, Error> {
    Ok(NodeArray::try_from_fn(
        memory,
        "bfs state",
        usize_of(n),
        |_| UNREACHED,
    )?)
}

/// Sources per batch of [`multi_bfs`]: the bits of a word.
pub const BATCH: usize = 64;

/// The result of [`multi_bfs`].
#[derive(Debug)]
pub struct MultiHops {
    /// The number of nodes at distance `d` from source `k`, at `d · sources + k`, for `d`
    /// up to the largest distance from any source.
    levels: SegVec<u64>,
    sources: usize,
    /// Per node: the sum of its distances from the sources that reach it.
    pub distance_sum: NodeArray<u64>,
    /// Per node: the number of sources that reach it.
    pub reached: NodeArray<u32>,
}

impl MultiHops {
    /// The levels: one more than the largest distance from any source, or none without
    /// sources.
    #[must_use]
    pub fn levels(&self) -> usize {
        self.levels.len().checked_div(self.sources).unwrap_or(0)
    }

    /// The number of nodes at distance `d` from source `k`; `None` past the levels or
    /// the sources.
    #[must_use]
    pub fn count(&self, d: usize, k: usize) -> Option<u64> {
        let at = d.checked_mul(self.sources)?.checked_add(k)?;
        (k < self.sources).then(|| self.levels.get(at).copied())?
    }
}

/// One count per source of a batch, added lane by lane.
#[derive(Clone, Copy)]
struct PerSource([u64; BATCH]);

impl Reduce for PerSource {
    const ZERO: Self = Self([0; BATCH]);
    fn add(mut self, other: Self) -> Self {
        for (a, b) in self.0.iter_mut().zip(other.0) {
            *a += b;
        }
        self
    }
}

/// Hop distances from many sources at once, by bit-parallel BFS (Then et al., VLDB
/// 2014): batches of [`BATCH`] sources, one bit per source in a word per node. Each step
/// pulls along `inn` (the in-lists of a directed graph, the lists of an undirected one):
/// a node takes the frontier bits of its in-neighbours that it has not seen. Every node
/// writes only its own words, and the counts are integers, so the result does not depend
/// on the schedule.
///
/// For sampled centralities and diameter estimates: per source, the nodes at each
/// distance; per node, its summed distance and the sources that reach it. A step scans
/// every node that some source of the batch has not reached, so on a graph of large
/// diameter the cost is about `diameter × n` per batch.
///
/// # Errors
///
/// From the plan's source, or the state does not fit in the budget;
/// [`Error::Argument`] if a source is not a node.
pub fn multi_bfs<S: Source>(
    inn: &EdgeMap<'_, '_, S>,
    sources: &[u32],
    max_hops: Option<u32>,
    memory: &Memory,
) -> Result<MultiHops, Error> {
    let n = usize_of(inn.nodes());
    let max_hops = max_hops.unwrap_or(u32::MAX);
    let mut distance_sum = NodeArray::try_from_fn(memory, "distance sums", n, |_| 0)?;
    let mut reached = NodeArray::try_from_fn(memory, "sources reached", n, |_| 0)?;
    let mut levels = SegVec::new(memory, "hop counts");
    let seen = NodeArray::try_from_fn(memory, "seen bits", n, |_| AtomicU64::new(0))?;
    let mut frontier = NodeArray::try_from_fn(memory, "frontier bits", n, |_| 0_u64)?;
    let mut next = NodeArray::try_from_fn(memory, "next bits", n, |_| 0_u64)?;
    for (b, batch) in sources.chunks(BATCH).enumerate() {
        let first = b * BATCH;
        for segment in seen.segments() {
            par::for_each_range(segment.len(), GRAIN, |r| {
                segment[r].iter().for_each(|w| w.store(0, Relaxed));
            });
        }
        let at = inn.per_node(one_segment(&seen)?)?;
        frontier.fill(0);
        next.fill(0);
        let full = u64::MAX >> (BATCH - batch.len());
        for (k, &s) in batch.iter().enumerate() {
            let v = inn.node(s).ok_or(Error::Argument(
                "multi-source bfs: a source that is not a node",
            ))?;
            at[v].fetch_or(1 << k, Relaxed);
            frontier[v.index()] |= 1 << k;
        }
        add_level(
            &mut levels,
            sources.len(),
            0,
            first,
            &[1; BATCH][..batch.len()],
        )?;
        let mut level = 0;
        while level < max_hops {
            level += 1;
            let f = inn.per_node(one_segment(&frontier)?)?;
            let out = (
                one_segment_mut(&mut next)?,
                one_segment_mut(&mut distance_sum)?,
            );
            // A node left out keeps an older word in `next`; its bits reached all its
            // out-neighbours two or more steps ago, so they find nothing new there.
            let counts = inn.scan(
                out,
                |v| at[v].load(Relaxed) != full,
                |c: &mut PerSource, (next, sum), i, row, _| {
                    let seen = at[row.node].load(Relaxed);
                    let new = row.list.iter().fold(0, |x, &u| x | f[u]) & !seen;
                    next[i] = new;
                    if new != 0 {
                        at[row.node].store(seen | new, Relaxed);
                        sum[i] += u64::from(level) * u64::from(new.count_ones());
                        let mut bits = new;
                        while bits != 0 {
                            c.0[bits.trailing_zeros() as usize] += 1;
                            bits &= bits - 1;
                        }
                    }
                },
            )?;
            if counts.0.iter().all(|&c| c == 0) {
                break;
            }
            add_level(
                &mut levels,
                sources.len(),
                usize_of(level),
                first,
                &counts.0[..batch.len()],
            )?;
            std::mem::swap(&mut frontier, &mut next);
        }
        inn.vertices(one_segment_mut(&mut reached)?, |(): &mut (), r, i, v, _| {
            r[i] += at[v].load(Relaxed).count_ones();
        })?;
    }
    Ok(MultiHops {
        levels,
        sources: sources.len(),
        distance_sum,
        reached,
    })
}

/// Writes the counts of the batch starting at source `first` into level `d` of the
/// counts of `sources` sources, adding the level, with no node at that distance from
/// the other sources, if it is the first at that distance. Levels come in order.
fn add_level(
    levels: &mut SegVec<u64>,
    sources: usize,
    d: usize,
    first: usize,
    counts: &[u64],
) -> Result<(), Error> {
    while levels.len() < (d + 1) * sources {
        levels.try_push(0)?;
    }
    for (k, &count) in counts.iter().enumerate() {
        levels[d * sources + first + k] = count;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge_map::{Raw, Settings};

    /// The rule without a race: a later, smaller frontier node replaces the parent of a
    /// node reached in the same step, a larger one does not, and the node is closed in
    /// the next step. Without parents, the first claim closes the node.
    #[test]
    fn the_smallest_frontier_node_is_the_parent() {
        let memory = Memory::unlimited();
        let offsets = [0_u64; 11];
        let csr = Raw::new(&offsets, &[]).unwrap();
        EdgeMap::with(&csr, &memory, Settings::default(), |plan| {
            let node = |id| plan.node(id).unwrap();
            let (v, w) = (node(5), node(6));
            let at: Vec<AtomicU32> = (0..10).map(|_| AtomicU32::new(UNREACHED)).collect();
            let up: Vec<AtomicU32> = (0..10).map(|_| AtomicU32::new(UNREACHED)).collect();
            let (at, up) = (plan.per_node(&at).unwrap(), plan.per_node(&up).unwrap());
            let step = |level| Claim {
                at,
                up: Some(up),
                level,
            };
            assert!(step(2).open(v));
            assert!(step(2).claim(v, node(7)));
            assert_eq!((at[v].load(Relaxed), up[v].load(Relaxed)), (2, 7));
            assert!(step(2).open(v));
            assert!(!step(2).claim(v, node(3)));
            assert!(!step(2).claim(v, node(4)));
            assert_eq!((at[v].load(Relaxed), up[v].load(Relaxed)), (2, 3));
            assert!(!step(3).open(v));

            let hops = Claim {
                at,
                up: None,
                level: 2,
            };
            assert!(hops.open(w) && hops.claim(w, node(7)));
            assert!(!hops.open(w));
            assert_eq!(at[w].load(Relaxed), 2);
        });
    }
}
