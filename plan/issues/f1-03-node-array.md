---
title: Past 2^27 nodes: lift the segment limits, a u64-capable index, Windows commit
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** Every operation runs on graphs of more than 2^27 nodes. The per-node array type of {{#f0-02-one-node-array}} (`NodeArray`: one segment on 64-bit targets, a `usize` index, first-touch `Placement`) carries the state of every operation past that size. The default `pagerank()` on a large multigraph runs instead of failing after a plan that said "fits".

**Context**
- Every operation is refused above 134,217,728 nodes: `run.rs` l. 356–388 (`ONE_SEGMENT`), with the same limit noted at `edge_map/view.rs` l. 149, `edge_map/node.rs` l. 404 and 529, `edge_map/mod.rs` l. 245 and 254, `kcore.rs` l. 109 (audit C1). The refusal says "#169 lifts this limit", but #169 only measured (D-03).
- D-01: default Python `pagerank()` (`weight=True`) on a multigraph with more than 2^27 entries fails at run time after a "fits" plan, blaming node state; `unsupported` checks nodes only (`run.rs` l. 372–388, 715, 797, 897–901; run on 8.4 M nodes, 134.4 M entries, `docs/research/review-2026-12/audit/cliffs.md` C2).
- The same 1 GiB segment caps weights (C2), the sibling graph (C21), the raw copy (C22) and the raw tier (REPORT § 3.2).
- r8 E1 (exploratory, `docs/research/review-2026-12/r8-scale/experiments/e1.md`): with one segment as large as needed on 64-bit native targets, 2^29-node path WCC and PageRank run in memory, peaks within 0.3% of the plan, and D-01's case runs. ADR 0002 holds the segment rule as amended with the review.
- REPORT § 6.5: placement and index width are hard to add later. Interleaved and replicated placement cannot be tested on this one-socket host, and huge pages have no measured gain here; both are {{#m9-13-server-cartography}}'s, on machines where they can be measured (ADR 0034). This issue leaves the setting's place in the type.
- #169 (segment size) and #261 (segmented community columns) are merged here.

**Design.**
- Remove every 2^27-node refusal and cap; the per-node array type and the raw copy follow the segment rule (one segment on 64-bit native targets, 1 GiB segments on wasm32).
- D-01: the lift alone fixes it, because the weight column no longer meets a segment cap (r8 E1 ran D-01's case). The planner's feasibility check of today keeps working; the registry's counted work ({{#f1-01-engine-registry}}) later counts every holder from one place.
- Placement: the array's `Placement`, with one value, first touch ({{#f0-02-one-node-array}}). {{#m9-13-server-cartography}} adds interleaved and replicated read-only placement and huge pages. The ledger counts the rounding of whatever pages the page backend gives (transparent huge pages included, as the system sets them).
- The array is indexed by `usize`, so it needs no change for u64 ids; node ids inside kernels stay u32 until {{#m9-07-u64-ids-server-scale}}.
- Eager commit on Windows (REPORT § 6.5, open): Windows commits memory when it is reserved, not when it is touched, so a large array counts against the commit limit at once. The page backend reserves and commits by segment there, and the ledger counts committed bytes. Decide it here, with a test on the Windows runner.

**Acceptance criteria**
- [ ] `rg 'ONE_SEGMENT|#169|issues/169' crates` finds nothing; `unsupported` has no node-count rule
- [ ] D-01's case (a multigraph above 2^27 entries, default `pagerank()`) runs under a budget the plan names, in a test on a generated graph
- [ ] WCC and PageRank on a 2^29-node path and a 2^29-node uniform graph run in memory under the planned budget, peaks within the plan (`systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`); the same cells are in the validation matrix ({{#f1-09-validation-matrix}})
- [ ] The ledger counts page rounding: a test with a forced page size checks reservation ≥ bytes mapped
- [ ] The determinism grid gives the same hashes as before on every graph below 2^27 nodes
- [ ] On the Windows runner, an array larger than the free commit charge is refused by the ledger before the allocation, never by the operating system during the run (a test with a job-object memory limit)
- [ ] Tier-2 review (memory accounting, `unsafe` in the page backend)

**Depends on** {{#f0-02-one-node-array}}
