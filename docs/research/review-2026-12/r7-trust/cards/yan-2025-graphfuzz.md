---
id: yan-2025-graphfuzz
title: "GraphFuzz: Automated Testing of Graph Algorithm Implementations with Differential Fuzzing and Lightweight Feedback"
authors: Wenqi Yan, Manuel Rigger, Anthony Wirth, Van-Thuan Pham
year: 2025
venue: arXiv preprint (Feb. 2025; no venue found)
arxiv: 2502.15160
record: arxiv:2502.15160
fulltext: https://arxiv.org/pdf/2502.15160
local: /home/tux/graphlab/papers/testing/2025-yan-graphfuzz.pdf sha256:0440cc0bc2428f71ee4ad9718ff85502ffe0d9b1c0c08a202f1acdc9bce8b6ac
read: full
read_parts: [§1–9; Tables 1, 3, 4; Findings 1–5; Appendix A table of bugs not read]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-evaluating-fuzz]
cited_by: []
---
**Problem and contract.** Find logic bugs and crashes in graph-algorithm implementations
(NetworkX, igraph) by differential fuzzing: the same problem solved by two or more
implementations (e.g. Bellman–Ford, Goldberg–Radzik, Dijkstra) must agree.

**How it works.** A graph mutator over a corpus; variants differ in what makes a mutated
graph "interesting" and enter the corpus: code coverage (`cov`), algorithm-specific output
features (`algo`: e.g. number of SCCs and size of the largest, bucketed MST weight),
both (`combo`), or nothing (`none`, pure mutation without corpus growth).

**Results, with their conditions.** 18 algorithms, 9 problems (Table 1), 2 h × 5 trials,
AWS 16 vCPU/32 GB. Coverage plateaus within minutes at 95–100% of reachable lines with
corpora of 2–9 graphs (§ 3.4.1, Finding 1). Speed-up to find each of six bugs over `cov`
(Table 3, means): `algo` 5.7–68× on five bugs and 4,493× on one bug from a single-vertex
seed corpus; with a 10-graph seed corpus `algo` gives 8–822×. `none` beats `cov` (900×
higher throughput, Table 4) but loses to `algo` and `combo` (Finding 4). 24 h campaign on
26 problems: 18 more bugs (3 logic, 15 crashes); bugs in 22 of 26 problems (Finding 5).
Bugs live in corner cases: zero-weight cycles, self-loops, missing nodes.

**Limits.** Python libraries with small graphs; few trials; the 4,493× figure is one bug in
one setup and should not be quoted as typical. Differential mode needs two implementations.

**Takeaways for Everygraph.**
1. **Output features as corpus feedback.** Our oracle draws graphs from a fixed corpus and
   proptest strategies; nothing keeps a graph because its *output* is new. A cheap
   "output-signature" corpus (WCC count and largest size, max core, BFS depth, triangle
   total bucketed, ExactSum PageRank residual bucket) grown nightly would add the diversity
   GraphFuzz shows matters. Where: `crates/everygraph-oracle` nightly, beside m3-16.
   Cost: ~150 lines. Cheapest test: does the signature corpus re-find the six `toy.rs`
   seeded bugs faster than the fixed corpus, at equal wall time (≥ 10 trials, Klees)?
2. Coverage-guided fuzzing of kernels is not worth it (Finding 1); keep cargo-fuzz for
   parsers and decoders, where coverage does pay.
3. Zero-weight edges and cycles are a known bug class: see mcconnell-2011-certifying for
   the checker gap they open in our SSSP invariant.

**Safe claims and do-not-claim.** Safe: "for graph algorithms, coverage saturates with
fewer than 10 graphs, and output-based feedback found the same bugs faster in that study."
Do not say "4,000× faster" without "for one bug, from a one-vertex corpus".

**Citation leads.** GSlicer; Gamera; Klees et al.; NetworkX issue on Goldberg–Radzik;
"Neo4j graph algorithms infographic" categories; MemLock (memory feedback).

**Decision proposed.** experiment — output-signature corpus in the nightly oracle.
