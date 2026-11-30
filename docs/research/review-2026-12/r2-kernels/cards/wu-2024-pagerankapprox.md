---
id: wu-2024-pagerankapprox
title: Efficient and Accurate PageRank Approximation on Large Graphs
authors: Siyue Wu, Dingming Wu, Junyi Quan, Tsz Nam Chan, Kezhong Lu
year: 2024
venue: PACMMOD 2(4), art. 196 (SIGMOD 2025)
doi: 10.1145/3677132
record: crossref:10.1145/3677132
fulltext: https://edisonchan-szu.github.io/publication/PageRank_Approx.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-wu-pagerankapprox.pdf sha256:ef969de862585701ab915606259f8d75a678b3b72e681678be40c8f050a00945
code: https://github.com/szu-pagerank/PageRank @ 2cbeb94f8c57a73880b79e7acb3063ec5c57d4ac (Apache-2.0)
read: partial
read_parts: [abstract, Table 1, §6 summary] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** CUR low-rank approximation of the transition matrix from sampled rows and columns (CUR-Trans), and a Monte-Carlo T² approximation; Python (NumPy, SciPy, NetworKit).

**Results, with their conditions.** 4 × E7-4830 (56 cores), 2 TB: at 0.1% sampled edges, Friendster 198–215 s against NetworKit 535 s; ground truth NetworKit at τ = 1/(100n); errors shown as box plots.

**Limits.** Approximate and random; not an acceleration of the exact method. The README says earlier code "contained bugs".

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject.
