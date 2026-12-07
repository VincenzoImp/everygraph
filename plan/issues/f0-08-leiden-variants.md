---
title: Leiden options: remove what no default, user or open decision needs
milestone: F0 · Rework to the new design
labels: type:feature, area:community, P0, risk:low, size:S
---
**Goal.** `everygraph_community::Options` keeps only options that a default uses, a user can set through the approved interfaces, or an open issue names as an arm to compare. Every other variant is deleted.

**Context**
- `Options` in `crates/everygraph-community/src/leiden.rs` offers: `Mode` (deterministic, fast), `Iterations` (fixed, converge), `Refinement` (greedy, randomized, Louvain), `Objective` (modularity, CPM), `SplitAt` (last, every level), `prolong`, `max_levels`, `use_direction`, `resolution`, `seed`.
- REPORT § 6.13: "one schedule per use, after r3 E1". The schedule itself (sub-rounds, refinement form, option B or A) is chosen by r3 E1 and built by {{#f3-02-leiden-schedule}}.
- Evidence on the variants: `Louvain` is "an internal baseline, never a default" (the doc of `Refinement::Louvain`; disconnected communities, FINDINGS § B2); prolongation gains +0.0127 Q for +29% time (r3 T15, `docs/research/review-2026-12/r3-communities/synthesis.md`) and is off by default; `read_ahead` served only the block cache and is deleted with it ({{#f0-06-block-cache}}); `max_levels` made the Friendster level-0 measurement possible (#178).

**Design.** This issue chooses no schedule. It removes only code that no schedule candidate uses; the schedule choice, and the removal of the schedule variants it rejects, are {{#f3-02-leiden-schedule}}'s. Apply one rule to each option: it stays if (a) a default uses it, (b) `docs/api-sketch.md` § 3.5 or the CLI exposes it, or (c) an open issue names it as an arm ({{#f3-02-leiden-schedule}}, {{#m4-12-performance-pass}}, {{#m4-05-quality-gates}}). Otherwise it is deleted, with its tests. A lab arm that needs a deleted variant runs from the commit that has it; the pull request names that commit. Options kept for (c) only are crate-private or behind a test-only feature, so they never become public API by accident.

**Acceptance criteria**
- [x] A table in the pull request: each option, the rule (a), (b) or (c) that keeps it, or "deleted"
- [x] Deleted variants are gone from code and tests; the oracle and the Leiden tests pass; the determinism grid gives the same hashes for the default and every kept option
- [x] Options kept only for (c) are not in the public API (`cargo doc` of the crate does not list them)
- [x] Lines removed in the pull request

**Design reference.** `docs/api-sketch.md` § 3.5 (`communities()` parameters) and § 5.2 (CLI options). Nothing listed there is removed.

**Depends on** {{#f0-06-block-cache}}
