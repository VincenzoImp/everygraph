---
title: Node-pair similarity scores and partition comparison
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:low, size:M, later
---
**Goal.** Similarity scores for node pairs (common neighbours, Jaccard, Adamic–Adar, resource allocation) and the comparison of two partitions (NMI, ARI, element-centric similarity).

**Context**
- Link-prediction scores are in 7 of 10 catalogs (r2 `catalogs.md`). Each is a sorted-list intersection per pair, the primitive of triangles ({{#m3-08-triangles}}).
- Partition comparison was planned (r2 § 2 list); element-centric similarity is the measure the quality gates use (r3 T17, {{#m4-05-quality-gates}}).
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: Neo4j GDS node similarity (top-k per node), NetworKit's and igraph's partition comparison.
- Scores for given pairs (a batch) or top-k per node, with ties broken by id; sums in fixed point where they enter a ranking, so the order is thread-independent.
- Partition comparison over two stored community results or columns, by one group-by.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] Scores equal a direct per-pair computation on the oracle graphs; NMI and ARI equal scikit-learn's on the same labels (tests).
- [ ] Top-k results are the same at every thread count (test).
- [ ] Like-for-like comparisons with Neo4j GDS node similarity and NetworKit on the same graphs and threads, recorded.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m3-08-triangles}}, {{#m8-08-release}}
