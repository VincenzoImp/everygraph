---
title: Oracle: certificates and metamorphic relations that catch wrong answers
milestone: F2 · Engine on every machine
labels: type:infra, area:algorithms, P0, risk:medium, size:M
---
**Goal.** The oracle rejects wrong outputs. Each kernel that exists has a certificate (a witness that a cheap checker verifies) or a metamorphic relation that would catch a wrong answer, and we measure which seeded bugs each catches. It runs now, through the oracle's plug-in harness, with no wait for the registry: every rework of F0 and F1 is then checked by an oracle that catches wrong answers. A kernel added later brings its certificate in its own issue (CLAUDE.md § 6).

**Context**
- The oracle's invariant checkers accepted 10 of 10 wrong outputs: zero-weight cycles in SSSP, over-merged components, too-small core numbers (review r7 E3, `docs/research/review-2026-12/r7-trust/experiments/e3.md`; r7 T2; McConnell et al. 2011, certifying algorithms). Invariants are not certificates.
- The oracle refuses zero weights that the semantics allow (`crates/everygraph-oracle/src/graph.rs`; `docs/spec/graph-semantics.md`). Its fix is {{#f1-10-defects}}'s; this issue adds zero weights to the corpus.
- Metamorphic relations exist for components, cores and degrees in `crates/everygraph-kernels/tests/metamorphic.rs` (R1–R3, PR #218) and SCC in `tests/scc.rs`; none in the oracle itself.
- Correction to this file's earlier evidence: Gamera's 30 of 39 bugs came from fusing or partitioning query patterns, not from splitting the graph (review r7 T8). GSlicer (SIGMOD'25) found bugs in NetworkX, Neo4j and Kùzu with graph-cutting relations.
- PageRank needs a sink test: dangling mass follows the teleport vector (`graph-semantics.md` § 5.1).

**Design.** Certifying algorithms, as LEDA did: a kernel returns, or the checker derives, a witness that is checked in linear time.
- Components: a spanning forest per component (every node joined to its label's root) and no edge across labels.
- BFS and SSSP: distances plus parents; check d(parent) + w = d(v) and d(u) + w ≥ d(v) for every edge (catches zero-weight cycles).
- k-core: each node with core k has ≥ k neighbours of core ≥ k, and the peel order witnesses maximality.
- Triangles (in {{#m3-08-triangles}}, which builds the kernel): counts checked per node against an independent merge on a sample of nodes, and by relation R4.
- Relations, first R2, R3, R5, R7, R11 of the list in `docs/research/sota-testing.md` challenge 2, run through the plug-in harness on every source.

**Acceptance criteria**
- [x] Each kernel that exists today (components, SCC, BFS, SSSP, k-core, degrees, PageRank, eigenvector centrality, Leiden) has a certificate checker or, where none exists (PageRank, eigenvector centrality, Leiden), at least two independent relations; each runs on the CI corpus. Triangles get theirs in {{#m3-08-triangles}}.
- [x] The ten wrong outputs of r7 E3 are rejected (a test replays them).
- [x] Each seeded bug in `toy.rs` is caught by at least one check; the table of which check catches which bug is in `oracle/README.md`.
- [x] Zero weights and a PageRank sink case are in the corpus.
- [x] The relations run above the Python size cap on at least one tier-2 graph in the nightly job. — moved to {{#f2-17-relations-at-scale}} (audit of 2026-12-07)

