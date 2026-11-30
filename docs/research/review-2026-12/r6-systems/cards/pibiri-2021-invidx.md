---
id: pibiri-2021-invidx
title: "Techniques for Inverted Index Compression"
authors: Giulio Ermanno Pibiri, Rossano Venturini
year: 2021
venue: ACM Computing Surveys 53(6)
arxiv: 1908.10598
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1908.10598.pdf sha256:b9460bd6b7d4b09cb19b98c708e6b4a87d8e25f6cd8e90b875d3b2419404477e
record: arXiv:1908.10598
read: partial
read_parts: [setup, Tables 9 and 11]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** i9-9900K, mmapped and warm. ns per decoded integer (Table 11): VByte (SIMD) 0.96-1.09, partitioned Elias-Fano 0.76-1.31, Roaring 0.50-0.71, Opt-VByte 0.72-0.92. A prefix sum over gaps costs about 0.5 ns per integer and "sometimes dominates".

**Takeaways.** Roaring decodes fastest: supports Roaring for sparse node masks (m7-04). Prefix sums are a real share of our decode cost.

**Safe claims and do-not-claim.** Safe: cite Table 11 with its machine. Do not transfer posting-list numbers to graph lists without saying so.

**Citation leads.** Ottaviano-Venturini PEF (SIGIR 2014, missing).

**Decision proposed.** monitor.
