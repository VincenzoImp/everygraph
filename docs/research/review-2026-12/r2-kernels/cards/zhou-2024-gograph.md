---
id: zhou-2024-gograph
title: Fast Iterative Graph Computing with Updated Neighbor States (TKDE title: GoGraph: Accelerating Graph Processing Through Incremental Reordering)
authors: Yijie Zhou et al. (Northeastern University, China)
year: 2024
venue: arXiv 2024; IEEE TKDE 38(1), 366–379 (January 2026)
doi: 10.1109/TKDE.2025.3623928 (read, owner download)
arxiv: 2407.14544
record: arxiv:2407.14544
fulltext: https://arxiv.org/pdf/2407.14544
local: /home/tux/graphlab/papers/r2-kernels/2024-zhou-gograph.pdf sha256:a50c08227eb02986cbcc6c94892a70def659f3cb2a57c5ffdec6e2f60a605212 (arXiv); /home/tux/graphlab/papers/r2-kernels/2026-zhou-gograph-tkde.pdf sha256:60a08ccca769b7854344a1cefad961cca554c2e650f98d73a108af0c262c3f55 (TKDE)
code: https://github.com/iDC-NEU/GoGraph @ d1a6f7320f21aff29cbaaf496472f662496a89bb (no licence file: ideas only)
read: full
read_parts: [arXiv §I–II, §IV outline, §V, Tables I–II; code test/pagerank-async.cpp (delegated); TKDE §I–VIII, Theorems 1–3, Figs. 1–11 in full, 2026-11-30 (area author); the TKDE supplementary material not read]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Find a vertex order that cuts the rounds of iterative algorithms run in place ("asynchronously"). Same fixed point within the threshold.

**How it works.** A metric M(order) counts "positive" edges (source before destination), a feedback-arc-set objective (NP-hard). Heuristic: remove hubs and isolated vertices, partition the rest (Louvain or METIS), insert vertices greedily where they add most positive edges, then put the removed vertices back. "Async" in the test code is a single-threaded in-place push-delta PageRank with threshold 1e-8.

**Results, with their conditions.** Xeon Gold 6248R, 98 GB; stop at per-vertex change < 1e-6. Table II, cit-Patents (3.77 M nodes, 18.2 M edges), PageRank async rounds: default order 99, DegSort 77, Gorder 76, Rabbit 75, GoGraph 54 (−45%); M/|E| 0.07 → 0.76. Over six graphs (11 k to 4 M nodes): rounds −52% on average, speed-up 2.10×. Jacobi round counts appear only as bars. The reorder time was not found.

**Limits.** Small graphs (largest LiveJournal). The gain needs in-place updates. The partitioner may be randomized. A multi-pass preprocessing step.

**Takeaways for Everygraph.** Only as the vertex order of a deterministic block Gauss–Seidel (see gleich-2010-innerouter): inside fixed blocks, only forward edges within the block help, so the useful metric is M restricted to intra-block edges. The order is a relabel at ingest (m1-14), so no extra pass per iteration. Cheapest test: compute intra-block M/|E| for our ingest order and a BFS order at blocks of 4 K and 64 K nodes; below about 0.2 block Gauss–Seidel will gain little. Licence: none; idea only.

**Safe claims and do-not-claim.** Safe: "Reordering for in-place iteration cut PageRank rounds by 45% on cit-Patents at threshold 1e-6 (GoGraph Table II)." Do not claim: any gain for synchronous (Jacobi) PageRank, or on billion-edge graphs.

**Citation leads.** Gorder, Rabbit order, HubSort (orderings); feedback arc set heuristics; the TKDE version (closed).

**Decision proposed.** experiment, only as the order for block Gauss–Seidel; do not adopt GoGraph itself.

**TKDE version (read in full, 2026-11-30).** The journal text keeps the static method
and adds § V, incremental reordering for evolving graphs: a normalized metric
M' = M/|E|; only an inserted negative edge or a deleted positive edge triggers a move;
Theorem 3 says at most one more edge can turn positive, at the source or the
destination; three heuristics move the vertex with fewer neighbours, the one with more
negative edges, or both. Conditions that matter for us:
- "All graph algorithms" run on a **single-threaded** engine written for the paper
  (§ VI-A). No parallel result exists.
- Static speed-ups (Fig. 7: 2.13× on average, up to 4.46×) are over a **random
  permutation** of the ids; over Rabbit order 1.33×, over Gorder 1.67×. The rounds
  table of the arXiv version (Table II) is not in the journal text (moved to the
  supplement, not read).
- Dynamic runs (Figs. 9–11): incremental reordering cuts end-to-end time (reorder plus
  PageRank) by 40–48% against full reordering by other methods, on US road, a Delaunay
  mesh and two temporal graphs.
No takeaway changes: the static idea still matters only as the order of a deterministic
block Gauss–Seidel (T10), and the parallel case is untested. The incremental part is
r9-dynamic material (an order kept near-good under edge updates).

