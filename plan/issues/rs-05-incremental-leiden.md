---
title: Research: incremental Leiden, stable community ids and stable map updates
milestone: Research
labels: type:experiment, area:community, P2, risk:high, size:L
---
**Goal.** Decide whether communities and maps can be updated after an append, deterministically, without a full recomputation, and with ids and positions that stay stable. This track may end with "not worth it".

**Context**
- Part (c) of the old m9-04, split by r9 § 8a; parts (a) and (b) are {{#m9-04-temporal-segments}} and {{#x-dyn-01-result-maintenance}}.
- Both can be deterministic: synchronous rounds with a total-order tie-break, and exact repair of the per-level aggregates of {{#m4-06-hierarchy-artifact}} with integer weights. But their results depend on the batch sequence: no incremental method returns the from-scratch partition (memberships matched 84% down to 44% after delete-and-reinsert in a heuristic dynamic Leiden; delta-screening gave Q 0.658227 against 0.652412 by the order within one batch; their machines; `docs/research/sota-dynamic.md`).
- So D14's "same input" means the same base and the same sequence of batches (`design/DECISIONS.md`, files built by appends), and an incrementally maintained result is keyed by the ordered batch list (the R1 chain) and never served for a plain deterministic request (r9 § 5).
- For D17, a stable map update is a function of the new graph and the previous map file: anchored layout, regions matched to the previous map by maximum-weight overlap with a fixed tie-break, hysteresis on moves, a full relayout of a level when its quality falls a fixed margin below a fresh one (`docs/research/sota-dynamic.md` C6, C7). The margin is chosen where the result is flat on the matrix, or from counts (REPORT § 8.1).

**Design**
- Production practice: none ships deterministic incremental Leiden; Raphtory and Neo4j GDS recompute.
- A lab prototype on lj and orkut with a fixed random time per edge (base plus 1% runs): incremental Leiden from the previous partition against recomputation; region matching and anchored layout against a fresh map.

**Acceptance criteria**
- [ ] A result file: Q, membership agreement with recomputation, stable-id share, time against recomputation per batch size.
- [ ] A map-stability result: node displacement and region-match share against a fresh layout.
- [ ] A go/no-go note; a go opens product issues in 0.x Dynamic.

**Depends on** {{#m9-04-temporal-segments}}, {{#m4-04-ooc-leiden}}, {{#m8-08-release}}
