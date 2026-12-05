---
title: Topological order, cycles with a witness, and cliques
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:medium, size:M, later
---
**Goal.** A topological order of a DAG (or a cycle as proof that none exists), maximal cliques, and k-clique counts, with bounded output.

**Context**
- Topological sort is in 8 of 10 catalogs, cliques in 8 (r2 `catalogs.md`). Citation graphs (DAG-like) are a family of the matrix (REPORT § 8.1).
- Maximal cliques can be exponential in number: the output must be bounded and marked when cut short (`docs/ux-contract.md` M-10, M-11).
- k-clique counting is fast with a degeneracy order and per-node intersections (kClist).
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: Kahn's algorithm with a min-id queue (unique order); Bron–Kerbosch with pivoting in degeneracy order (Eppstein et al.), as igraph and NetworKit ship; kClist for counting.
- Topological order by levels of in-degree peeling with ties by id: unique, thread-independent, streamed (one pass per level).
- Cycle witness: when nodes remain, a cycle among them as the result's proof.
- Cliques on the symmetric graph over the intersection primitive ({{#m3-08-triangles}}); `limit=` with `truncated`.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] Certificates: every edge goes forward in the order, or the returned cycle is a cycle of the graph; every returned clique is a clique and maximal; k-clique counts match an exhaustive count on small graphs.
- [ ] A cut-short clique listing says so and gives the count it reached (test).
- [ ] Like-for-like comparisons with igraph and NetworKit (cliques) and kClist (counts) on the same graphs and threads, recorded.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m3-08-triangles}}, {{#m8-08-release}}
