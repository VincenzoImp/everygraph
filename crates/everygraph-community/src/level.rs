// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The steps of one level of Leiden: strengths, local moving, refinement, and the split
//! of disconnected communities.
//!
//! # Weights
//!
//! Every weight is an integer in the units of the adjacency matrix `A` of
//! `docs/spec/graph-semantics.md` § 3: an entry to another node holds `A[u][v]`, an
//! entry of a node to itself holds `A[v][v]` = twice the loop's weight. At level 0 the
//! graph is unweighted (1 per entry, 2 per kept loop) or its real weights are scaled to
//! integers (`crate::weights`). At coarser levels each entry holds the sum of `A`
//! between two communities, and the diagonal entry the sum inside one. So every sum
//! here (strengths, community volumes, quotient weights) is exact in any order
//! (`docs/research/README.md` N1), and the deterministic result does not depend on
//! threads, chunking or the source. Gains are `f64` expressions of these exact
//! integers.
//!
//! # Objectives
//!
//! The gain of moving `u` into community `D` is `A[u][D] − γ·c·m_u·M_D`, in the units
//! of `A`: `m` is a node's mass and `M` its community's, `c` the coefficient of
//! [`Ctx`]. For modularity the mass is the strength and `c = 1/2W`; for the Constant
//! Potts Model the mass is the node count and `c = 2^s`, the scale of the weights.
//! Directed modularity (Leicht and Newman 2008) adds `γ·c·d_u·D_D`, where `d = s⁺ − s⁻`
//! is a node's skew and `D` its community's: with `k = s⁺ + s⁻`,
//! `s⁺_u·S⁻_D + s⁻_u·S⁺_D = (k_u·K_D − d_u·D_D) / 2`.
//!
//! # Deterministic mode
//!
//! A sweep visits the nodes in sub-rounds; their count per level is
//! `clamp(next_pow2(m / 65,536), 4, 1,024)` (`lab/m1-04-det-leiden-scaling`, rule L64k).
//! In local moving a sub-round is drawn from the seed for each block of nodes: a run of
//! consecutive nodes that holds about `E` entries of positive weight, cut at the
//! multiples of `E` of the prefix sums of those entries ([`block_shift`] gives `E`). So
//! a sub-round reads whole runs of lists, and a sweep reads each list once, whatever the
//! source (ADR 0015, "Amendment"). In refinement a sub-round is drawn for each node. In
//! a sub-round every node decides against the state frozen at its start; the moves are
//! then committed with commutative integer updates. A sub-round of fewer than 1,024
//! nodes runs on the calling thread.
//!
//! Neighbours in one block decide together, and pairs of their moves can undo each
//! other: one node goes from `C` to `D` while another goes from `D` to `C`. Swap
//! prevention (after Krause et al. 2025, § 6) keeps, in such a sub-round, only the
//! direction whose moves gain more in total (on a tie, the moves to the smaller label)
//! and cancels the others: such a node stays, stays active, and its gain does not
//! count. Two singletons never swap either: one only joins the other if the other's
//! label is smaller.
//!
//! What this rests on and what it does not promise. The gains are fixed-point integers
//! of at least 0 ([`Gain`]), added with saturation, so a pair's total does not depend on
//! the order of its moves. A CPM gain has no bound: when both totals of a pair saturate,
//! the tie falls to the label rule. Only cycles of two communities are prevented; longer
//! cycles (`C` to `D` to `E` to `C`) are not. A node woken by a move that is then
//! cancelled stays woken: the cancelled node stays active, so its neighbourhood is looked
//! at again either way. Local moving ends by the tolerance or after [`MAX_SWEEPS`], and a
//! sweep may end with cancelled nodes still active.
//!
//! Here `m` is the number of nodes with an entry of positive weight, and every draw is
//! counted by a node's place among them ([`Ranks`]) or by its block, cut from the
//! entries of positive weight alone: a node without one never moves and no node joins
//! it. A zero weight is no edge: the blocks do not count it, local moving and refinement
//! skip a candidate with no weight to it, the stopping rule counts a node with no
//! positive weight to another as alone, and the split into connected components follows
//! only entries of positive weight. Ties go by the draws of the labels, then by the
//! labels' order, and a community starts named by its smallest node. So the result does
//! not depend on the nodes without an entry, nor on the ids beyond their order: a view
//! as a mask over its graph and the same view materialized give the same communities
//! (DESIGN D14).
//!
//! # Fast mode
//!
//! A sweep visits blocks of 64 consecutive ids in a seeded random order and applies
//! each move at once; the heavy nodes are visited after it by one thread ([`heavy`]).
//! Its result depends on the schedule. A node may also decide on a neighbour's old
//! community and miss the wake-up of that neighbour's move (its flag is cleared while
//! the neighbour writes): like the other races of the mode, a cost in quality, and the
//! sweep can stop while such a node still has a move.

use std::num::NonZeroUsize;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64};

use everygraph_core::rng::{Purpose, draw, unit_f64};
use everygraph_core::{Memory, MemoryKind, NodeArray, Reservation, math, par};
use everygraph_format::adjacency::AdjacencyEvents;
use everygraph_kernels::edge_map::{
    Error, Node, NodeCells, Plan, Reduce, Row, Source, Worker, all, ids,
};

use crate::array::{GRAIN, Whole, array, settled};
use crate::leiden::{Mode, Objective, Options, Refinement};
use crate::table::{Lent, Table, Tables};
use crate::weights::{power_of_two, quantize};

/// Sweeps of local moving per level, at most.
const MAX_SWEEPS: u32 = 20;
/// Sub-rounds with fewer nodes run on the calling thread.
const SERIAL: usize = 1024;
/// A node is heavy when its strength is above `2W / HEAVY` ([`heavy`]).
const HEAVY: u64 = 1000;
/// Gains are added as fixed-point integers with this unit, 2^-50: exact in any order.
const GAIN_SCALE: f64 = 1_125_899_906_842_624.0;
/// Ids per block of the fast mode's visiting order (ADR 0015).
const ORDER_BLOCK: u32 = 64;
/// A block of local moving's schedule holds at most `2^MAX_BLOCK_SHIFT` entries
/// ([`block_shift`]).
const MAX_BLOCK_SHIFT: u32 = 14;
/// A block holds at most `1 / BLOCKS_PER_ROUND` of the entries of an average sub-round
/// ([`block_shift`]). A choice, not a measurement: `m4-12-performance-pass` measures 8,
/// 32 and 128.
const BLOCKS_PER_ROUND: u64 = 32;
/// Nodes per task when a sub-round's nodes are taken or its moves committed: a
/// sub-round of 1,024 nodes or more is spread over every thread.
const ROUND_GRAIN: NonZeroUsize = NonZeroUsize::new(1 << 10).expect("non-zero");
/// Nodes per block of [`Options::read_ahead`].
const AHEAD_BLOCK: usize = 256;
/// Nodes per window of a frontier driven with read-ahead.
const AHEAD_WINDOW: usize = 64 * AHEAD_BLOCK;

