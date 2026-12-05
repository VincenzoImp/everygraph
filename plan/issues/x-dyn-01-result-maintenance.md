---
title: Results after an append: carry forward by exact checks, maintain where exact, else recompute
milestone: 0.x · Dynamic
labels: type:feature, area:engine, P1, risk:medium, size:L, later
---
**Goal.** After an append, a stored result is reused when an exact check proves it unchanged, updated when an exact incremental method exists, and recomputed otherwise. The user never gets a result that differs from a recomputation on the same batches.

**Context**
- Exact incremental results exist only for Z-set aggregates and monotone kernels (r9 § 2). Carry-forward after an exact check comes first (r9 R2; REPORT § 4.5).
- R2's checks (r9): (a) a window or as-of-T result when every appended run has `t_min > T` (manifest only); (b) BFS/SSSP with a parent column when every appended edge is "safe" (cannot improve its target; `feng-2021-risgraph` § 5), extended with unreachable rows for new nodes; (c) WCC with min-id labels when no appended edge joins two old components, extended with labels for new nodes from the appended edges alone. The record names the identity it was computed on and the check.
- How often checks pass: 0–13% (up to 50%) of updates change monotone results (`feng-2021-risgraph` Table 4); RisGraph's lead over recomputation ends near batches of 2 M updates for BFS on twitter-2010 (§ 6.4). Beyond that, continue the monotone computation from the stored result.
- The capability sheet of each registry entry gains a field (r9 § 5): "after an append: update | continue | carry forward if check passes | recompute"; "equal to from-scratch: exact | to tolerance | no"; the update's guarantee class. The memo level is a property of the algorithm (`gong-2021-ingress`).
- A result that is not exactly incremental, if updated incrementally, is keyed by base identity and ordered batch list (the R1 chain) and never served for a plain deterministic request (r9 § 5).
- The provenance field for a derived result's inputs is R8 ({{#f1-02-result-model}}).

**Design**
- Production practice: DBSP and Feldera (Z-set incremental view maintenance), Materialize; Iceberg's snapshot lineage for what was computed on which snapshot.
- The planner chooses among the four actions from the capability field and counts: carry forward when a check passes (a manifest read, or a pass over the appended runs only); continue a monotone kernel from the stored result; recompute otherwise. `explain` shows the action and the reason.
- Z-set aggregates (degree counts, pair sums, column statistics) updated from the appended runs.
- Each check is a function of the stored result and the appended runs; it never reads the base adjacency.

**Acceptance criteria**
- [ ] Property test: for random bases and appends on the oracle graphs, every carried-forward, continued or updated result equals the recomputation bit for bit (deterministic kernels).
- [ ] Each check reads only what it declares (I/O counter test: a manifest-only check reads no run).
- [ ] The capability field exists in every registry entry and `explain` reports the chosen action (test).
- [ ] Interleaved A/B of carry-forward and continuation against recomputation for growing batch sizes on lj and twitter-2010 records where each wins (exploratory).

**Depends on** {{#m9-04-temporal-segments}}, {{#f1-01-engine-registry}}, {{#m8-08-release}}
