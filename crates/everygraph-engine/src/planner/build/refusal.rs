// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The refusals of a build: before any work, and at a checkpoint (P-13, P-14, P-22).

use std::num::NonZeroUsize;

use super::{BuildPlan, INGEST, most_threads};
use crate::planner::document::{largest, rounded};
use crate::planner::{
    Breakdown, Cause, Change, NamedBudget, Refusal, RefusedAt, Shortfall, StillNeeds, Way, WayNote,
};

/// P-13: `plan` does not fit its budget; `full` and `one` are the same build at its least
/// on its threads and on one thread. A build has no bound before its input is read: the
/// ways forward are the least it needs on one thread, with `--threads 1`, and on all its
/// threads when the two round apart (P-14).
pub(super) fn refusal(plan: &BuildPlan, full: &BuildPlan, one: &BuildPlan) -> Refusal {
    let machine = plan.machine.memory.map(|m| m.total());
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    let (all, least) = (full.peak_bytes(), one.peak_bytes());
    let threads = plan.threads.get();
    let mut ways = Vec::new();
    if !fits_machine(least) {
        ways.push(Way::machine(least));
    } else if one.threads == plan.threads || (least > plan.budget && rounded(least) == rounded(all))
    {
        ways.push(Way::budget(all, WayNote::Least(Some(threads))).then(StillNeeds::PerNode));
    } else {
        // One thread is a way of its own; within the budget only where the threads are
        // forced, since they fall otherwise.
        let (memory, note) = if least <= plan.budget {
            (None, WayNote::LeastOnOne(least))
        } else {
            (Some(least), WayNote::Least(Some(1)))
        };
        ways.push(Way {
            change: Change::Budget {
                memory,
                threads: Some(NonZeroUsize::MIN),
            },
            note,
            then: StillNeeds::PerNode,
            needs_bytes: Some(least),
        });
        if fits_machine(all) {
            ways.push(Way::budget(all, WayNote::LeastForAll(threads)));
        }
    }
    let parts = full
        .stages
        .iter()
        .find(|s| s.bytes == all)
        .map_or_else(Vec::new, |s| largest(s, true));
    let shortfall = Shortfall {
        needs_bytes: all,
        threads,
        parts: Some(Breakdown::Holders(parts)),
        named: None,
        lists: None,
        on_disk: false,
        budget_bytes: plan.budget,
        smallest_budget_bytes: None,
        beyond_machine: !fits_machine(least),
        nodes: 0,
        bytes_each: 0,
    };
    Refusal::new(
        "InsufficientBudget",
        INGEST,
        Cause::Budget,
        Some(shortfall),
        machine,
        ways,
        RefusedAt::Before,
    )
}

/// P-22: `plan`, the build with what it counted at a checkpoint on its threads, does not
/// fit its budget. `all` is the smallest budget at which it does, and `one` the same on
/// one thread, or a budget that works on one thread where `one_smallest` says it is not
/// the smallest. The ways forward follow those of a refusal before any work, with the
/// terms of a checkpoint (P-14). Only a [`NamedBudget::Exact`] budget is called the smallest,
/// and only that refusal names a smallest budget.
pub(super) fn refused_at_cut(
    plan: &BuildPlan,
    all: &BuildPlan,
    one: &BuildPlan,
    (named, one_smallest): (NamedBudget, bool),
) -> Refusal {
    let machine = plan.machine.memory.map(|m| m.total());
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    let (smallest, least) = (all.budget, one.budget);
    let exact = named == NamedBudget::Exact;
    let then = match named {
        NamedBudget::Exact => StillNeeds::Nothing,
        NamedBudget::OutAdjacency => StillNeeds::InAdjacency,
        NamedBudget::Identifiers => StillNeeds::Items,
    };
    let threads = plan.threads.get();
    let mut ways = Vec::new();
    if !fits_machine(least) {
        ways.push(Way::machine(least));
    } else if one.threads == plan.threads || rounded(least) == rounded(smallest) {
        let note = match named {
            NamedBudget::Exact => WayNote::Smallest {
                counted: true,
                threads: None,
            },
            NamedBudget::OutAdjacency => WayNote::Least(Some(threads)),
            NamedBudget::Identifiers => WayNote::Works(threads),
        };
        ways.push(Way::budget(smallest, note).then(then));
    } else {
        let room = !one_smallest;
        let (memory, note) = if least <= plan.budget {
            let note = match named {
                NamedBudget::OutAdjacency => WayNote::LeastOnOne(least),
                NamedBudget::Exact if !room => WayNote::SmallestOnOne(least),
                _ => WayNote::WorksOnOne(least),
            };
            (None, note)
        } else {
            let note = match named {
                NamedBudget::OutAdjacency => WayNote::Least(Some(1)),
                NamedBudget::Exact if !room => WayNote::Smallest {
                    counted: true,
                    threads: Some(1),
                },
                _ => WayNote::Works(1),
            };
            (Some(least), note)
        };
        ways.push(Way {
            change: Change::Budget {
                memory,
                threads: Some(NonZeroUsize::MIN),
            },
            note,
            then,
            needs_bytes: Some(least),
        });
        if fits_machine(smallest) {
            let note = if named == NamedBudget::OutAdjacency {
                WayNote::LeastForAll(threads)
            } else {
                WayNote::ForAll(threads)
            };
            ways.push(Way::budget(smallest, note));
        }
    }
    // Threads that fell below those asked are named: on the threads asked, a build planned
    // again at the budget named here takes more of them, which it does not hold.
    if plan.request.force.threads.is_none()
        && plan.threads < most_threads(&plan.machine, &plan.request)
    {
        for way in &mut ways {
            if let Change::Budget {
                threads: on @ None, ..
            } = &mut way.change
            {
                *on = Some(plan.threads);
            }
            if let WayNote::Smallest {
                threads: on @ None, ..
            } = &mut way.note
            {
                *on = Some(threads);
            }
        }
    }
    let shortfall = Shortfall {
        needs_bytes: smallest,
        threads,
        parts: None,
        named: Some(named),
        lists: None,
        on_disk: false,
        budget_bytes: plan.budget,
        smallest_budget_bytes: exact.then_some(smallest),
        beyond_machine: !fits_machine(least),
        nodes: 0,
        bytes_each: 0,
    };
    Refusal::new(
        "InsufficientBudget",
        INGEST,
        Cause::Budget,
        Some(shortfall),
        machine,
        ways,
        RefusedAt::Checkpoint,
    )
}