/// The weights of a level's entries, in the units of `A`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Weights<'a> {
    /// 1 per entry and 2 per loop: level 0, an unweighted graph.
    Unit,
    /// One value per entry: a quotient graph in memory.
    Entries(&'a [u64]),
    /// Real weights, one per entry (`crate::weights`): `A` = `round(w·unit)`, twice that
    /// for a loop.
    Scaled { w: &'a [f64], unit: f64 },
    /// The undirected projection of a directed graph (`crate::weights`): `A[u][v]` =
    /// `round(out·unit) + round(inn·unit)`.
    Directed {
        out: &'a [f64],
        inn: &'a [f64],
        unit: f64,
    },
    /// A stored quotient graph, whose entries hold their weight as events: `w(p)`
    /// events, so `A` is that and twice that for a loop. Checked whole before use.
    Events(&'a AdjacencyEvents<'a>),
}

impl Weights<'_> {
    /// Calls `f(v, A[u][v])` for each entry of `row`, where `u = row.node`.
    #[inline(always)]
    pub(crate) fn each<'g>(self, row: &Row<'_, 'g>, mut f: impl FnMut(Node<'g>, u64)) {
        match self {
            Self::Unit => {
                for &v in row.list {
                    f(v, if v == row.node { 2 } else { 1 });
                }
            }
            Self::Entries(w) => {
                for (&v, &x) in row.list.iter().zip(&w[row.entries()]) {
                    f(v, x);
                }
            }
            Self::Scaled { w, unit } => {
                for (&v, &x) in row.list.iter().zip(&w[row.entries()]) {
                    let a = quantize(x, unit);
                    f(v, if v == row.node { 2 * a } else { a });
                }
            }
            Self::Directed { out, inn, unit } => {
                let r = row.entries();
                for ((&v, &o), &i) in row.list.iter().zip(&out[r.clone()]).zip(&inn[r]) {
                    f(v, quantize(o, unit) + quantize(i, unit));
                }
            }
            Self::Events(events) => {
                for (&v, e) in row.list.iter().zip(row.first_entry..) {
                    let r = events.event_range(e).expect("the events were checked");
                    let x = r.end - r.start;
                    // A reader refuses a stored quotient of 2^62 events or more
                    // (`hierarchy::check`): its sums never reach 2^64.
                    f(
                        v,
                        if v == row.node {
                            x.saturating_mul(2)
                        } else {
                            x
                        },
                    );
                }
            }
        }
    }
}

/// A level's graph: its plan, its weights, its strengths, and its nodes' masses and
/// skews (see "Objectives").
pub(crate) struct Graph<'a, 's, 'g, S: Source> {
    pub(crate) plan: &'a Plan<'s, 'g, S>,
    pub(crate) w: Weights<'a>,
    pub(crate) k: &'a [u64],
    mass: &'a [u64],
    skew: Option<&'a [i64]>,
    entries: Option<&'a [u32]>,
}

impl<S: Source> Clone for Graph<'_, '_, '_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Source> Copy for Graph<'_, '_, '_, S> {}

impl<'a, 's, 'g, S: Source> Graph<'a, 's, 'g, S> {
    pub(crate) fn new(plan: &'a Plan<'s, 'g, S>, w: Weights<'a>, k: &'a Strengths) -> Self {
        Self {
            plan,
            w,
            k: k.of.whole(),
            mass: k.mass(),
            skew: k.skew.as_ref().map(Whole::whole),
            entries: k.entries.as_ref().map(Whole::whole),
        }
    }

    /// The entries of positive weight of node `v`.
    fn entries(&self, v: u32) -> u64 {
        match self.entries {
            Some(e) => u64::from(e[v as usize]),
            None => u64::from(self.plan.degree(node(self.plan, v))),
        }
    }

    /// The node of id `v`: a community label is always one.
    fn node(&self, v: u32) -> Node<'g> {
        node(self.plan, v)
    }
}

/// Where a step runs: the options, the graph's total weight, the objective's
/// coefficient and the position of the level in the run. The last three name every
/// random draw (`everygraph_core::rng`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ctx<'o> {
    pub(crate) options: &'o Options,
    /// The sum of all strengths, `2W`.
    pub(crate) total: u64,
    /// `c` of "Objectives": `1 / 2W` for modularity, `2^s` for the Constant Potts Model.
    pub(crate) coefficient: f64,
    /// The scale `s` of the weights (`crate::weights`).
    pub(crate) weight_scale: Option<i32>,
    pub(crate) level: u32,
    pub(crate) iteration: u32,
    /// 0 for the passes of an iteration, 1 for its prolongation.
    pub(crate) stage: u32,
    pub(crate) coarsening: crate::leiden::Coarsening,
}

impl Ctx<'_> {
    fn det(&self) -> bool {
        self.options.mode == Mode::Deterministic
    }

    fn inv_total(&self) -> f64 {
        1.0 / self.total as f64
    }

    /// `2^-s`: one unit of `A` in the units of the input's weights.
    fn weight_unit(&self) -> f64 {
        self.weight_scale.map_or(1.0, |s| power_of_two(-s))
    }

    fn counter(&self, entity: u32) -> [u32; 4] {
        [entity, self.level, self.iteration, self.stage]
    }
}

/// Whether label `a` goes before label `b` as a candidate of equal value, for a node
/// whose draw is `mine`: by the labels' draws in `salt`, then by their order. A total
/// order that changes with the seed and not with the ids (module documentation).
fn before(salt: &[u32], mine: u32, a: u32, b: u32) -> bool {
    let key = |x: u32| (salt[x as usize] ^ mine).wrapping_mul(0x9E37_79B1);
    (key(a), a) < (key(b), b)
}

/// Nodes per block of [`Ranks`].
const RANK_BLOCK: NonZeroUsize = NonZeroUsize::new(1 << 16).expect("non-zero");

/// The nodes of a level with an entry of positive weight (a positive strength), numbered
/// from 0 in id order: the counter of every draw.
pub(crate) struct Ranks<'k> {
    k: &'k [u64],
    /// The number of the first such node of each block of [`RANK_BLOCK`] nodes, and
    /// the count after the last block.
    starts: Vec<u32>,
}

impl<'k> Ranks<'k> {
    pub(crate) fn new(k: &'k [u64]) -> Self {
        let counts = par::map_ranges(k.len(), RANK_BLOCK, |r| {
            let c = k[r].iter().filter(|&&s| s > 0).count();
            u32::try_from(c).expect("a node count")
        });
        let starts = std::iter::once(0)
            .chain(counts.iter().scan(0, |at, &c| {
                *at += c;
                Some(*at)
            }))
            .collect();
        Self { k, starts }
    }

    /// How many nodes have an entry.
    pub(crate) fn count(&self) -> u32 {
        *self.starts.last().expect("never empty")
    }

    fn blocks(&self) -> usize {
        self.starts.len() - 1
    }

    /// Calls `f(v, r)` for each node `v` with an entry in block `b`, in order, where
    /// `r` is its number.
    fn each(&self, b: usize, mut f: impl FnMut(u32, u32)) {
        let first = b * RANK_BLOCK.get();
        let nodes = first..(first + RANK_BLOCK.get()).min(self.k.len());
        let mut r = self.starts[b];
        for (v, &s) in nodes.clone().zip(&self.k[nodes]) {
            if s > 0 {
                f(u32::try_from(v).expect("a node id"), r);
                r += 1;
            }
        }
    }

    /// One value per node: `f(r)` for the node of number `r`, `T::default()` for a node
    /// without an entry.
    fn column<T: Copy + Default + Send + Sync>(
        &self,
        memory: &Memory,
        purpose: &'static str,
        f: impl Fn(u32) -> T + Sync,
    ) -> Result<NodeArray<T>, Error> {
        let mut out = array(memory, purpose, self.k.len(), |_| T::default())?;
        par::for_each_chunk_mut(out.whole_mut(), RANK_BLOCK, |first, chunk| {
            self.each(first / RANK_BLOCK, |v, r| {
                chunk[v as usize - first] = f(r);
            });
        });
        Ok(out)
    }
}

