---
title: Leiden's reserved peak independent of the thread count
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:medium, size:S
---
**Goal.** A budget that fits Leiden on one thread fits it on any number of threads, with the same bits: the reserved peak does not grow with the thread count.

**Context.** D14 promises the same result at any thread count and any memory budget, and the accountant refuses before it allocates. But production Leiden ({{#m4-01-leiden-production}}) keeps one table per worker, so its reserved peak grows with the thread count. A budget that a run on one thread fits can then refuse the same run on eight. Measured in PR #285 (exploratory): on a 20,000-node nested planted graph, the reserved peak of a 1-thread run refuses an 8-thread run at "quotient weights" (895,608 bytes needed, 344,576 available). The map builder ({{#m4-07-map-hierarchy}}) adds no thread-dependent memory of its own: when the budget refuses regions solved together, it solves them again one at a time. Leiden itself has no such fallback.

On Friendster 4 threads reserve 27.6 GB and 16 threads pass 44 GiB (2026-12-06, {{#f3-01-leiden-registry}}).

**Design.** Production practice: the same O(p·n) pattern is in NetworKit PLM and GVE-Leiden (r3 T13, both read in full). TeraPart removes it with two-phase processing (salwasser-2024-terapart § III-B, Algorithm 2, read in full): every vertex is first processed with a small fixed-capacity per-thread table; a vertex whose neighbourhood touches more than T_bump clusters is bumped, and bumped vertices are then processed one at a time by all threads over one shared array. Memory is O(n + p·T_bump) instead of O(n·p). In the deterministic mode the bumped vertices are processed in a fixed order inside the same sub-round, so the bits do not change. T_bump is a constant; accept it only where the result is flat across the validation matrix (REPORT § 8.1). Build that bound, so the reserved peak does not depend on the thread count. Re-running with fewer threads after a refusal is the fallback only if the two-phase tables cost time in an interleaved A/B on lj and orkut; the result does not change either way (D14). The refusal names the smallest budget that fits on one thread. The registry entry's counted work ({{#f3-01-leiden-registry}}) states the bound.

**Decisions.** ADR 0015 is amended with the two-phase tables and their A/B; `T_bump` enters only by the validation-matrix rule, else it is a count of the level (its communities against the budget's share per thread). The entry's counted work ({{#f3-01-leiden-registry}}) states the bound.

**Lane.** Community, block 2 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#f3-01-leiden-registry}}: `everygraph-community`.

**Acceptance criteria**
- [ ] A test builds Leiden and the map tree at 1 thread under an unlimited budget, takes the reserved peak, and runs both again at 8 and 16 threads under a budget of that peak: the same bits, no refusal.
- [ ] The interleaved A/B of the tables against today's per-worker tables (lj, orkut, 16 threads) is recorded.
- [ ] The entry's declared peak is the same at 1, 4 and 16 threads, and the measured reserved peak is at or below it on lj, orkut and a road graph (test)
- [ ] `T_bump` is flat on the validation matrix, or it is a count; the pull request names the matrix run
- [ ] The hash is the same as before the change at 1, 4 and 16 threads on the determinism grid's graphs, or the one change of hashes is recorded in the ADR amendment

**Depends on** {{#f3-01-leiden-registry}}
