---
id: dubuisson-2026-cpc
title: "Copy, Predict, Code the Rest: Lossless Graph Compression with Decoder-Side Neighbor Prediction"
authors: Dubuisson
year: 2026
venue: arXiv preprint
arxiv: 2605.21510
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2605.21510.pdf sha256:0f841f6f9211b8a9c97177cc0841731ea19b4112f7c3e0fdfefbec66bcb65804
record: arXiv:2605.21510
read: partial
read_parts: [Table 11, § Query latency]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** WebGraph-Java 3.6.12 (w7/m3) random successor list on an EPYC 9655, one thread: 0.38-1.81 µs (Mouse3 7.0 µs), small SNAP and LAW graphs. The new coder: 0.8-107 ms per cold list for 7-56% smaller files, about 8,900× slower; it relies on a decoded-chunk cache.

**Takeaways.** Do not chase bits per edge for query workloads (ADR 0004).

**Safe claims and do-not-claim.** Safe: cite Table 11 with the machine. Do not claim the new coder as a format candidate.

**Citation leads.** its decoded-chunk cache.

**Decision proposed.** reject as a format; monitor.