/// The gains of a sweep as a fixed-point integer, added with saturation: exact in any
/// order. For modularity a move's claimed gain is positive and at most
/// `2(1 + γ)·k_u / 2W`, so a sweep's gains add to at most `2(1 + γ)`, below 2^64 in
/// these units for the resolutions `leiden` accepts; a CPM gain has no such bound.
#[derive(Clone, Copy, Debug)]
struct Gain(u64);

impl Gain {
    fn of(gain: f64) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "positive; saturates at 2^64 - 1"
        )]
        let units = (gain * GAIN_SCALE) as u64;
        Self(units)
    }
}

impl Reduce for Gain {
    const ZERO: Self = Self(0);
    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

/// `x` as a float. Every weight sum is below 2^62 (`strengths`), so the signed
/// conversion is exact in range, and it is one instruction where the unsigned one is
/// several.
#[inline]
fn real(x: u64) -> f64 {
    #[expect(clippy::cast_possible_wrap, reason = "below 2^62")]
    let x = x as i64;
    signed(x)
}

/// `x` as a float, rounded to nearest: a skew or a cut, below 2^62 in magnitude.
#[inline]
fn signed(x: i64) -> f64 {
    x as f64
}

/// The node of id `v` of a plan: a community label is always one.
fn node<'g, S: Source>(plan: &Plan<'_, 'g, S>, v: u32) -> Node<'g> {
    plan.node(v).expect("a community label is a node")
}

/// Strengths `s(v)` of a level, their sum `2W`, and the nodes without a positive weight to
/// a node other than themselves: they stay alone at every level, so the stopping test
/// leaves them out.
/// Also the masses when they are not the strengths, and the skews of directed modularity
/// (see "Objectives").
pub(crate) struct Strengths {
    pub(crate) of: NodeArray<u64>,
    pub(crate) total: u64,
    pub(crate) alone: u32,
    /// The node counts, for the Constant Potts Model.
    pub(crate) mass: Option<NodeArray<u64>>,
    pub(crate) skew: Option<NodeArray<i64>>,
    /// The entries of positive weight of each node; `None` where every entry has a
    /// positive weight, so they are its degree.
    pub(crate) entries: Option<NodeArray<u32>>,
}

impl Strengths {
    pub(crate) fn mass(&self) -> &[u64] {
        self.mass.as_ref().unwrap_or(&self.of).whole()
    }

    /// `next`, the strengths of the quotient of the partition `map` (values below
    /// `count`), with the summed masses and skews of its communities.
    pub(crate) fn above<S: Source>(
        &self,
        plan: &Plan<'_, '_, S>,
        memory: &Memory,
        map: &[u32],
        count: u32,
        mut next: Strengths,
    ) -> Result<Strengths, Error> {
        let count = count as usize;
        if let Some(m) = &self.mass {
            let sums = array(memory, "community masses", count, |_| AtomicU64::new(0))?;
            let cells = sums.whole();
            plan.vertices((), |(): &mut (), (), _, v, _| {
                cells[map[v.index()] as usize].fetch_add(m[v.index()], Relaxed);
            })?;
            let load = |x: &AtomicU64| x.load(Relaxed);
            next.mass = Some(settled(memory, "community masses", &sums, load)?);
        }
        if let Some(d) = &self.skew {
            let sums = array(memory, "community skews", count, |_| AtomicI64::new(0))?;
            let cells = sums.whole();
            plan.vertices((), |(): &mut (), (), _, v, _| {
                cells[map[v.index()] as usize].fetch_add(d[v.index()], Relaxed);
            })?;
            let load = |x: &AtomicI64| x.load(Relaxed);
            next.skew = Some(settled(memory, "community skews", &sums, load)?);
        }
        Ok(next)
    }
}

/// The strengths of a level; for the Constant Potts Model also the node counts, and
/// with `use_direction` the skews of the directed weights `w`.
pub(crate) fn strengths<S: Source>(
    plan: &Plan<'_, '_, S>,
    memory: &Memory,
    w: Weights<'_>,
    options: &Options,
) -> Result<Strengths, Error> {
    let n = plan.nodes() as usize;
    let mut of = array(memory, "strengths", n, |_| 0_u64)?;
    let weighted = !matches!(w, Weights::Unit);
    let mut entries = array(
        memory,
        "positive entries",
        if weighted { n } else { 0 },
        |_| 0,
    )?;
    let positives = AtomicU32::from_mut_slice(entries.whole_mut());
    let (total, alone): (u64, u32) = plan.scan(
        of.whole_mut(),
        all,
        |acc: &mut (u64, u32), out, i, row, _| {
            let (mut s, mut others, mut positive) = (0, false, 0);
            w.each(&row, |v, x| {
                s += x;
                others |= v != row.node && x > 0;
                positive += u32::from(x > 0);
            });
            out[i] = s;
            if weighted {
                positives[row.node.index()].store(positive, Relaxed);
            }
            *acc = acc.add((s, u32::from(!others)));
        },
    )?;
    if total >= 1 << 62 {
        return Err(Error::Invalid("total weight of 2^62 or more"));
    }
    let mass = match options.objective {
        Objective::Modularity => None,
        Objective::Cpm => Some(array(memory, "node counts", n, |_| 1_u64)?),
    };
    let skew = match w {
        Weights::Directed { out, inn, unit } if options.use_direction => {
            let mut skew = array(memory, "skews", n, |_| 0_i64)?;
            plan.scan(skew.whole_mut(), all, |(): &mut (), d, i, row, _| {
                let sum = |c: &[f64]| -> i64 {
                    let s: u64 = c[row.entries()].iter().map(|&x| quantize(x, unit)).sum();
                    i64::try_from(s).expect("below 2^62")
                };
                d[i] = sum(out) - sum(inn);
            })?;
            Some(skew)
        }
        _ => None,
    };
    Ok(Strengths {
        of,
        total,
        alone,
        mass,
        skew,
        entries: weighted.then_some(entries),
    })
}

/// The local-moving state of a level: each node's community, and per community its
/// mass, its skew (directed modularity) and (deterministic mode) its size.
pub(crate) struct Moving<'g> {
    pub(crate) comm: NodeCells<'g>,
    /// Each node's draw for its ties, made once per level.
    salt: NodeArray<u32>,
    pub(crate) sigma: NodeArray<AtomicU64>,
    delta: NodeArray<AtomicI64>,
    size: NodeArray<AtomicU32>,
    active: NodeArray<AtomicBool>,
}

impl<'g> Moving<'g> {
    /// Every node in the community of `bound` (its own when `None`), named by its
    /// smallest node, and every node active.
    pub(crate) fn new<S: Source>(
        plan: &Plan<'_, 'g, S>,
        memory: &Memory,
        k: &Strengths,
        ranks: &Ranks<'_>,
        bound: Option<&[u32]>,
        ctx: &Ctx<'_>,
    ) -> Result<Self, Error> {
        let (n, det) = (plan.nodes() as usize, ctx.det());
        let skews = if k.skew.is_some() { n } else { 0 };
        let delta = array(memory, "community skews", skews, |_| AtomicI64::new(0))?;
        let comm = plan.node_cells(memory)?;
        let salt = ranks.column(memory, "tie draws", |r| {
            let bits = draw(ctx.options.seed, Purpose::LEIDEN_TIE, ctx.counter(r));
            u32::try_from(bits >> 32).expect("32 bits")
        })?;
        let sigma = array(memory, "community volumes", n, |_| AtomicU64::new(0))?;
        let per = if det { n } else { 0 };
        let size = array(memory, "community sizes", per, |_| AtomicU32::new(0))?;
        let active = array(memory, "active nodes", n, |_| AtomicBool::new(true))?;
        if let Some(b) = bound {
            let least = array(memory, "least members", n, |_| AtomicU32::new(u32::MAX))?;
            plan.vertices((), |(): &mut (), (), _, v, _| {
                least[b[v.index()] as usize].fetch_min(v.get(), Relaxed);
            })?;
            plan.vertices((), |(): &mut (), (), _, v, _| {
                let first = least[b[v.index()] as usize].load(Relaxed);
                comm.store(v, node(plan, first), Relaxed);
            })?;
        }
        let st = Self {
            comm,
            salt,
            sigma,
            delta,
            size,
            active,
        };
        st.count(plan, k)?;
        Ok(st)
    }

