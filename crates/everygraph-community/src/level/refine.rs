// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Refinement.

use std::ops::ControlFlow;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicI64, AtomicU64};

use everygraph_core::rng::{Purpose, draw, unit_f64};
use everygraph_core::{Memory, NodeArray, math};
use everygraph_kernels::edge_map::{Error, Node, NodeCells, Row, Source, all};

use super::schedule::{drive, each, take};
use super::{Ctx, LevelGraph, Moving, Ranks, Schedule, before, node, real, signed};
use crate::array::{Whole, array};
use crate::leiden::Refinement;
use crate::table::{SumTable, Tables};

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
    g: LevelGraph<'_, '_, 'g, S>,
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
    let theta = match ctx.options.arms().refinement {
        Refinement::Greedy => None,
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
                let frontier = take(plan, tables, &ids.whole()[b[0]..b[1]], alive)?;
                if frontier.is_empty() {
                    continue;
                }
                let (): () = drive(plan, &frontier, tables, |(), row, worker| {
                    let u = row.node;
                    let table = worker.scratch.begin(row.list.len())?;
                    if let Some((d, change)) = pick(g, &row, st, &r, table, ctx, theta) {
                        proposal[u.index()].store(stamp << 32 | u64::from(d.get()), Relaxed);
                        if theta.is_some() {
                            cut_change[u.index()].store(change, Relaxed);
                        }
                    }
                    ControlFlow::Continue(())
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
            let frontier = take(plan, tables, ids.whole(), alive)?;
            let (): () = drive(plan, &frontier, tables, |(), row, worker| {
                let u = row.node;
                let table = worker.scratch.begin(row.list.len())?;
                let Some((d, change)) = pick(g, &row, st, &r, table, ctx, theta) else {
                    return ControlFlow::Continue(());
                };
                // `rsigma[x] == 0` exactly while `x` is claimed (nodes of strength 0
                // never refine, and the others have a mass above 0): a claimed node
                // takes no member, and a node with a member cannot be claimed, so every
                // join follows an edge into a community that holds its seed.
                let mu = mass[u.index()];
                let claimed = rsigma[u.index()].compare_exchange(mu, 0, Relaxed, Relaxed);
                if claimed.is_err() {
                    return ControlFlow::Continue(());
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
                ControlFlow::Continue(())
            })?;
        }
    }
    Ok(r)
}

/// The refined community `row.node` joins, and the change of that community's cut;
/// `None` to stay alone.
#[inline]
fn pick<'g, S: Source>(
    g: LevelGraph<'_, '_, 'g, S>,
    row: &Row<'_, 'g>,
    st: &Moving<'g>,
    r: &Refining<'g>,
    table: &mut SumTable,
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
