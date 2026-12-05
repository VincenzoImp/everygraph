---
title: Minimum spanning forest, biconnected components, articulation points and bridges
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P1, risk:medium, size:M, later
---
**Goal.** Minimum spanning forests and the biconnected structure of a graph (components, articulation points, bridges), deterministic, in memory and streamed where the method allows.

**Context**
- MST is in 10 of 10 catalogs; biconnectivity in 8 of 10 (r2 `catalogs.md`).
- FAST-BCC computes biconnectivity in parallel with O(n) extra space (r2 § 2 list of worth-adding algorithms).
- Borůvka rounds are scans: each round reads the edges once, so a streamed form exists; with ties broken by (weight, edge id) the minimum spanning forest is unique.
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: GBBS's MSF (Borůvka with filtering) and FAST-BCC's code; NetworKit and Neo4j GDS for the sequential baselines.
- MSF by Borůvka over the frontier and group-by primitives, ties broken by (weight, smaller endpoint, edge id), so the answer is unique and thread-independent. Streamed: one pass per round, the forest's union–find state in memory.
- Biconnectivity by FAST-BCC on the symmetric graph: a spanning forest, a low/high labelling, and connectivity on the skeleton.
- Results: the forest as a pair table; component labels per edge; articulation points and bridges as tables.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] MSF certificate: every non-forest edge is at least as heavy as the heaviest edge on the forest path between its endpoints (cycle property), checked on the oracle graphs; total weight equals Kruskal's on small graphs.
- [ ] Metamorphic: removing a bridge increases the component count by one; removing an articulation point splits its component (tests).
- [ ] Like-for-like comparisons with GBBS (MSF, biconnectivity) and FAST-BCC on the same graphs and threads, recorded with any gap and its cause.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m8-08-release}}