    /// Adds each node's mass, skew and size to its community's.
    fn count<S: Source>(&self, plan: &Plan<'_, 'g, S>, k: &Strengths) -> Result<(), Error> {
        let det = !self.size.is_empty();
        let (sigma, delta, size) = (self.sigma.whole(), self.delta.whole(), self.size.whole());
        let mass = k.mass();
        plan.vertices((), |(): &mut (), (), _, v, _| {
            let c = self.comm.load(v, Relaxed).index();
            sigma[c].fetch_add(mass[v.index()], Relaxed);
            if let Some(d) = &k.skew {
                delta[c].fetch_add(d[v.index()], Relaxed);
            }
            if det {
                size[c].fetch_add(1, Relaxed);
            }
        })
    }

    /// Replaces the communities by `comm`, and their masses, skews and sizes with them.
    pub(crate) fn relabel<S: Source>(
        &mut self,
        plan: &Plan<'_, 'g, S>,
        k: &Strengths,
        comm: NodeCells<'g>,
    ) -> Result<(), Error> {
        self.comm = comm;
        par::for_each_chunk_mut(self.sigma.whole_mut(), GRAIN, |_, s| {
            s.iter_mut().for_each(|x| *x.get_mut() = 0);
        });
        par::for_each_chunk_mut(self.delta.whole_mut(), GRAIN, |_, s| {
            s.iter_mut().for_each(|x| *x.get_mut() = 0);
        });
        par::for_each_chunk_mut(self.size.whole_mut(), GRAIN, |_, s| {
            s.iter_mut().for_each(|x| *x.get_mut() = 0);
        });
        self.count(plan, k)
    }
}

/// Which nodes a sweep visits, in which order.
pub(crate) enum Schedule {
    /// Deterministic mode: the nodes of sub-round `r` are `ids[starts[r]..starts[r + 1]]`,
    /// increasing.
    Rounds {
        ids: NodeArray<u32>,
        starts: Vec<usize>,
    },
    /// Fast mode: every node, blocks of [`ORDER_BLOCK`] ids in a drawn order.
    Order { ids: NodeArray<u32> },
}

impl Schedule {
    /// The schedule of local moving. The deterministic mode draws a sub-round for each
    /// block of entries (module documentation) and leaves out the nodes without an
    /// entry.
    pub(crate) fn moving<S: Source>(
        g: Graph<'_, '_, '_, S>,
        ranks: &Ranks<'_>,
        memory: &Memory,
        ctx: &Ctx<'_>,
    ) -> Result<Self, Error> {
        if !ctx.det() {
            return Self::order(ranks, memory, ctx);
        }
        let entries = |b: usize| {
            let mut sum = 0;
            ranks.each(b, |v, _| sum += g.entries(v));
            sum
        };
        let sums = par::map_ranges(ranks.blocks(), NonZeroUsize::MIN, |r| {
            r.map(entries).sum::<u64>()
        });
        let starts: Vec<u64> = sums
            .iter()
            .scan(0, |at, &s| {
                let start = *at;
                *at += s;
                Some(start)
            })
            .collect();
        let total: u64 = sums.iter().sum();
        if total >= 1 << 46 {
            return Err(Error::Invalid("Leiden: a level of 2^46 entries or more"));
        }
        let shift = block_shift(total, sub_rounds(ranks));
        Self::drawn(ranks, memory, ctx, Purpose::LEIDEN_ROUND, |b| {
            let mut at = starts[b];
            move |v, _| {
                // Below 2^32: below 64R when `shift` < 14 (`block_shift`), below
                // 2^46 / 2^14 otherwise.
                let block = u32::try_from(at >> shift).expect("below 2^32");
                at += g.entries(v);
                block
            }
        })
    }

    /// The schedule of refinement in the deterministic mode: a sub-round drawn for each
    /// node with an entry. (The fast mode refines in local moving's order.)
    pub(crate) fn refining(
        ranks: &Ranks<'_>,
        memory: &Memory,
        ctx: &Ctx<'_>,
    ) -> Result<Self, Error> {
        Self::drawn(ranks, memory, ctx, Purpose::LEIDEN_REFINE_ROUND, |_| {
            |_, r| r
        })
    }

    /// Sub-rounds drawn by `purpose` for the counter `entity(b)(v, r)` of each node `v`
    /// with an entry, of number `r`, called in order over each block `b` of `ranks`.
    fn drawn<F: FnMut(u32, u32) -> u32>(
        ranks: &Ranks<'_>,
        memory: &Memory,
        ctx: &Ctx<'_>,
        purpose: Purpose,
        entity: impl Fn(usize) -> F + Sync,
    ) -> Result<Self, Error> {
        let mut ids = array(memory, "schedule", ranks.count() as usize, |_| 0_u32)?;
        let rounds = sub_rounds(ranks);
        let bits = 64 - rounds.trailing_zeros();
        let buckets = NonZeroUsize::new(rounds as usize).expect("non-zero");
        let starts = par::scatter(
            memory,
            "sub-rounds",
            ranks.blocks(),
            buckets,
            |b, sink| {
                let mut entity = entity(b);
                ranks.each(b, |v, r| {
                    let x = draw(ctx.options.seed, purpose, ctx.counter(entity(v, r))) >> bits;
                    sink.push(usize::try_from(x).expect("below the round count"), v);
                });
                Ok::<(), Error>(())
            },
            [ids.whole_mut()],
        )?;
        Ok(Self::Rounds { ids, starts })
    }

    /// The fast mode's order: every node, blocks of [`ORDER_BLOCK`] ids in a drawn order.
    fn order(ranks: &Ranks<'_>, memory: &Memory, ctx: &Ctx<'_>) -> Result<Self, Error> {
        let n = u32::try_from(ranks.k.len()).expect("a node count");
        let mut ids = array(memory, "schedule", n as usize, |_| 0_u32)?;
        let whole = n / ORDER_BLOCK;
        let mut blocks: Vec<(u64, u32)> = (0..whole)
            .map(|b| {
                (
                    draw(ctx.options.seed, Purpose::LEIDEN_ORDER, ctx.counter(b)),
                    b,
                )
            })
            .collect();
        blocks.sort_unstable();
        par::for_each_chunk_mut(ids.whole_mut(), GRAIN, |first, chunk| {
            for (i, id) in (first..).zip(chunk) {
                let (b, at) = (i / ORDER_BLOCK as usize, i % ORDER_BLOCK as usize);
                *id = match blocks.get(b) {
                    Some(&(_, block)) => block * ORDER_BLOCK + u32::try_from(at).expect("below 64"),
                    None => u32::try_from(i).expect("an id"),
                };
            }
        });
        Ok(Self::Order { ids })
    }
}

