// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Local moving.

use std::ops::ControlFlow;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64};

use everygraph_core::rng::{Purpose, draw};
use everygraph_core::{Held, Memory, MemoryKind, NodeArray, Reservation, par};
use everygraph_kernels::edge_map::{EdgeMap, Error, Node, NodeCells, Reduce, Row, Source, Worker};

use super::schedule::{drive, take};
use super::{
    Ctx, GAIN_SCALE, HEAVY, LevelGraph, MAX_SWEEPS, ROUND_GRAIN, Ranks, SERIAL, Schedule,
    Strengths, before, node, real, signed,
};
use crate::array::{GRAIN, Whole, array};
use crate::table::{Lent, SumTable, Tables};

/// The gains of a sweep as a fixed-point integer, added with saturation: exact in any
/// order. For modularity a move's claimed gain is positive and at most
/// `2(1 + γ)·k_u / 2W`, so a sweep's gains add to at most `2(1 + γ)`, below 2^64 in
/// these units for the resolutions `leiden` accepts; a CPM gain has no such bound.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gain(pub(super) u64);

impl Gain {
    pub(super) fn of(gain: f64) -> Self {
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

/// The local-moving state of a level: each node's community, and per community its
/// mass, its skew (directed modularity) and (deterministic mode) its size.
pub(crate) struct Moving<'g> {
    pub(crate) comm: NodeCells<'g>,
    /// Each node's draw for its ties, made once per level.
    pub(super) salt: NodeArray<u32>,
    pub(crate) sigma: NodeArray<AtomicU64>,
    pub(super) delta: NodeArray<AtomicI64>,
    size: NodeArray<AtomicU32>,
    pub(super) active: NodeArray<AtomicBool>,
}

impl<'g> Moving<'g> {
    /// Every node in the community of `bound` (its own when `None`), named by its
    /// smallest node, and every node active.
    pub(crate) fn new<S: Source>(
        plan: &EdgeMap<'_, 'g, S>,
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
    fn count<S: Source>(&self, plan: &EdgeMap<'_, 'g, S>, k: &Strengths) -> Result<(), Error> {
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
        plan: &EdgeMap<'_, 'g, S>,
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

/// What local moving did.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moved {
    pub(crate) sweeps: u32,
    pub(crate) moves: u64,
    pub(crate) parallel_rounds: u64,
    pub(crate) serial_rounds: u64,
    pub(crate) heavy: u32,
}

/// A decision of local moving in the deterministic mode: `node` goes from community
/// `pair >> 32` to community `pair & (2^32 - 1)`, for `gain`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Move {
    pub(super) pair: u64,
    pub(super) node: u32,
    pub(super) gain: Gain,
}

/// `c << 32 | d`: a move from `c` to `d`, ordered by `c`, then `d`.
pub(super) fn pair(c: u32, d: u32) -> u64 {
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
pub(super) fn commit<'g, S: Source>(
    g: LevelGraph<'_, '_, 'g, S>,
    st: &Moving<'g>,
    moves: &[Move],
) -> (Gain, u64) {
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
    g: LevelGraph<'_, '_, 'g, S>,
    row: &Row<'_, 'g>,
    st: &Moving<'g>,
    table: &mut SumTable,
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
    g: LevelGraph<'_, '_, 'g, S>,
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
pub(super) fn heavy<'g, S: Source>(g: LevelGraph<'_, '_, 'g, S>, total: u64) -> Vec<Node<'g>> {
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
    g: LevelGraph<'_, '_, 'g, S>,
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
    let heavy_in_order = match schedule {
        Schedule::Order { ids } if !heavy.is_empty() => {
            take(plan, tables, ids.whole(), |v| !light(v))?
        }
        _ => Held::new(
            Vec::new(),
            Reservation::empty(tables.memory(), "frontier", MemoryKind::Anonymous),
        ),
    };
    // A sequential visit: each move is applied before the next node decides.
    let visit =
        |acc: &mut (Gain, u64), row: Row<'_, 'g>, worker: &mut Worker<'_, 'g, S, Lent<'_>>| {
            let u = row.node;
            active[u.index()].store(false, Relaxed);
            let table = worker.scratch.begin(row.list.len())?;
            if let Some((d, gain)) = decide(g, &row, st, table, ctx) {
                relocate(g, st, u, d, false);
                wake(active, row.list);
                *acc = acc.add((Gain::of(gain), 1));
            }
            ControlFlow::Continue(())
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
                    let frontier = take(plan, tables, &ids.whole()[r[0]..r[1]], |v| {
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
                    let Moves(mut moves) =
                        drive(plan, &frontier, tables, |acc: &mut Moves, row, worker| {
                            let u = row.node;
                            let table = worker.scratch.begin(row.list.len())?;
                            if let Some((d, gain)) = decide(g, &row, st, table, ctx) {
                                wake(active, row.list);
                                let c = st.comm.load(u, Relaxed).get();
                                acc.0.push(Move {
                                    pair: pair(c, d.get()),
                                    node: u.get(),
                                    gain: Gain::of(gain),
                                });
                            }
                            ControlFlow::Continue(())
                        })?;
                    moves.sort_unstable_by_key(|m| (m.pair, m.node));
                    let (sum, m) = commit(g, st, &moves);
                    gain = gain.add(sum);
                    done.moves += m;
                }
            }
            Schedule::Order { ids } => {
                let frontier = take(plan, tables, ids.whole(), |v| {
                    light(v) && active[v.index()].load(Relaxed)
                })?;
                processed = frontier.len();
                let (sum, m) = drive(plan, &frontier, tables, visit)?;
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
