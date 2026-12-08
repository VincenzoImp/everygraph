// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of a call on given threads within a given budget, before the refusal.

use std::num::NonZeroUsize;

use everygraph_core::AccessHint;
use everygraph_kernels::edge_map::{Compressed, Settings};
use everygraph_kernels::operation::{Call, Needs, Regime, Representation, Shape, Times};

use super::cost::{self, Supplies};
use super::read_mode::{Resident, page_cache, read_mode};
use super::{
    Estimate, GraphFacts, Machine, OPENING, Origin, Phase, Plan, PlanHolder, RESULT, Request,
    Stage, Tier, advice, total,
};
use crate::represent;

/// Where a plan takes a representation from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// The graph file holds it.
    File,
    /// The session kept it from an earlier call.
    Held,
    /// The run builds it first, and the session keeps it.
    Build,
}

/// Where a run of a call that `needs` what it says on `graph` takes the in-lists and the
/// projection from, when the session keeps what `held` says.
fn supplies(needs: &Needs, graph: &GraphFacts, held: &dyn Fn(Representation) -> bool) -> Supplies {
    if !graph.directed {
        return Supplies {
            inn: None,
            projection: None,
        };
    }
    let kept_or_built = |rep| {
        if held(rep) {
            Supply::Held
        } else {
            Supply::Build
        }
    };
    let projection = needs
        .reads(Representation::Projection)
        .then(|| kept_or_built(Representation::Projection));
    let inn = if projection == Some(Supply::Held) {
        None
    } else if graph.inn.is_some()
        && (needs.reads(Representation::Projection) || needs.reads(Representation::InLists))
    {
        Some(Supply::File)
    } else if needs.requires_in() {
        Some(kept_or_built(Representation::InLists))
    } else {
        None
    };
    Supplies { inn, projection }
}

/// Whether a run reads what its session keeps of `rep`: a run on `tier` that does not
/// build its raw copy reads the copy kept; a run whose `supplies` take the in-lists or
/// the projection from the session reads those. A kept result is served without them.
pub(super) fn reads_kept(
    kept_result: bool,
    (tier, builds_raw): (Tier, bool),
    supplies: Supplies,
    rep: Representation,
) -> bool {
    !kept_result
        && match rep {
            Representation::Raw => tier == Tier::Raw && !builds_raw,
            Representation::InLists => supplies.inn == Some(Supply::Held),
            Representation::Projection => supplies.projection == Some(Supply::Held),
            Representation::Degrees | Representation::Events | Representation::Property => false,
        }
}

