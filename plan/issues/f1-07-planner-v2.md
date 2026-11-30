---
title: Planner v2: exact memory, the obvious choice, adaptation at pass boundaries from measured rates
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** The planner decides in three steps, in the order production systems use: exact feasibility in bytes, the obvious choice, and guarded adaptation at pass boundaries from rates measured during the run. The default budget is a safe share of the memory available to the process. `explain` shows holders, bytes, regime, read mode, resident share, counted passes and, after a run, the measured rates. It shows no predicted seconds.

**Context**
- Today thresholds decide once, and estimates never compare two plans (`planner/mod.rs` l. 392–451, moved by {{#f0-04-engine-crate}}). The time model is deleted by {{#f0-03-planner-time-model}}.
- The thresholds REPORT § 3.2 lists (C5–C7, C11–C13): threads, window, raw tier and default budget each set by a fixed rule. Today's default budget is `available / 2`, or 8 GB when unknown (`cost.rs` l. 96, 466–468).
- Measured mechanisms (exploratory): direct reads bring Friendster PageRank under 2 GiB to 1.08× of in RAM (r1 P1); components gain from residency, 3.40× → 1.44× with a smooth knee, PageRank does not (f* = 0) (r11 E2, `docs/research/review-2026-12/r11-architecture/experiments/e2.md`); a measured 1.20× step at the streamed → in-memory switch where the estimate was smooth (r11 E4b, `…/e4b.md`). Estimates are monotone in the budget over 48,384 steps (r7 E4a, `docs/research/review-2026-12/r7-trust/experiments/e4a.md`).
- Production practice (REPORT § 6.8): Neo4j GDS estimates memory per algorithm and refuses before the run; DuckDB's default memory limit is a share of RAM and operators spill; Spark AQE re-plans at stage boundaries from runtime statistics. Re-planning needs guards: switch only at no-loss points, a bounded number of switches (r11 T12, POP).

**Design.** REPORT § 6.8.
1. **Feasibility, exact.** Holders declare bytes from the registry's counted work ({{#f1-01-engine-registry}}) and the file's counts ({{#f1-05-graph-stats}}). If no plan fits, refuse with the smallest budget that fits, over every thread count (as today).
2. **The obvious choice.** In memory if it fits the budget; else streamed for operations that scan, mapped for random access. Read mode direct where the platform supports it, buffered elsewhere ({{#f1-04-source-seal}}). Threads: physical cores, fewer when the readers do not fit.
3. **Adaptation at pass boundaries.** After the first streamed pass, the measured C, B and S ({{#f1-06-measured-rates}}) give f* = max(0, 1 − C·B/S). If f* > 0 and budget is left, later passes keep the most re-read data resident; the mechanism of a resident share is {{#f2-01-read-mode-residency}}'s, and until it exists this step records f* and what it would keep. The raw copy is decided the same way: built at a pass boundary only when the measured decode time of the remaining passes exceeds the measured cost of one decode and the copy fits. A switch happens only at a pass boundary, at most a few times per run, never changes bits (D14), and is recorded in provenance ({{#m3-29-plan-in-provenance}}).
- **Default budget:** a share of the memory available to the process (the cgroup limit if set, else physical memory), as DuckDB's default memory limit, minus the headroom rule of {{#m2-19-allocator-policy}}. The share is a constant accepted only if the validation matrix shows no OOM at the default in any cell ({{#f1-09-validation-matrix}}). If the platform reports no memory figure, the default is the smallest budget that fits, and the plan says why.
- **Expert overrides** (`Force`: regime, read mode, threads, raw tier): off by default, always shown by `explain`.
- **Deleted:** the fixed thresholds that steps 1–3 replace. A cost model across plans, a budget split across holders, or a robust pick among near-best plans enter only if the matrix shows measured regret of these three steps (REPORT § 6.8, "Kept as research").

**Acceptance criteria**
- [ ] On the oracle corpus and the matrix subset: every refusal names a smallest budget, and a run at that budget succeeds; the memory bound holds against `Budget::peak`
- [ ] Estimates are monotone in the budget, and a view never needs more than its parent (r7 E4a kept as a test, over 1% budget steps)
- [ ] Adaptation never changes bits: the determinism grid forces every switch at every pass boundary and compares hashes
- [ ] `explain` before a run shows holders and bytes, regime, read mode, resident share, counted passes; after a run, the measured rates and any adaptation; no seconds (a snapshot test of text and JSON forms)
- [ ] The default budget: a test with a cgroup limit, one without, and one with no memory figure
- [ ] Regret on the matrix subset recorded by {{#f1-09-validation-matrix}} for each cell (chosen plan against the best forced plan); each large regret is an issue
- [ ] Tier-2 review, and a second review by Fable at medium effort (risk:high)

**Design reference.** `docs/ux-contract.md` § 3.2–3.6 (fields, text form, refusal, machine-readable form), `docs/api-sketch.md` § 3.9 (`Plan`) and Story 8 (an operation that does not fit), `design/preview/cli.md`. The plan gains holders, read mode, resident share and measured rates; the PR updates the ux-contract and api-sketch sections and records the change in `design/DECISIONS.md`.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}, {{#f1-05-graph-stats}}, {{#f1-06-measured-rates}}, {{#m3-29-plan-in-provenance}}
