---
title: Vertex colouring, maximal matching and maximal independent set
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:low, size:M, later
---
**Goal.** Deterministic vertex colouring, maximal matching and maximal independent sets, the same answer at every thread count.

**Context**
- Colouring is in 10 of 10 catalogs, matching in 9, MIS in 7 (r2 `catalogs.md`).
- Deterministic reservations and fixed random priorities make these greedy algorithms give the sequential greedy answer in parallel (Blelloch 2012; GBBS uses them).
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: GBBS's colouring (Jones–Plassmann with LLF/LF orders), matching and MIS by deterministic reservations; NetworKit's Luby MIS.
- Priorities from a hash of (seed, node id), so the answer is a function of the graph and the seed only.
- Results: a colour per node; matched pairs; a membership column.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] Certificates: a proper colouring (no edge with equal colours); a matching that is valid and maximal; a set that is independent and maximal; all linear checks on the oracle graphs.
- [ ] The parallel answer equals the sequential greedy answer with the same priorities (test).
- [ ] Like-for-like comparisons with GBBS and NetworKit on the same graphs and threads, recorded; colour counts reported beside times.

**Depends on** {{#f1-01-engine-registry}}, {{#m3-16-metamorphic-oracle}}, {{#m8-08-release}}