/// The plan of `call` on `threads` threads within `budget`, before the refusal.
pub(super) fn choose(
    call: &Call,
    graph: &GraphFacts,
    machine: &Machine,
    request: &Request,
    budget: u64,
    threads: NonZeroUsize,
) -> Plan {
    // The process holds memory no ledger counts: the reserve comes out of the budget
    // first, and every choice below is made in what is left (P-21).
    let (whole, budget) = (
        budget,
        everygraph_core::ledger_within(budget, threads.get(), graph.bytes),
    );
    let needs = call.needs(graph.directed).unwrap_or(Needs::OUT);
    let usable = |rep| request.held.iter().any(|h| h.rep == rep && h.usable);
    let supplies = supplies(&needs, graph, &usable);
    let counted = request.counted.as_ref();
    // Whether a run on `tier` decodes the raw copy first.
    let builds_raw = |tier| tier == Tier::Raw && !usable(Representation::Raw) && !graph.kept;
    // What a run on `tier` reads of what the session keeps; the rest counts beside the
    // run when it fits, and is dropped first when it does not or is of another graph.
    let uses = |tier, rep| reads_kept(graph.kept, (tier, builds_raw(tier)), supplies, rep);
    let of = |tier| {
        let on = cost::On {
            graph,
            threads,
            tier,
            pages: machine.pages,
            counted: counted.map(|c| c.holders.as_slice()),
        };
        let mut cost = cost::Cost::of(call, &needs, &on, supplies);
        // What the run reads of what the session keeps holds what the session holds,
        // not what the graph's counts say: statistics that lie do not change it.
        for h in request
            .held
            .iter()
            .filter(|h| h.usable && uses(tier, h.rep))
        {
            let read = match h.rep {
                Representation::Raw => &mut cost.raw,
                Representation::InLists => &mut cost.inn,
                Representation::Projection => &mut cost.projection,
                Representation::Degrees | Representation::Events | Representation::Property => {
                    continue;
                }
            };
            *read = PlanHolder::exact(read.name, h.bytes);
            // The stages that build another representation from it hold it too (the
            // projection, merged from the kept in-lists).
            let name = read.name;
            let beside = cost.builds.iter_mut().flat_map(|b| b.holds.iter_mut());
            for hold in beside.filter(|hold| hold.name == name) {
                *hold = PlanHolder::exact(name, h.bytes);
            }
        }
        cost
    };
    let (compressed, raw) = (of(Tier::Compressed), of(Tier::Raw));
    // Whether a run on `tier` builds `rep` first, in a stage of its own.
    let builds = |tier, rep| match rep {
        Representation::Raw => builds_raw(tier),
        _ => !graph.kept && tier == Tier::Compressed,
    };
    // The stages of a run of `cost` on `tier`, in the ledger, and what the session keeps
    // that the run drops first. A kept result is read into the budget instead of
    // computed. The open file holds its indexes in every stage after its opening, and so
    // does what the session keeps beside the run, when it fits. A run under way drops
    // nothing: the plan of what it counted counts all that its session keeps. So nothing
    // is kept beside a run that has no bound until its checkpoint, where what it needs is
    // not known. (A bounded run that goes to its checkpoint has its peak above the
    // budget: nothing fits beside it either.)
    let stages_of = |tier: Tier, cost: &cost::Cost| {
        let under_way = counted.is_some();
        let undecided = !graph.kept
            && call.entry().checkpoint.is_some()
            && !under_way
            && cost.unknown.is_some();
        let mut stages: Vec<(&'static str, Vec<PlanHolder>)> = Vec::new();
        if graph.kept {
            stages.push((
                cost.phase,
                vec![PlanHolder::upper("kept result", cost.output)],
            ));
        } else {
            for b in cost.builds.iter().filter(|b| builds(tier, b.rep)) {
                stages.push((represent::built(b.rep).phase, b.holds.clone()));
            }
            stages.push((cost.phase, cost.holders()));
        }
        // Once the run is done its working memory is free: the session keeps the
        // representations, and the caller holds the result and takes its own bytes.
        if request.after > 0 {
            let mut after = vec![
                PlanHolder::upper("result", cost.output),
                PlanHolder::exact("rows", request.after),
            ];
            if !graph.kept {
                after.extend([cost.raw, cost.inn, cost.projection]);
            }
            stages.push((RESULT, after));
        }
        let indexes = PlanHolder {
            before: true,
            ..PlanHolder::exact("graph indexes", graph.held)
        };
        let mut beside = Vec::new();
        let mut drops = Vec::new();
        for h in &request.held {
            if h.usable && uses(tier, h.rep) {
                continue;
            }
            let peak = stages
                .iter()
                .map(|(_, s)| total(s.iter().chain(&beside).map(PlanHolder::planned)))
                .max()
                .unwrap_or(0)
                .saturating_add(graph.held);
            let fits = under_way || (!undecided && peak.saturating_add(h.bytes) <= budget);
            if h.usable && fits {
                beside.push(PlanHolder {
                    reclaimable: true,
                    before: true,
                    ..PlanHolder::exact(represent::built(h.rep).holds, h.bytes)
                });
            } else {
                drops.push(h.rep);
            }
        }
        let read = [
            Representation::Raw,
            Representation::InLists,
            Representation::Projection,
        ]
        .map(|rep| uses(tier, rep).then(|| represent::built(rep).holds));
        for (_, s) in &mut stages {
            for h in s.iter_mut() {
                h.before = read.contains(&Some(h.name));
            }
            s.insert(0, indexes);
            s.extend(&beside);
        }
        if graph.opened > 0 {
            let opening = PlanHolder::exact("opening the graph file", graph.opened);
            stages.insert(0, (OPENING, vec![opening]));
        }
        (stages, drops)
    };
    // The most a run of `stages` holds in the ledger: its largest stage.
    let ledger = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        stages
            .iter()
            .map(|(_, s)| total(s.iter().map(PlanHolder::planned)))
            .max()
            .unwrap_or(0)
    };
    // The raw copy holds the out-lists only: a run that reads the in-lists or the
    // projection, or builds them, reads the compressed lists. It is in memory: a forced
    // stream reads the compressed lists too. A copy the session keeps is read when the
    // plan on it fits. When neither plan fits, the plan is the one that needs less: its
    // refusal names the smallest budget. A kept result reads no copy.
    let tier = request.force.tier.unwrap_or_else(|| {
        let reads = !graph.kept
            && usable(Representation::Raw)
            && needs.reads(Representation::Raw)
            && request.force.regime != Some(Regime::Streamed)
            && supplies.inn.is_none()
            && supplies.projection.is_none()
            && cost::raw_fits(graph);
        let on_copy = reads && {
            let on = |tier, cost| ledger(&stages_of(tier, cost).0);
            let (copy, lists) = (on(Tier::Raw, &raw), on(Tier::Compressed, &compressed));
            copy <= budget || (lists > budget && copy < lists)
        };
        if on_copy { Tier::Raw } else { Tier::Compressed }
    });
    let cost = if tier == Tier::Raw { raw } else { compressed };
    let build_raw = builds_raw(tier);
    let (stages, drops) = stages_of(tier, &cost);
    let room = budget.saturating_sub(ledger(&stages));
    // The plan's peak, as `Stage::new` counts it, for the stages `stages` of a run.
    let peak = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        let ledger = ledger(stages);
        ledger.saturating_add(everygraph_core::reserve(threads.get(), graph.bytes, ledger))
    };
    let cached = graph.stored.and_then(|s| s.cached).unwrap_or(0);
    // M of the in-memory plan, or where the system reports no memory figure, what the
    // budget leaves beside it and what the ledger holds elsewhere.
    let beside = |stages: &[(&'static str, Vec<PlanHolder>)]| {
        page_cache(machine.memory, request.elsewhere, peak(stages))
            .unwrap_or_else(|| whole.saturating_sub(request.elsewhere.saturating_add(peak(stages))))
    };
    // The data part is in memory: a graph that was never written, or a data part that the
    // page cache can keep beside the run. M counts what the page cache holds of it once:
    // a data part it holds but cannot keep beside the run's peak is evicted by the run. A
    // raw copy is in memory.
    let in_memory = tier == Tier::Raw || graph.stored.is_none() || cost.data <= beside(&stages);
    let scans = supplies.inn.is_none()
        && supplies.projection.is_none()
        && call.entry().sheet.regimes.contains(&Regime::Streamed);
    // A stream of the edges, when the run could read one: its readers' windows are in
    // the budget.
    let stream = (tier == Tier::Compressed && scans).then(|| {
        let reads = counted.map(|c| c.window);
        let (cost, window) = cost::streamed(cost.clone(), graph, budget, reads);
        let stages = stages_of(tier, &cost);
        (cost, window, stages)
    });
    let regime = request.force.regime.unwrap_or_else(|| {
        if in_memory && ledger(&stages) <= budget {
            Regime::InMemory
        } else if cost.access == everygraph_kernels::operation::Access::Scan
            && stream
                .as_ref()
                .is_some_and(|(_, _, (stages, _))| ledger(stages) <= budget)
        {
            Regime::Streamed
        } else {
            Regime::Mapped
        }
    });
    let (cost, window, stages, drops) = match stream {
        Some((cost, window, (stages, drops))) if regime == Regime::Streamed => {
            (cost, window, stages, drops)
        }
        _ => (cost, 0, stages, drops),
    };
    let settings = if window > 0 {
        Compressed::settings_for(graph.entries, graph.data_bytes, window)
    } else {
        Settings {
            prefetch: regime != Regime::InMemory
                && cost.access != everygraph_kernels::operation::Access::Scan,
            ..Settings::default()
        }
    };
    let resident = if regime != Regime::InMemory
        || tier == Tier::Raw
        || graph.stored.is_none()
        || machine.memory.is_none()
        || cost.data <= room
    {
        Resident::Budget
    } else if cached >= cost.data {
        Resident::Cached
    } else {
        Resident::Kept(beside(&stages))
    };
    let free = page_cache(machine.memory, request.elsewhere, peak(&stages));
    let (read_mode, read_why) = read_mode(regime, graph, free, request.force.read_mode);
    let advice = request.force.advice.unwrap_or(match tier {
        Tier::Raw => AccessHint::Normal,
        Tier::Compressed => advice(false, regime, cost.data, room),
    });

    let mut phases = Vec::new();
    for b in cost.builds.iter().filter(|b| builds(tier, b.rep)) {
        phases.push(Phase {
            name: represent::built(b.rep).phase,
            kept: false,
            bytes_read: Some(Estimate::exact(b.work.bytes_read)),
            advice: if b.rep == Representation::Raw {
                AccessHint::Sequential
            } else {
                advice
            },
        });
    }
    phases.push(Phase {
        name: cost.phase,
        kept: graph.kept,
        bytes_read: if graph.kept || tier == Tier::Raw {
            Some(Estimate::exact(0))
        } else {
            bytes_read(&cost)
        },
        advice,
    });
    // The process holds memory no ledger counts (P-21): each stage holds a reserve of its
    // own, so that a plan's peak is what the process holds.
    let reserve = everygraph_core::reserve(threads.get(), graph.bytes, ledger(&stages));
    let run = stages
        .iter()
        .filter(|(name, _)| ![OPENING, RESULT].contains(name))
        .map(|(_, s)| total(s.iter().filter(|h| !h.before).map(PlanHolder::planned)))
        .max()
        .unwrap_or(0);
    let stages = stages
        .into_iter()
        .map(|(name, holders)| Stage::new(name, holders, threads.get(), graph.bytes))
        .collect();
    let stored = call
        .result(Shape {
            directed: graph.directed,
            in_lists: graph.has_in(),
        })
        .stored;
    Plan {
        call: call.clone(),
        needs,
        stored,
        graph: graph.clone(),
        machine: *machine,
        request: request.clone(),
        budget: whole,
        reserve,
        budget_from: Origin::Default,
        threads,
        threads_from: Origin::Default,
        regime,
        tier,
        build_raw,
        supplies,
        drops,
        settings,
        window,
        read_mode,
        read_why,
        resident,
        cost,
        stages,
        run,
        phases,
        refusal: None,
        measured: None,
    }
}

/// The edge bytes the kernel of `cost` reads, as whole passes over the data parts it
/// reads; `high` is a bound. `None` for a search: a bottom-up step scans the lists again
/// at each level, so its levels set its passes.
fn bytes_read(cost: &cost::Cost) -> Option<Estimate> {
    let Times::Between(low, high) = cost.passes else {
        return None;
    };
    Some(Estimate {
        value: high.saturating_mul(cost.data),
        low: low.saturating_mul(cost.data),
        high: high.saturating_mul(cost.data),
        basis: "model",
    })
}
