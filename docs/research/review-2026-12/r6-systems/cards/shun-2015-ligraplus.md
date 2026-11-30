---
id: shun-2015-ligraplus
title: "Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+"
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: DCC 2015
fulltext: https://people.csail.mit.edu/jshun/ligra+.pdf
local: /home/tux/graphlab/papers/r6-systems/query-sota/ligraplus-dcc15.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
record: none fetched
read: full
read_parts: [§1-5, Figs. 1-5, Tables 1-2 (full read by me, 2026-11-30)]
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

**Full read, 2026-11-30 (additions).**
- Ligra+ compresses only the edge lists. "Vertex offsets into the edge arrays and their
  degrees are stored in a separate array, uncompressed" (§ 3, Graph Storage), because
  edges outnumber vertices. This is the design that T6 (a decoded-offset tier) proposes to
  test against our Elias-Fano offsets: a published system pays plain offsets and degrees
  for fast list location.
- Lists with more than T = 1,000 entries are cut into chunks with a stored offset each, and
  the first entry of each chunk is coded against the source, so one list decodes in
  parallel (§ 3, Parallel Decoding). The space cost is at most |E|/T offsets. A fit for our
  largest lists if intra-list parallelism or random access inside a list is needed.
- Byte codes with run-length headers (groups of up to 64 values of the same byte width)
  decode without a continue bit; nibble codes are smallest and slowest. Sizes: com-Orkut
  950 MB raw against 421-466 MB (Table 1). Twitter PageRank one iteration: 2.68 s raw
  against 2.74 s byte at 40 cores (Table 2).
