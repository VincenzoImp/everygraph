---
title: Shortest paths between nodes
milestone: 0.2 · Queries and the live map
labels: type:feature, area:query, P0, risk:medium, size:M, lab-evidence, later
---
**Goal.** "How are these two connected?": one shortest path, all shortest paths (bounded) and k shortest paths between nodes, unweighted and weighted, with constraints, budgets and timeouts, and a documented choice among equal paths that does not depend on threads, regime or budget.

**Context**
- The investigator's core question. Lab, idle, single thread, in-process kernel, p50: bidirectional BFS 0.13–0.47 ms on raw arrays and 0.16–0.56 ms on the default storage, lj and twitter-2010 directed (#118, FINDINGS § M1-13). Neo4j (6.4 ms) and embedded engines (0.3–4.8 s) were measured through their query interfaces, a different level; report both levels in our benchmarks.
- Tails on hubs: twitter-2010 path p99 32.3 ms raw, 27.3 ms default storage (#118, graph in heap).
- Moved to 0.2 by the review of 2026-12 (REPORT § 9.1, "Cut from 0.1").
- SSSP in 0.1 returns distances only ({{#f2-07-expose-kernels}}); its parent column is added here.

**Design.** Bidirectional BFS and bidirectional Dijkstra, as every graph database and routing engine ships them. A registry entry per query form ({{#f1-01-engine-registry}}).

**Scope**
- [ ] Bidirectional BFS; on directed graphs the target side expands in-edges ({{#m2-11-in-adjacency}}).
- [ ] Bidirectional Dijkstra on a per-pair cost column (kernels read pairs, never per-event columns, ADR 0028). A step's cost is the smallest non-null event cost of its pair; under `duplicates="sum"` the stored sum, under `"collapse"` the kept row's value; a pair whose costs are all null is not used; a kept loop is never a step; a negative, NaN or ∞ cost is `InvalidInput` (3) (`docs/spec/graph-semantics.md` § 4.2, § 6).
- [ ] Results: one shortest path, all shortest paths (bounded), k shortest; a path as node ids with edge properties.
- [ ] Constraints: maximum hops, node and edge filters (a view), an avoid-set.
- [ ] Budgets and timeouts; a batch-pairs API.
- [ ] A parent column for single-source SSSP, and its tie rule in `docs/api-sketch.md` § 2.12.

**Acceptance criteria**
- [ ] Verified against plain BFS and Dijkstra on 1,000 random pairs per tier-2 graph, and by a path certificate built here in the oracle (d(a,c) + d(c,b) = d(a,b) on a returned path; kernels return no paths before this issue).
- [ ] Among equal paths, the one returned and the order of alternatives follow the documented rule and are the same at any thread count, regime and budget (tested). A step reports the earliest edge of its pair inside the view (for a weighted path the cheapest, earliest among equal costs) and the pair's number of edges (`docs/api-sketch.md` § 2.12).
- [ ] A constrained query (at most 4 hops, avoid the top-100 hubs) runs on Friendster.
- [ ] A like-for-like comparison of p50 and p99, at the kernel level and through the Python call, with the best known in-process implementation on twitter-2010, recorded.

**Design reference.** `docs/api-sketch.md` § 2.12 and the path story; `design/DECISIONS.md`.

**Depends on** {{#f2-07-expose-kernels}}, {{#m2-11-in-adjacency}} (directed paths), {{#m2-34-build-columns}} (weighted paths)
