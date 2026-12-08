---
title: Each registry entry's memory bound is shown tight, witnessed and guarded by its mutants
milestone: F2 · Engine on every machine
labels: type:infra, area:engine, P1, risk:medium, size:M
---
**Goal.** The planner's bounds are checked as a whole: how far each named budget is from the true smallest one, a graph on which each upper bound is reached, and a test that kills each mutant that drops a term. So a bound that drifts from the code is caught by a test, not by a user's refusal or an OOM.

**Context.** Split out of {{#m3-32-kernel-memory-bounds}} on 2026-12-08, which keeps the fixes of single kernels' memory (allocations outside the budget, strong components' pairs, checkpoints): the two are a lane each. The checks come from the design review of the planner (`docs/research/planner-review-2026-12/review.md` § 4, how to know the planner is right), through {{#f1-36-planner-v2-leftovers}}. Runs over 10 minutes (the binary searches, the mutant runs) go to the long-run queue (`docs/checks.md`).

**Acceptance criteria**
- [ ] A counting-allocator check on the corpus: each run's heap stays within its plan's peak plus a fixed slack (two boxes of {{#m3-32-kernel-memory-bounds}} merged)
- [ ] **Tightness as a count:** per registry entry, graph family and thread count, a binary search finds the true smallest ledger limit B* and the PR records named / B*; exact holders give 1. The ratio is load-independent, so CI keeps it as a ratchet.
- [ ] **A witness per upper holder:** each `most` that is not exact has an adversarial graph (star, path, clique, a bipartite hub on the in-side, many components) on which the use reaches the bound; a bound with no witness is listed as not known to be tight.
- [ ] **Mutation audit** of `cost.rs` and each entry's `work`: a mutant that drops a term dies on the tightness count or on a witness.
- [ ] Reserved ÷ planned is recorded per kernel on lj, orkut and one graph of another family; each loose bound has its cause written in the registry entry.
- [ ] An upper-bound holder over-counting is caught in its own crate: the kernels' and community crate's tests bound each upper holder from below too (e.g. communities' tables per thread), since the engine tests check them only from above after PR #732
- [ ] A test kills the seeded bug "the partial values' bound without its per-run term" (`planner/cost.rs`, `partials`): today it survives because the bound has slack (PR #761); tighten the bound or test it at its edge
- [ ] The engine's mutants in `planner/build/` and `planner/document.rs`: the survivors PR #772 left that PR #816 did not reach (`reads_kept` for a kept in-adjacency or projection, `counted_beside`'s `room` and `tier`), and the engine's survivors of the F1 close's whole-crate runs (`close-b-after`, `close-c-after` in the long-run queue), each killed or explained in `missed.txt` (from {{#f1-36-planner-v2-leftovers}})
- [ ] `crates/everygraph-engine/tests/planner/representations.rs` asserts `accountant.budget.peak() <= ledger`, which a `Budget` cannot break: it compares with a figure that can fail, or goes (final check of PR #616, from {{#f1-36-planner-v2-leftovers}})

**Depends on** {{#m3-32-kernel-memory-bounds}}
