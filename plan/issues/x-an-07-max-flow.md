---
title: Maximum flow and minimum cut between two nodes
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:medium, size:M, later
---
**Goal.** The maximum flow value between two nodes and a canonical minimum cut, with a certificate.

**Context**
- Max-flow and min-cut are in 8 of 10 catalogs (r2 `catalogs.md`).
- The flow value is unique, but a flow assignment is not: the result is defined as the value and the canonical cut (the nodes reachable from the source in the final residual graph), which is unique.
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: push-relabel with global relabelling (Boost, Goldberg's code) and Dinic (NetworKit).
- A parallel push-relabel in memory; the per-node and per-entry state counted in the registry entry. No streamed form: the operation is refused, with its smallest budget, when the residual state does not fit.
- Result: the value, the cut's node set, the cut edges.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] Certificate: the cut's capacity equals the flow value, and the flow is feasible (capacity and conservation) on the oracle graphs (strong duality).
- [ ] The canonical cut is the same at every thread count (test).
- [ ] Like-for-like comparisons with NetworKit's Dinic and Boost's push-relabel on the same graphs and threads, recorded.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m8-08-release}}
