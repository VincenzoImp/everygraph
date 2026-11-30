---
id: shun-2015-ligraplus
title: "Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+"
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: DCC 2015
fulltext: https://people.csail.mit.edu/jshun/ligra+.pdf
local: /home/tux/graphlab/papers/r6-systems/query-sota/ligraplus-dcc15.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
record: none fetched
read: partial
read_parts: [setup, Table 2]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** 40 cores (4× E7-8870). com-Orkut, byte code vs raw (Table 2): BFS 1 thread 0.899 vs 0.663 s (1.36×), 40 threads 0.031 vs 0.029 s (1.07×); PageRank 40 threads 0.146 vs 0.158 s (faster compressed).

**Takeaways.** Whole-graph kernels hide decoding when bandwidth-bound; point queries are latency- and instruction-bound, which fits our neighbour gap (2.1-2.5×) against 3-hop (1.0-1.2×) (inference).

**Safe claims and do-not-claim.** Safe: "Ligra+ byte codes ran PageRank on orkut no slower than raw at 40 threads (Table 2)".

**Citation leads.** Ligra+ code.

**Decision proposed.** monitor.
