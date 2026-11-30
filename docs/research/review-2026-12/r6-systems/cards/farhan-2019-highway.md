---
id: farhan-2019-highway
title: "A Highly Scalable Labelling Approach for Exact Distance Queries in Complex Networks"
authors: Muhammad Farhan, Qing Wang, Yu Lin, Brendan McKay
year: 2019
venue: EDBT 2019
arxiv: 1812.02363
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1812.02363.pdf sha256:dcbe9228b3794035be2307a6d933258d8833d86733743cf21bea19b801396bcb
record: arXiv:1812.02363
read: full
read_parts: [§1-8, Algorithms 1-2, Lemmas 3.7-5.1, Tables 1-3, Figs. 6-9 (full read by me, 2026-11-30)]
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

**Full read, 2026-11-30 (additions).**
- The labelling is deterministic and order-invariant for a fixed landmark set (Lemma 3.11),
  and minimal among highway-cover labellings (Theorem 3.12). That makes the parallel build
  (one BFS per landmark per thread) produce the same index at any thread count: it fits D14
  without extra work, unlike PLL, whose size and content depend on the landmark order
  (Example 3.10).
- A query first takes an upper bound from the labels, then runs a bidirectional BFS on the
  graph with the landmarks removed, bounded by that value (Algorithm 2). Every query that a
  landmark does not cover still reads adjacency lists. Out of core, the cost per query is
  therefore the blocks of that bounded search; the paper measures only RAM. The cheapest
  test in T10 (blocks touched against plain bidirectional BFS) is the right one.
- Pair coverage falls on Friendster with more landmarks, and query time rises beyond 20
  landmarks there (Figs. 7, 9): 20 is a measured default for social graphs, 40 for some web
  graphs.
- Landmarks are the top-degree vertices; distances fit in 8 bits.
