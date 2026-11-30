---
id: farhan-2019-highway
title: "A Highly Scalable Labelling Approach for Exact Distance Queries in Complex Networks"
authors: Muhammad Farhan, Qing Wang, Yu Lin, Brendan McKay
year: 2019
venue: EDBT 2019
arxiv: 1812.02363
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1812.02363.pdf sha256:dcbe9228b3794035be2307a6d933258d8833d86733743cf21bea19b801396bcb
record: arXiv:1812.02363
read: partial
read_parts: [§ 5.2-6.3, Tables 1-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** 64× Opteron 6376, 512 GB; queries on one thread in RAM; 20 top-degree landmarks; distance only. Friendster (66 M, 1.8 B): build 135 s with 64 threads (2,229 s on one), index 2.5 GB (8-bit) or 5.2 GB, mean label 19 entries; query 1.091 ms against 534.6 ms for bidirectional BFS; FD 1.435 ms and 11.8 GB; PLL did not finish. Twitter 1.424 ms vs 426.9; orkut 0.224 vs 21.1.

**Takeaways.** The k-landmark design at k = 20 is measured on Friendster (m7-07). Labels are deterministic for a fixed landmark set.

**Safe claims and do-not-claim.** Safe: "Highway labelling answered Friendster distance queries in about 1.1 ms in RAM (Table 3)". Do not claim out-of-core behaviour: not measured.

**Citation leads.** Hayashi et al. CIKM 2016 (missing); Li et al. SIGMOD 2020 (missing).

**Decision proposed.** experiment (m7-07): HL or QbS under a cgroup.