/// The number of sub-rounds of a level of the deterministic mode, from its nodes with an
/// entry (module documentation).
fn sub_rounds(ranks: &Ranks<'_>) -> u32 {
    (ranks.count() / 65_536).next_power_of_two().clamp(4, 1024)
}

/// `log2 E`, for blocks of `E` entries in local moving: at most [`MAX_BLOCK_SHIFT`],
/// and small enough that an average sub-round of a level of `entries` entries draws at
/// least [`BLOCKS_PER_ROUND`] blocks. So a large graph reads runs of `2^14` entries, and
/// a small one, where reads do not matter, decides almost node by node.
fn block_shift(entries: u64, rounds: u32) -> u32 {
    let per_block = entries / (u64::from(rounds) * BLOCKS_PER_ROUND);
    per_block
        .checked_ilog2()
        .map_or(0, |b| b.min(MAX_BLOCK_SHIFT))
}

/// What local moving did.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moved {
    pub(crate) sweeps: u32,
    pub(crate) moves: u64,
    pub(crate) parallel_rounds: u64,
    pub(crate) serial_rounds: u64,
    pub(crate) heavy: u32,
}

/// The nodes of `ids` that pass `keep`, in order, filtered in parallel.
fn take<'g, S: Source>(
    plan: &Plan<'_, 'g, S>,
    tables: &Tables,
    ids: &[u32],
    keep: impl Fn(Node<'g>) -> bool + Send + Sync,
) -> Result<(Vec<Node<'g>>, Reservation), Error> {
    // The parts grow by doubling, each with its old block beside the new one while it
    // moves (3×), then are joined into one copy (1×), which alone stays held.
    let mut held = tables.memory().reserve(
        "frontier",
        MemoryKind::Anonymous,
        (ids.len() as u64).saturating_mul(4 * size_of::<Node<'g>>() as u64),
    )?;
    let parts = par::map_ranges(ids.len(), ROUND_GRAIN, |r| {
        ids[r]
            .iter()
            .filter_map(|&v| plan.node(v))
            .filter(|&v| keep(v))
            .collect::<Vec<_>>()
    });
    let frontier = parts.concat();
    drop(parts);
    held.shrink(held.bytes() - (frontier.len() * size_of::<Node<'g>>()) as u64);
    Ok((frontier, held))
}

/// Runs `body` on the rows of `frontier` and adds up its values. Fewer than [`SERIAL`]
/// nodes run on the calling thread.
fn drive<'g, 't, S: Source, A: Reduce>(
    plan: &Plan<'_, 'g, S>,
    frontier: &[Node<'g>],
    tables: &'t Tables,
    body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, Lent<'t>>) + Sync,
) -> Result<A, Error> {
    let sum = if frontier.len() < SERIAL {
        plan.frontier_serial_with(frontier, || tables.lend(), &body)?
    } else {
        plan.frontier_with(frontier, || tables.lend(), &body)?
    };
    tables.check()?;
    Ok(sum)
}

/// [`drive`], with the source told ahead which lists will be read: before each window
/// of [`AHEAD_WINDOW`] nodes, the nodes not yet announced up to the end of the next
/// window and `ahead - 1` blocks of [`AHEAD_BLOCK`] nodes past it ([`Options::read_ahead`]).
/// So the next window is always read while this one runs. The windows change no result:
/// the bodies read only state that their sub-round does not change.
fn drive_ahead<'g, 't, S: Source, A: Reduce>(
    plan: &Plan<'_, 'g, S>,
    frontier: &[Node<'g>],
    tables: &'t Tables,
    ctx: &Ctx<'_>,
    body: impl Fn(&mut A, Row<'_, 'g>, &mut Worker<'_, 'g, S, Lent<'t>>) + Sync,
) -> Result<A, Error> {
    let ahead = ctx.options.read_ahead as usize;
    if ahead == 0 {
        return drive(plan, frontier, tables, body);
    }
    let list = ids(frontier);
    let (mut sum, mut told) = (A::ZERO, 0);
    for start in (0..frontier.len()).step_by(AHEAD_WINDOW) {
        let end = (start + AHEAD_WINDOW).min(frontier.len());
        let reach = end
            .saturating_add(AHEAD_WINDOW + (ahead - 1) * AHEAD_BLOCK)
            .min(frontier.len());
        if reach > told {
            plan.source().prefetch(&list[told..reach]);
            told = reach;
        }
        sum = sum.add(drive(plan, &frontier[start..end], tables, &body)?);
    }
    Ok(sum)
}

/// Calls `f` on each node of `frontier`, in parallel unless it is small.
fn each<'g>(frontier: &[Node<'g>], f: impl Fn(Node<'g>) + Send + Sync) {
    if frontier.len() < SERIAL {
        frontier.iter().copied().for_each(f);
    } else {
        par::for_each_range(frontier.len(), ROUND_GRAIN, |r| {
            frontier[r].iter().copied().for_each(&f);
        });
    }
}

/// A decision of local moving in the deterministic mode: `node` goes from community
/// `pair >> 32` to community `pair & (2^32 - 1)`, for `gain`.
#[derive(Clone, Copy, Debug)]
struct Move {
    pair: u64,
    node: u32,
    gain: Gain,
}

/// `c << 32 | d`: a move from `c` to `d`, ordered by `c`, then `d`.
fn pair(c: u32, d: u32) -> u64 {
    u64::from(c) << 32 | u64::from(d)
}

/// The communities `(c, d)` of `pair(c, d)`.
fn unpair(p: u64) -> (u32, u32) {
    #[expect(clippy::cast_possible_truncation, reason = "the two halves")]
    ((p >> 32) as u32, p as u32)
}

/// The decisions of a sub-round. Their order depends on the cut of the reduction
/// blocks; they are sorted before use.
struct Moves(Vec<Move>);

impl Reduce for Moves {
    const ZERO: Self = Self(Vec::new());
    fn add(mut self, mut other: Self) -> Self {
        // The longer list takes the shorter one, so an empty sum copies nothing.
        if self.0.len() < other.0.len() {
            std::mem::swap(&mut self, &mut other);
        }
        self.0.append(&mut other.0);
        self
    }
}

/// Commits `moves`, sorted by pair, with swap prevention (module documentation), and
/// returns the gain and the number of the moves made. A cancelled node stays active.
fn commit<'g, S: Source>(g: Graph<'_, '_, 'g, S>, st: &Moving<'g>, moves: &[Move]) -> (Gain, u64) {
    // The gain of each pair's moves; at most one entry per move, within the moves'
    // reservation.
    let mut sums: Vec<(u64, Gain)> = Vec::new();
    for m in moves {
        match sums.last_mut() {
            Some(last) if last.0 == m.pair => last.1 = last.1.add(m.gain),
            _ => sums.push((m.pair, m.gain)),
        }
    }
    let sum = |p: u64| {
        sums.binary_search_by_key(&p, |x| x.0)
            .ok()
            .map(|i| sums[i].1.0)
    };
    let cancelled = |c: u32, d: u32| {
        sum(pair(d, c)).is_some_and(|back| {
            let own = sum(pair(c, d)).unwrap_or(0);
            back > own || (back == own && d > c)
        })
    };
    let apply = |r: std::ops::Range<usize>| {
        let mut done = (Gain::ZERO, 0);
        for m in &moves[r] {
            let (c, d) = unpair(m.pair);
            if cancelled(c, d) {
                st.active[m.node as usize].store(true, Relaxed);
            } else {
                relocate(g, st, node(g.plan, m.node), node(g.plan, d), true);
                done = done.add((m.gain, 1));
            }
        }
        done
    };
    if moves.len() < SERIAL {
        apply(0..moves.len())
    } else {
        par::map_ranges(moves.len(), ROUND_GRAIN, apply)
            .into_iter()
            .fold(<(Gain, u64)>::ZERO, Reduce::add)
    }
}

/// Marks the neighbours of a node that moved as active.
#[inline]
fn wake(active: &[AtomicBool], list: &[Node<'_>]) {
    for &v in list {
        let a = &active[v.index()];
        if !a.load(Relaxed) {
            a.store(true, Relaxed);
        }
    }
}

/// The best move of `row.node` against the current state, and its gain in modularity
/// on that state; `None` to stay.
#[inline]
fn decide<'g, S: Source>(
    g: Graph<'_, '_, 'g, S>,
    row: &Row<'_, 'g>,
    st: &Moving<'g>,
    table: &mut Table,
    ctx: &Ctx<'_>,
) -> Option<(Node<'g>, f64)> {
    let u = row.node;
    let (w, m) = (g.w, g.mass[u.index()]);
    let c = st.comm.load(u, Relaxed).get();
    let (sigma, delta, sizes, salts) = (
        st.sigma.whole(),
        st.delta.whole(),
        st.size.whole(),
        st.salt.whole(),
    );
    w.each(row, |v, x| {
        if v != u {
            table.add(st.comm.load(v, Relaxed).get(), x);
        }
    });
    let gamma = ctx.options.resolution;
    let f = gamma * real(m) * ctx.coefficient;
    let skew = g.skew.map(|s| {
        let su = s[u.index()];
        (su, gamma * signed(su) * ctx.coefficient)
    });
    // The value of `u` in `d` without itself: "Objectives".
    let value_in = |kud: u64, d: u32| {
        let own = d == c;
        let sigma = sigma[d as usize].load(Relaxed);
        let v = real(kud) - f * real(if own { sigma.saturating_sub(m) } else { sigma });
        match skew {
            None => v,
            Some((su, h)) => {
                let delta = delta[d as usize].load(Relaxed);
                v + h * signed(if own { delta - su } else { delta })
            }
        }
    };
    let salt = salts[u.index()];
    let (mut stay, mut best) = (0, None::<(f64, u32)>);
    for (d, kud) in table.entries() {
        if d == c {
            stay = kud;
            continue;
        }
        if kud == 0 {
            continue;
        }
        let value = value_in(kud, d);
        let better =
            best.is_none_or(|(b, bd)| value > b || (value == b && before(salts, salt, d, bd)));
        if better {
            best = Some((value, d));
        }
    }
    let (value, d) = best?;
    let stay = value_in(stay, c);
    if value <= stay {
        return None;
    }
    if ctx.det() && d > c {
        let size = |x: u32| sizes[x as usize].load(Relaxed);
        if size(c) == 1 && size(d) == 1 {
            return None;
        }
    }
    Some((g.node(d), 2.0 * (value - stay) * ctx.inv_total()))
}

/// Moves `u` from its community to `d`.
fn relocate<'g, S: Source>(
    g: Graph<'_, '_, 'g, S>,
    st: &Moving<'g>,
    u: Node<'g>,
    d: Node<'g>,
    det: bool,
) {
    let c = st.comm.load(u, Relaxed);
    let m = g.mass[u.index()];
    let (sigma, delta, size) = (st.sigma.whole(), st.delta.whole(), st.size.whole());
    sigma[c.index()].fetch_sub(m, Relaxed);
    sigma[d.index()].fetch_add(m, Relaxed);
    if let Some(s) = g.skew {
        delta[c.index()].fetch_sub(s[u.index()], Relaxed);
        delta[d.index()].fetch_add(s[u.index()], Relaxed);
    }
    if det {
        size[c.index()].fetch_sub(1, Relaxed);
        size[d.index()].fetch_add(1, Relaxed);
    }
    st.comm.store(u, d, Relaxed);
}

/// The heavy nodes of a level, in id order: a strength above [`HEAVY`] of `2W`, so at
/// most 1,000. Two of them deciding at once can each join a community that does not yet
/// hold the other, and lose `2·k_u·k_v / (2W)²` together; on Friendster's coarse levels
/// such pairs cycled until the sweep cap and made the asynchronous result collapse
/// (#17, `lab/m1-03-louvain-collapse`).
fn heavy<'g, S: Source>(g: Graph<'_, '_, 'g, S>, total: u64) -> Vec<Node<'g>> {
    let n = g.plan.nodes() as usize;
    let parts = par::map_ranges(n, GRAIN, |r| {
        r.filter_map(|v| u32::try_from(v).ok().and_then(|v| g.plan.node(v)))
            .filter(|&v| g.k[v.index()] > total / HEAVY)
            .collect::<Vec<_>>()
    });
    parts.concat()
}

/// Local moving until a sweep gains at most `tol` in modularity, or [`MAX_SWEEPS`].
///
/// In the fast mode the heavy nodes ([`heavy`]) are left out of the parallel part of a
/// sweep and visited after it, one at a time in the sweep's order (on a small graph most
/// nodes are heavy, and the order carries the quality, ADR 0015), each move applied
/// before the next decision.
pub(crate) fn local_move<'g, S: Source>(
    g: Graph<'_, '_, 'g, S>,
    st: &Moving<'g>,
    schedule: &Schedule,
    tables: &Tables,
    ctx: &Ctx<'_>,
    tol: f64,
) -> Result<Moved, Error> {
    let (plan, active) = (g.plan, st.active.whole());
    let heavy = match schedule {
        Schedule::Rounds { .. } => Vec::new(),
        Schedule::Order { .. } => heavy(g, ctx.total),
    };
    let light = |v: Node<'g>| heavy.binary_search(&v).is_err();
    let (heavy_in_order, _heavy_held) = match schedule {
        Schedule::Order { ids } if !heavy.is_empty() => {
            take(plan, tables, ids.whole(), |v| !light(v))?
        }
        _ => (
            Vec::new(),
            Reservation::empty(tables.memory(), "frontier", MemoryKind::Anonymous),
        ),
    };
    // A sequential visit: each move is applied before the next node decides.
    let visit =
        |acc: &mut (Gain, u64), row: Row<'_, 'g>, worker: &mut Worker<'_, 'g, S, Lent<'_>>| {
            let u = row.node;
            active[u.index()].store(false, Relaxed);
            let Some(table) = worker.scratch.begin(row.list.len()) else {
                return;
            };
            if let Some((d, gain)) = decide(g, &row, st, table, ctx) {
                relocate(g, st, u, d, false);
                wake(active, row.list);
                *acc = acc.add((Gain::of(gain), 1));
            }
        };
    let mut done = Moved {
        heavy: u32::try_from(heavy.len()).expect("at most 1,000"),
        ..Moved::default()
    };
    for _ in 0..MAX_SWEEPS {
        done.sweeps += 1;
        let (mut gain, mut processed) = (Gain::ZERO, 0_usize);
        match schedule {
            Schedule::Rounds { ids, starts } => {
                for r in starts.windows(2) {
                    let (frontier, _held) = take(plan, tables, &ids.whole()[r[0]..r[1]], |v| {
                        active[v.index()].swap(false, Relaxed)
                    })?;
                    if frontier.is_empty() {
                        continue;
                    }
                    processed += frontier.len();
                    if frontier.len() < SERIAL {
                        done.serial_rounds += 1;
                    } else {
                        done.parallel_rounds += 1;
                    }
                    // The moves grow by doubling in each reduction block and are then
                    // appended: at most 3× while two lists meet (24 B a move). Then
                    // `commit` adds its pair sums, at most one of 16 B per move, grown by
                    // doubling (at most 48 B a move while it grows), beside the 24 B
                    // list: 72 B. Both stay within 4× the moves, 96 B.
                    let _moves_held = tables.memory().reserve(
                        "moves",
                        MemoryKind::Anonymous,
                        (frontier.len() as u64).saturating_mul(4 * size_of::<Move>() as u64),
                    )?;
                    let Moves(mut moves) = drive_ahead(
                        plan,
                        &frontier,
                        tables,
                        ctx,
                        |acc: &mut Moves, row, worker| {
                            let u = row.node;
                            let Some(table) = worker.scratch.begin(row.list.len()) else {
                                return;
                            };
                            if let Some((d, gain)) = decide(g, &row, st, table, ctx) {
                                wake(active, row.list);
                                let c = st.comm.load(u, Relaxed).get();
                                acc.0.push(Move {
                                    pair: pair(c, d.get()),
                                    node: u.get(),
                                    gain: Gain::of(gain),
                                });
                            }
                        },
                    )?;
                    moves.sort_unstable_by_key(|m| (m.pair, m.node));
                    let (sum, m) = commit(g, st, &moves);
                    gain = gain.add(sum);
                    done.moves += m;
                }
            }
            Schedule::Order { ids } => {
                let (frontier, _held) = take(plan, tables, ids.whole(), |v| {
                    light(v) && active[v.index()].load(Relaxed)
                })?;
                processed = frontier.len();
                let (sum, m) = drive_ahead(plan, &frontier, tables, ctx, visit)?;
                gain = gain.add(sum);
                done.moves += m;
            }
        }
        let alone: Vec<Node<'g>> = heavy_in_order
            .iter()
            .copied()
            .filter(|v| active[v.index()].load(Relaxed))
            .collect();
        for &u in &alone {
            let (sum, m) = drive(plan, &[u], tables, visit)?;
            gain = gain.add(sum);
            done.moves += m;
        }
        processed += alone.len();
        if processed == 0 || gain.0 as f64 <= tol * GAIN_SCALE {
            break;
        }
    }
    Ok(done)
}

