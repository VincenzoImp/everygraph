---
title: Research: a cost model across plans, only if the simple planner shows regret
milestone: Research
labels: type:experiment, area:engine, P2, risk:medium, size:M
---
**Goal.** Decide whether the planner needs more than its three steps (exact feasibility, the obvious choice, adaptation from rates measured in the run). The question is answered by regret measured on the validation matrix, not by a model's accuracy. This track may end with "not worth it", which is the expected answer.

**Context**
- Planner v2 (REPORT § 6.8, {{#f1-07-planner-v2}}): no probe, no stored profile, no machine constants, no predicted seconds. Production systems do not profile the hardware: DuckDB sets a memory limit and lets operators spill; Spark AQE re-plans at stage boundaries from runtime statistics; Neo4j GDS estimates memory per algorithm. PostgreSQL's hand-set cost constants are the known anti-example (REPORT § 6.7).
- The old time model was off by 0.36–7.8× out of sample and its fitted shapes failed (r11 E3); the storage kind guessed from a device name moved one estimate 23× (runner probe).
- REPORT § 6.8 keeps three ideas as research, entering only if the matrix shows that the three steps lose time against the best measured plan: a cost model across many plans; a budget split by LP across holders (r11 T4, `kuiper-2026-thesis` Ch. 5, read in full; DuckDB's temporary memory manager); a robust pick among near-best plans (Wolf 2018). § 6.7 adds a cached profile, if a first-pass decision loses too much on short runs.
- The matrix records regret in every cell: the chosen plan's time against the best measured alternative (REPORT § 8.2).

**Design**
- Read the regret of the release candidate's matrix run ({{#f5-04-v01-acceptance}}). Pick the cells where regret is largest; for each, name the decision that lost (regime, read mode, resident share, budget split) and the information that would have avoided it.
- Only for a decision with measured regret: prototype the smallest addition that removes it (a count-based rule first; a cost comparison only if no count separates the cases), calibrated on the calibration subset and validated out of sample (E3's lesson).

**Acceptance criteria**
- [ ] A note with the regret table and, per large-regret cell, the decision that lost.
- [ ] For each prototype: regret before and after on the validation subset (not the calibration subset), result files.
- [ ] A go/no-go; a go amends the planner ADR and opens a product issue.

**Depends on** {{#f5-04-v01-acceptance}}, {{#f1-09-validation-matrix}}, {{#m8-08-release}}
