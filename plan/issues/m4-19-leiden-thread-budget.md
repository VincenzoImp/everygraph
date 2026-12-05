---
title: Leiden's reserved peak independent of the thread count
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:medium, size:S, later
---
**Why.** D14 promises the same result at any thread count and any memory budget, and the accountant refuses before it allocates. But production Leiden ({{#m4-01-leiden-production}}) keeps one table per worker, so its reserved peak grows with the thread count. A budget that a run on one thread fits can then refuse the same run on eight. Measured in PR #285 (exploratory): on a 20,000-node nested planted graph, the reserved peak of a 1-thread run refuses an 8-thread run at "quotient weights" (895,608 bytes needed, 344,576 available). The map builder ({{#m4-07-map-hierarchy}}) adds no thread-dependent memory of its own: when the budget refuses regions solved together, it solves them again one at a time. Leiden itself has no such fallback.

**Design.** The same O(p·n) pattern is in NetworKit PLM and GVE-Leiden (r3 T13, both read in full). TeraPart removes it with two-phase processing (salwasser-2024-terapart § III-B, Algorithm 2, read in full): every vertex is first processed with a small fixed-capacity per-thread table; a vertex whose neighbourhood touches more than T_bump clusters is bumped, and bumped vertices are then processed one at a time by all threads over one shared array. Memory is O(n + p·T_bump) instead of O(n·p). In the deterministic mode the bumped vertices are processed in a fixed order inside the same sub-round, so the bits do not change. T_bump is a constant; accept it only where the result is flat across the validation matrix (REPORT § 8.1). Build that bound, so the reserved peak does not depend on the thread count. Re-running with fewer threads after a refusal is the fallback only if the two-phase tables cost time in an interleaved A/B on lj and orkut; the result does not change either way (D14). The refusal names the smallest budget that fits on one thread. The registry entry's counted work ({{#f3-01-leiden-registry}}) states the bound.

**Acceptance criteria**
- [ ] A test builds Leiden and the map tree at 1 thread under an unlimited budget, takes the reserved peak, and runs both again at 8 and 16 threads under a budget of that peak: the same bits, no refusal.
- [ ] The interleaved A/B of the tables against today's per-worker tables (lj, orkut, 16 threads) is recorded.

**Depends on** {{#f3-01-leiden-registry}}