/// The refinement state: the refined partition inside the communities of local moving.
pub(crate) struct Refining<'g> {
    pub(crate) rcomm: NodeCells<'g>,
    /// The mass and the skew of each refined community.
    rsigma: NodeArray<AtomicU64>,
    rdelta: NodeArray<AtomicI64>,
    /// Deterministic mode: `sub-round << 32 | target` of the nodes deciding to merge.
    proposal: NodeArray<AtomicU64>,
    /// Randomized refinement: the weight between each refined community and the rest
    /// of its community, and what a merging node adds to it.
    cut: NodeArray<AtomicI64>,
    cut_change: NodeArray<AtomicI64>,
    /// Randomized refinement: each node's draw.
    draws: NodeArray<u64>,
}

/// The refinement of `st`'s partition: every node starts alone and may join, once, a
/// refined community inside its own community. Greedy: the best positive gain.
/// Randomized: a draw among the non-negative gains weighted by `exp(gain / θ)`, over the
/// well-connected candidates (Traag, Waltman and van Eck 2019, Algorithm A.2). Joins
/// follow edges, so every refined community is connected.
///
/// Randomized refinement updates a refined community's cut per joining node, so it
/// counts twice the weight between two nodes that join it in the same sub-round
/// (deterministic mode) or at the same time (fast mode).
pub(crate) fn refine<'g, S: Source>(
    g: Graph<'_, '_, 'g, S>,
    memory: &Memory,
    ranks: &Ranks<'_>,
    st: &Moving<'g>,
    schedule: &Schedule,
    tables: &Tables,
    ctx: &Ctx<'_>,
) -> Result<Refining<'g>, Error> {
    let (plan, w, k, mass) = (g.plan, g.w, g.k, g.mass);
    let n = plan.nodes() as usize;
    let det = ctx.det();
    let theta = match ctx.options.refinement {
        Refinement::Greedy | Refinement::Louvain => None,
        Refinement::Randomized { theta } => Some(theta),
    };
    let per = |on: bool| if on { n } else { 0 };
    let skew = |v: usize| g.skew.map_or(0, |s| s[v]);
    let r = Refining {
        rcomm: plan.node_cells(memory)?,
        rsigma: array(memory, "refined masses", n, |v| AtomicU64::new(mass[v]))?,
        rdelta: array(memory, "refined skews", per(g.skew.is_some()), |v| {
            AtomicI64::new(skew(v))
        })?,
        proposal: array(memory, "proposals", per(det), |_| AtomicU64::new(u64::MAX))?,
        cut: array(memory, "refined cuts", per(theta.is_some()), |_| {
            AtomicI64::new(0)
        })?,
        cut_change: array(memory, "cut changes", per(theta.is_some() && det), |_| {
            AtomicI64::new(0)
        })?,
        draws: if theta.is_some() {
            ranks.column(memory, "refinement draws", |r| {
                draw(ctx.options.seed, Purpose::LEIDEN_REFINE, ctx.counter(r))
            })?
        } else {
            array(memory, "refinement draws", 0, |_| 0)?
        },
    };
    let (rsigma, rdelta, proposal) = (r.rsigma.whole(), r.rdelta.whole(), r.proposal.whole());
    let (cut, cut_change) = (r.cut.whole(), r.cut_change.whole());
    if theta.is_some() {
        plan.scan((), all, |(): &mut (), (), _, row, _| {
            let (u, b) = (row.node, st.comm.load(row.node, Relaxed));
            let mut e = 0;
            w.each(&row, |v, x| {
                if v != u && st.comm.load(v, Relaxed) == b {
                    e += x;
                }
            });
            cut[u.index()].store(i64::try_from(e).expect("below 2^62"), Relaxed);
        })?;
    }
    let move_skew = |u: Node<'g>, d: Node<'g>| {
        if g.skew.is_some() {
            let su = skew(u.index());
            rdelta[d.index()].fetch_add(su, Relaxed);
            rdelta[u.index()].fetch_sub(su, Relaxed);
        }
    };
    let join = |u: Node<'g>, d: Node<'g>, change: i64| {
        let mu = mass[u.index()];
        r.rcomm.store(u, d, Relaxed);
        rsigma[d.index()].fetch_add(mu, Relaxed);
        rsigma[u.index()].fetch_sub(mu, Relaxed);
        move_skew(u, d);
        if theta.is_some() {
            cut[d.index()].fetch_add(change, Relaxed);
        }
    };
    let alive = |v: Node<'g>| k[v.index()] > 0;
    match schedule {
        Schedule::Rounds { ids, starts } => {
            for (stamp, b) in (0_u64..).zip(starts.windows(2)) {
                let (frontier, _held) = take(plan, tables, &ids.whole()[b[0]..b[1]], alive)?;
                if frontier.is_empty() {
                    continue;
                }
                let (): () = drive_ahead(plan, &frontier, tables, ctx, |(), row, worker| {
                    let u = row.node;
                    let Some(table) = worker.scratch.begin(row.list.len()) else {
                        return;
                    };
                    if let Some((d, change)) = pick(g, &row, st, &r, table, ctx, theta) {
                        proposal[u.index()].store(stamp << 32 | u64::from(d.get()), Relaxed);
                        if theta.is_some() {
                            cut_change[u.index()].store(change, Relaxed);
                        }
                    }
                })?;
                each(&frontier, |u| {
                    let p = proposal[u.index()].load(Relaxed);
                    if p >> 32 != stamp {
                        return;
                    }
                    let d = node(plan, u32::try_from(p & u64::from(u32::MAX)).expect("an id"));
                    if proposal[d.index()].load(Relaxed) >> 32 != stamp {
                        let change = if theta.is_some() {
                            cut_change[u.index()].load(Relaxed)
                        } else {
                            0
                        };
                        join(u, d, change);
                    }
                });
            }
        }
        Schedule::Order { ids } => {
            let (frontier, _held) = take(plan, tables, ids.whole(), alive)?;
            let (): () = drive_ahead(plan, &frontier, tables, ctx, |(), row, worker| {
                let u = row.node;
                let Some(table) = worker.scratch.begin(row.list.len()) else {
                    return;
                };
                let Some((d, change)) = pick(g, &row, st, &r, table, ctx, theta) else {
                    return;
                };
                // `rsigma[x] == 0` exactly while `x` is claimed (nodes of strength 0
                // never refine, and the others have a mass above 0): a claimed node
                // takes no member, and a node with a member cannot be claimed, so every
                // join follows an edge into a community that holds its seed.
                let mu = mass[u.index()];
                let claimed = rsigma[u.index()].compare_exchange(mu, 0, Relaxed, Relaxed);
                if claimed.is_err() {
                    return;
                }
                let joined =
                    rsigma[d.index()].try_update(Relaxed, Relaxed, |s| (s != 0).then(|| s + mu));
                if joined.is_ok() {
                    r.rcomm.store(u, d, Relaxed);
                    move_skew(u, d);
                    if theta.is_some() {
                        cut[d.index()].fetch_add(change, Relaxed);
                    }
                } else {
                    rsigma[u.index()].store(mu, Relaxed);
                }
            })?;
        }
    }
    Ok(r)
}

