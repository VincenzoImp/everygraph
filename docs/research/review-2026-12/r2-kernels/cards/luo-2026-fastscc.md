---
id: luo-2026-fastscc
title: "Fast-SCC: A Fast Parallel Strong Connectivity Component Algorithm via Identifying Fake-link Subgraphs"
authors: Huizhang Luo, Xiaoyang Hu, Huizhao Feng
year: 2026
venue: SSRN preprint (not peer reviewed)
doi: 10.2139/ssrn.6277055
record: crossref:10.2139/ssrn.6277055
fulltext: owner download (SSRN), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-luo-fastscc.pdf sha256:9e6cbc1bca8b2d7d1fadf96e3dd79bb9624e82a2316e719f31cc0ef853d8d44e
code: https://github.com/FengHuizhao/Fast-SCC (MIT; README read, code not read)
read: full
read_parts: [§1–5, Algs. 1–4, Tables 1–3, Figs. 1–10]
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: []
---
**Problem and contract.** SCCs of a directed graph; a modification of GBBS-VGC (the
VGC SCC of wang-2023-scc, in PASGAL). Same unique answer.

**How it works.** Two changes to the batched multi-pivot reachability:
- **Fake-link edges.** When a search meets an edge into an already-detected SCC, the
  edge is swapped to the end of the vertex's list and a per-vertex `scope` shrinks
  (Alg. 3), so later batches never read it again. A vertex whose scope becomes empty
  is a trivial SCC. This **rewrites the adjacency array in place**.
- **Pivot selection** skips detected and trivial vertices instead of taking a fixed
  slice of the degree order (Alg. 4), which cuts the number of batches 1.08–2.4×
  (Fig. 10). §3.2 also mentions a "scoring function" for pivots that Alg. 4 does not
  contain.

**Results, with their conditions.** Intel Core i9-14900K (the paper says 32 cores and 32
threads; the part has 24 cores and 32 threads), 125 GB, gcc 9.5, mean of 10 runs, load
and output excluded. 10 graphs: LiveJournal, seven k-NN graphs (HH5 to GL20, 10–498 M
edges), two lattices. Table 3 (seconds, Fast-SCC vs GBBS-VGC): GL10 2.306 vs 3.018, GL20
3.198 vs 4.666, LJ 0.051 vs 0.047, SQR 0.170 vs 0.164. Geomean over GBBS-VGC 1.10×
(up to 1.45×); the abstract gives 3.42× over GBBS, §1 and Fig. 7 give 3.89×. Multistep
wins on LJ.

**Limits.** Preprint; one desktop CPU; no social or web graph besides LJ; in-place edge
swaps need a writable private copy of the adjacency.

**Takeaways for Everygraph.** No change: 1.10× over the PASGAL code we already treat as
the reference, at the cost of a mutable adjacency (our lists are read-only and may be
memory-mapped). The pivot-skip rule (skip detected and trivial vertices) is free and
worth copying if we build a batched SCC; it needs only a bitmap.

**Safe claims and do-not-claim.** Safe: "Fast-SCC was 1.10× faster than GBBS-VGC in
geomean on 10 graphs, mostly k-NN graphs, on one desktop CPU (preprint)." Do not cite
3.42× or 3.89× as a frontier gain: that is over plain GBBS.

**Citation leads.** iSpan; Multistep; PASGAL SCC.

**Decision proposed.** reject (not a frontier); note the pivot-skip rule for m3-20.
