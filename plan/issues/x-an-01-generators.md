---
title: Graph generators: Erdős–Rényi, R-MAT and Kronecker, Barabási–Albert, configuration model, LFR, lattices
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P1, risk:low, size:M, later
---
**Goal.** Users and our own tests make graphs of a chosen family, size and seed, deterministically, at any scale, streamed into the ingest.

**Context**
- Generators are in 10 of 10 catalogs (r2 `catalogs.md`): the most common family we lack.
- The validation matrix needs Kronecker/R-MAT with swept skew, uniform random graphs, lattices and paths (REPORT § 8.1); the acceptance of ids beyond 2^32 needs Graph500 Kronecker SCALE 33 generated in chunks ({{#m9-07-u64-ids-server-scale}}). The matrix harness ({{#f1-09-validation-matrix}}) has its own generators; once these exist, it uses them.
- KaGen generates each chunk independently from the seed and the chunk number (`funke-2019-kagen`): the output does not depend on the thread count.
- REPORT § 9.6: a family enters a release only with its counted-work formulas, an oracle relation and a certificate. It lands as `experimental` and becomes `stable` by the gates of CLAUDE.md § 6. With the registry ({{#f1-01-engine-registry}}) the kernel and one registry entry are the whole wiring (REPORT § 7).
- r2 T13 and `docs/research/review-2026-12/r2-kernels/catalogs.md`: presence in ten catalogs (NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph, LAGraph, GBBS, BGL, JGraphT) orders the gaps.

**Design**
- Production practice: KaGen (communication-free, seeded per chunk), the Graph500 reference generator, NetworKit's generators.
- `eg.generate(family, n, ..., seed)` and `everygraph generate`: each chunk of edges is a function of (seed, chunk number) through the counter-based RNG already in core (m2-27), streamed into the ingest, so the file is identical for every thread count and budget.
- Families: G(n, m) and G(n, p); R-MAT and Kronecker with Graph500's parameters and a skew parameter; Barabási–Albert; configuration model from a degree sequence; LFR with ground-truth communities (also for {{#m4-05-quality-gates}}); 2-D and 3-D lattices, paths, stars.

**Acceptance criteria**
- [ ] One registry entry per operation, with parameters, result schema, capability sheet and counted work (state bytes per node and per entry, passes or a bound); CLI and Python list it with no other code (test).
- [ ] The determinism grid gives the same bits across thread counts, budgets and sources (test).
- [ ] Planned peaks stay under the budget on the matrix subset; a refusal names the smallest budget, and that budget runs (test).
- [ ] An independent oracle relation, and a certificate that rejects seeded wrong outputs (test names the seeded bugs).
- [ ] The same seed gives byte-identical files at 1 and 16 threads and at two budgets (test).
- [ ] Distribution checks per family: degree distribution against the model (a stated statistical test, fixed seed) and exact edge counts where the model fixes them (test).
- [ ] An interleaved A/B against KaGen and NetworKit's generators for the same family, size and threads is recorded (exploratory).

**Depends on** {{#f1-01-engine-registry}}, {{#m8-08-release}}
