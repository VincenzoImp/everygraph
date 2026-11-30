---
id: akiba-2013-pll
title: "Fast Exact Shortest-Path Distance Queries on Large Networks by Pruned Landmark Labeling"
authors: Takuya Akiba, Yoichi Iwata, Yuichi Yoshida
year: 2013
venue: SIGMOD 2013
arxiv: 1304.4661
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1304.4661.pdf sha256:11aa6c43bec94cbcd41395fd3c69adc8caef8187d06b66e859f523f0d828bfe7
record: arXiv:1304.4661
read: partial
read_parts: [Tables 3-4]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Xeon X5670, 48 GB. Hollywood (1.1 M nodes, 114 M edges): build 15,164 s, index 12 GB, 15.6 µs per query, 2,098 + 64 labels per node. Full PLL does not finish on orkut and larger in farhan-2019 Table 2.

**Takeaways.** Supports m7-07's "PLL only on a core or a quotient graph".

**Safe claims and do-not-claim.** Safe: cite Tables 3-4 with the machine.

**Citation leads.** core-periphery labelling (Li et al. 2020, missing).

**Decision proposed.** reject full PLL for large social graphs.
