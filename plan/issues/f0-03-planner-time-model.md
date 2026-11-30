---
title: Planner: delete the time model, its constants and the storage-kind guess
milestone: F0 · Rework to the new design
labels: type:feature, area:engine, P0, risk:low, size:M
---
**Goal.** The planner keeps its exact memory bound and its count-based choices, and loses everything that predicts seconds: the time constants, the per-operation time arms, the storage-kind guess and the predicted seconds in plans and `explain`.

**Context**
- The time model is wrong in level, shape and cause (REPORT § 1 item 1, § 6.8). Its constants come from orkut on this host (`crates/everygraph-kernels/src/planner/cost.rs` l. 30–107, marked "not for publication", audit D-15). Out of sample it is off by 0.36–7.8× (r11 E3, `docs/research/review-2026-12/r11-architecture/experiments/e3.md`); on GitHub runners the storage kind guessed from the device name moved one estimate 23× (`…/r11-architecture/experiments/runner-probe.md`). Both exploratory.
- The owner's decision (REPORT § 6.7, § 6.8): no machine probe, no stored profile, no time model, no predicted seconds. Production systems work this way: DuckDB sets a memory limit and lets operators spill; Spark AQE re-plans from runtime statistics; PostgreSQL's hand-set cost constants are the known anti-example.
- What uses time today:
  - `cost.rs` "Time" section (l. 497–617): `seconds`, `decode_seconds`, `merge_seconds`, `read_rate`, `break_even`;
  - `Estimate` and `Phase::seconds` in `planner/mod.rs` (l. 308, 333, 752), summed in `choose` (l. 548–578);
  - the raw-tier choice: `traversals_before >= break_even(threads)` (`planner/mod.rs` l. 467), a break-even of 5 traversals from time constants (PR #249);
  - `Machine::storage` and `StorageKind` (`crates/everygraph-core/src/storage.rs`; the guess in `crates/everygraph-io/src/machine.rs` l. 65–135);
  - the plan's text and machine-readable forms (`planner/document.rs`).

**Design.** Delete, do not replace. What the planner chooses from counts stays: memory feasibility, thread count by tasks (`cost::threads`), the regime by what fits. The raw tier is built only when an expert override asks for it, until {{#f1-07-planner-v2}} decides it from rates measured during the run. The storage-kind guess is deleted; the free-space query stays if a caller uses it. Free space written as 0 when not known is a defect fixed by {{#f1-10-defects}}.

**Acceptance criteria**
- [ ] `rg 'seconds|PER_ENTRY|SPEEDUP|BYTES_PER_SECOND|StorageKind|break_even' crates/everygraph-kernels crates/everygraph-io crates/everygraph-core crates/everygraph-py crates/everygraph-cli` finds no time-model code
- [ ] `tests/planner.rs`: the memory bound still holds against `Budget::peak` on the oracle corpus; the tests of predicted seconds are removed
- [ ] Every plan is unchanged except the raw tier (now only on request) and the removed fields: a test compares regime, threads and peak on the oracle corpus before and after
- [ ] The plan's text and machine-readable forms match `docs/ux-contract.md` § 3.2, § 3.3 and § 3.6 and `docs/api-sketch.md` § 3.9, which already show no predicted seconds (the `design/DECISIONS.md` row of 2026-11-30): a snapshot test of both forms

**Design reference.** `docs/ux-contract.md` § 3 (fields and text form of a plan), `docs/api-sketch.md` § 3.9 (`Plan`), `design/preview/cli.md` (the plan block). Only the seconds go; every other field keeps its approved form.