/// The refined community `row.node` joins, and the change of that community's cut;
/// `None` to stay alone.
#[inline]
fn pick<'g, S: Source>(
    g: Graph<'_, '_, 'g, S>,
    row: &Row<'_, 'g>,
    st: &Moving<'g>,
    r: &Refining<'g>,
    table: &mut Table,
    ctx: &Ctx<'_>,
    theta: Option<f64>,
) -> Option<(Node<'g>, i64)> {
    let (u, w) = (row.node, g.w);
    let (rsigmas, rdeltas, cuts) = (r.rsigma.whole(), r.rdelta.whole(), r.cut.whole());
    let mu = g.mass[u.index()];
    if r.rcomm.load(u, Relaxed) != u || rsigmas[u.index()].load(Relaxed) != mu {
        return None;
    }
    let b = st.comm.load(u, Relaxed);
    let mut inside = 0;
    w.each(row, |v, x| {
        if v != u && st.comm.load(v, Relaxed) == b {
            table.add(r.rcomm.load(v, Relaxed).get(), x);
            inside += x;
        }
    });
    let gamma = ctx.options.resolution * ctx.coefficient;
    let f = gamma * real(mu);
    let su = g.skew.map_or(0, |s| s[u.index()]);
    let h = gamma * signed(su);
    let rsigma = |d: u32| real(rsigmas[d as usize].load(Relaxed));
    let rdelta = |d: u32| signed(rdeltas[d as usize].load(Relaxed));
    // The value of `u` in the refined community `d`: "Objectives".
    let value = |kud: u64, d: u32| {
        let v = real(kud) - f * rsigma(d);
        if g.skew.is_some() {
            v + h * rdelta(d)
        } else {
            v
        }
    };
    let Some(theta) = theta else {
        let salts = st.salt.whole();
        let salt = salts[u.index()];
        let mut best = None::<(f64, u32)>;
        for (d, kud) in table.entries() {
            let value = value(kud, d);
            let better =
                best.is_none_or(|(b, bd)| value > b || (value == b && before(salts, salt, d, bd)));
            if kud > 0 && value > 0.0 && d != u.get() && better {
                best = Some((value, d));
            }
        }
        return best.map(|(_, d)| (g.node(d), 0));
    };
    // Traag et al.: only a node well connected to its community moves, and only into a
    // refined community that is. The weight between a set and the rest of its community
    // must reach the penalty between them.
    let total = real(st.sigma[b.index()].load(Relaxed));
    let delta = g
        .skew
        .map_or(0.0, |_| signed(st.delta[b.index()].load(Relaxed)));
    let penalty = |m: f64, d: f64| {
        let p = gamma * m * (total - m);
        if g.skew.is_some() {
            p - gamma * d * (delta - d)
        } else {
            p
        }
    };
    if real(inside) < penalty(real(mu), signed(su)) {
        return None;
    }
    table.sort();
    let candidates = || {
        table.sorted.iter().filter_map(|&(d, kud)| {
            let cut = signed(cuts[d as usize].load(Relaxed));
            let rd = if g.skew.is_some() { rdelta(d) } else { 0.0 };
            let value = value(kud, d);
            (kud > 0 && d != u.get() && value >= 0.0 && cut >= penalty(rsigma(d), rd))
                .then_some((d, kud, value))
        })
    };
    let top = candidates().fold(0.0_f64, |m, c| if c.2 > m { c.2 } else { m });
    let unit = ctx.weight_unit();
    let weight = |value: f64| math::exp((value - top) * unit / theta);
    let sum = candidates().fold(weight(0.0), |s, c| s + weight(c.2));
    let mut at = unit_f64(r.draws[u.index()]) * sum - weight(0.0);
    for (d, kud, value) in candidates() {
        if at < 0.0 {
            break;
        }
        at -= weight(value);
        if at < 0.0 {
            let change = i64::try_from(inside).expect("below 2^62")
                - 2 * i64::try_from(kud).expect("below 2^62");
            return Some((g.node(d), change));
        }
    }
    None
}

