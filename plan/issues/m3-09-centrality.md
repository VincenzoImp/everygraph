---
title: Sampled centralities: betweenness, closeness, harmonic
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:medium, size:L, later
---
**Goal.** Closeness, harmonic and betweenness centrality on large graphs, with a stated error, the same bits at any thread count and budget, and the approximate-results contract.

**Context**
- After 0.1: no 0.1 operation returns an approximate result (`docs/api-sketch.md` § 2.5). The exact centralities are in 0.1: degrees and eigenvector ({{#f2-07-expose-kernels}}).
- In RAM, RRB gives unbiased, deterministic closeness and harmonic centrality with a proven bound (review r2 T17, `docs/research/review-2026-12/r2-kernels/synthesis.md` § 3). Not re-read by the coherence pass (coherence § 2.5 row 39); confirm the bound from the paper before building.
- Streamed, HyperBall (HyperLogLog counters; a union is a per-register max, so order does not matter). Four rules make it bit-identical (decided 2026-11-25, `docs/research/sota-approx-rust.md` § 3 A): a Jacobi double buffer; a seeded fixed hash with the seed of run r from {{#m2-27-counter-rng}}; Ertl's estimator without libm; termination by stabilization. Over budget, Oasis-style partitioning of the counters (FAST'25) changes only the time.
- Betweenness by path sampling, not source sampling: KADABRA's balanced bidirectional BFS sampler with SILVAN's schedule and integer hit counts. Correction (review r2 T16, coherence § 2.4 row 31): the public KADABRA code picks predecessors with a constant weight (`Sp_sampler.cpp` l. 182, `cur_pred += n_paths[v]`); our sampler must weight predecessors by path counts and be checked by a test of its sampling distribution (r2 T7).

**Design.** Production practice: NetworKit and igraph ship RRB-like or sampled estimators with a stated ε; Neo4j GDS samples betweenness. Simplest form: RRB in RAM as the default for closeness and harmonic; HyperBall when the per-node state does not fit; betweenness by the checked path sampler. Every result follows the approximate-results contract (`design/DECISIONS.md`, "Approximate results"; `docs/api-sketch.md` § 2.8): method, seed, samples, guarantee kind, ε and δ or the RSD; precision parameters never derived from the budget or the thread count.

**Acceptance criteria**
- [ ] On graphs where exact values are feasible (com-dblp, com-youtube, amazon), the observed error is within the printed bound; the top-k mode's guarantee holds on its top-100.
- [ ] Hashes identical at 1, 8, 16 threads and two budgets; HyperBall's estimator bit-equal on x86-64, aarch64 and wasm32.
- [ ] The sampler's distribution test passes on graphs with many shortest paths per pair.
- [ ] A like-for-like comparison with NetworKit and the KADABRA/SILVAN codes at equal ε, recorded.

**Depends on** {{#f2-07-expose-kernels}}, {{#m2-27-counter-rng}}, {{#m2-26-core-math}}
