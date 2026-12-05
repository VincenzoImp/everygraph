---
title: Exact diameter and eccentricity, and the neighbourhood function by HyperBall
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:medium, size:M, later
---
**Goal.** The exact diameter of a graph and the eccentricity of chosen nodes, and the neighbourhood function (how many pairs lie within distance t), in memory and streamed.

**Context**
- Diameter is in 7 of 10 catalogs (r2 `catalogs.md`). Exact diameters of real graphs need few BFS runs with bounding (iFUB; Takes–Kosters).
- No catalog ships HyperLogLog HyperBall; NetworKit's neighbourhood function is ANF (r2 `catalogs.md`). HyperBall is the streamed centrality method of {{#m3-09-centrality}}; the neighbourhood function shares its counters.
- Each HyperBall iteration is one pass over the edges: a streamed form under a budget.
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: WebGraph's HyperBall (Java), NetworKit's exact diameter, iFUB.
- Diameter by iFUB over the BFS kernel; the result carries the witness pair and its distance, and the bounds reached if stopped.
- The neighbourhood function from HyperBall counters with integer register merges (bit-identical for any thread count); its error bound printed with the result.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] Certificate: a BFS from the witness reaches the other endpoint at exactly the reported distance, and the reported bounds hold on the oracle graphs (exact diameter by all-pairs BFS on small graphs).
- [ ] HyperBall's counters are bit-identical across threads and budgets (test).
- [ ] Like-for-like comparisons: diameter against NetworKit, the neighbourhood function against WebGraph's HyperBall with the same register count, recorded.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m3-09-centrality}}, {{#m8-08-release}}