/// Joins the sets of `x` and `y` in a union-find whose parents only go down, so each
/// root is the smallest node of its set (Rem's algorithm with splicing, as
/// `everygraph_kernels` components).
fn unite<'g>(parent: &NodeCells<'g>, mut x: Node<'g>, mut y: Node<'g>) {
    loop {
        let (mut px, mut py) = (parent.load(x, Relaxed), parent.load(y, Relaxed));
        if px == py {
            return;
        }
        if px < py {
            (x, y, px, py) = (y, x, py, px);
        }
        if x == px {
            if parent.compare_exchange(x, x, py, Relaxed).is_ok() {
                return;
            }
        } else {
            let _ = parent.compare_exchange(x, px, py, Relaxed);
            x = px;
        }
    }
}

/// The connected components inside the communities of `label`, through the entries of
/// positive weight: each node's label becomes the smallest node of its component,
/// whatever order the joins land in.
pub(crate) fn split<'g, S: Source>(
    plan: &Plan<'_, 'g, S>,
    memory: &Memory,
    w: Weights<'_>,
    label: &NodeCells<'g>,
) -> Result<NodeCells<'g>, Error> {
    let parent = plan.node_cells(memory)?;
    plan.scan((), all, |(): &mut (), (), _, row, _| {
        let (u, c) = (row.node, label.load(row.node, Relaxed));
        w.each(&row, |v, x| {
            if x > 0 && v < u && label.load(v, Relaxed) == c {
                unite(&parent, u, v);
            }
        });
    })?;
    parent.flatten();
    Ok(parent)
}

#[cfg(test)]
mod tests;
