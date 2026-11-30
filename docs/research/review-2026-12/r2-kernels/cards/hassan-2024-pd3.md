---
id: hassan-2024-pd3
title: An Efficient Multi-Core Parallel Implementation of SSSP Algorithm with Decreasing Delta-Stepping
authors: Rakibul Hassan, Shaikh Arifuzzaman
year: 2024
venue: IEEE HPEC 2024
doi: 10.1109/HPEC62836.2024.10938422
record: crossref:10.1109/HPEC62836.2024.10938422
fulltext: https://arifuzzaman.faculty.unlv.edu/paper/HPEC24_sssp.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-hassan-pd3.pdf sha256:e7b9ce2163f5a9837fb9b6d23fa1e3fcbe7859cea05030624e4f5e5b96ab905d
read: full
read_parts: [§I–V, Algs. 1–2, Tables I–II, Figs. 4–10] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2020-ordered-graphit, meyer-1998-delta-stepping]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Δ starts at 3× and shrinks by 1.2 per bucket; fusion; degree relabelling; adjacency sorted by weight.

**Results, with their conditions.** i7-13700 desktop, weights [1, 1000], Table II (ms) GAP / PD3: orkut 230 / 223, LJ 165 / 124, Twitter 2117 / 1749, Road-USA 545 / 547.

**Limits.** Unclear whether preprocessing is timed; one setup; no variance.

**Takeaways for Everygraph.** Only the weight-sorted adjacency idea is worth queueing.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject as a baseline claim; a negative-result-style data point (no gain on orkut and roads).
