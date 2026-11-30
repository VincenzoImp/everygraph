---
id: wen-2016-semicore
title: I/O Efficient Core Graph Decomposition at Web Scale
authors: Dong Wen, Lu Qin, Ying Zhang, Xuemin Lin, Jeffrey Xu Yu
year: 2016
venue: ICDE 2016
doi: 10.1109/ICDE.2016.7498235
arxiv: 1511.00367
record: s2:a5507f52e6ee74bf221eb3231120fb5a45d89444
fulltext: https://arxiv.org/pdf/1511.00367v1
local: /home/tux/graphlab/papers/r2-kernels/2016-wen-semicore.pdf sha256:2dd9a36a0527b4ac09984ebd085005819d6b5fa6bcfa464d5352c8e7dcffcd39
read: full
read_parts: [§I–IV, §VI-A, §VI-C, Alg. 3–5, Theorems 4.1–4.2, Table I, Figs. 3, 9; maintenance §V, §VI-B skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [montresor-2013-distkcore]
cited_by: []
---
**Problem and contract.** Exact core numbers semi-externally: node arrays in RAM, edges read sequentially from disk.

**How it works.** Locality fixpoint core(v) = max k with ≥ k neighbours of core ≥ k, from degrees; in-place updates in id order; SemiCore* keeps cnt(v) and recomputes v only if cnt(v) < core(v).

**Results, with their conditions.** One thread, Xeon 3.4 GHz, 16 GB, HDD. Orkut (§IV-C): SemiCore* 16.3 s (12 MB reported), in-memory BZ 18.4 s (1070 MB), EMCore 63.2 s. Basic SemiCore passes: Twitter 62, UK 2137, ClueWeb (978 M nodes, 42.6 B edges) 943, under 4.2 GB. Updated nodes per pass on Twitter: 10 M → about 1 M (pass 5) → < 2 K from pass 30 (Fig. 3).

**Limits.** Single-threaded; the pass count depends on vertex order and in-place updates; log-scale bars except orkut; "12 MB" for two arrays of 3.07 M entries looks too low (check).

**Takeaways for Everygraph.** The second k-core strategy with the same answer for the streamed source (m3-03): 8 B per node (core + cnt). Jacobi passes give a pass count independent of threads and budget; fixed-block in-place passes keep it deterministic too. Tests: orkut Jacobi passes ≤ 3× Gauss–Seidel passes with identical core numbers; SemiCore* bytes read ≤ 10 full scans on twitter.

**Safe claims and do-not-claim.** Safe: "semi-external k-core with O(n) memory and sequential scans." Do not claim faster than in-memory in general.

**Citation leads.** "K-core decomposition on super large graphs with limited resources" (arXiv 2021); EMCore; Sarıyüce streaming k-core.

**Decision proposed.** adopt as the reference algorithm for the streamed k-core (m3-03); experiment on pass counts first.
