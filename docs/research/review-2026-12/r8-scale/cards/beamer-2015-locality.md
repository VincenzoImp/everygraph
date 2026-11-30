---
id: beamer-2015-locality
title: "Locality exists in graph processing: Workload characterization on an Ivy Bridge server"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IISWC 2015, pp. 56–65
doi: 10.1109/IISWC.2015.12
record: crossref:10.1109/iiswc.2015.12
fulltext: https://people.eecs.berkeley.edu/~krste/papers/beamer-iiswc2015.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2015-beamer-locality.pdf sha256:73bae3a345ae81f1ecb230fc336174b3943f04b0fe5e44f1ff4ba1865bf8c6c3
read: full
read_parts: [abstract, §I–VIII, Figs. 1–15; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** What bounds optimized graph codes (GAP, Galois, Ligra) on a
2-socket Ivy Bridge server, measured with hardware counters.

**Results, with their conditions.** Insights (§1): memory bandwidth is **not** fully used;
graph codes have a moderately high LLC hit rate; the reorder buffer fills before the next
LLC-missing loads issue, which limits memory-level parallelism; two threads per core
capture most of the multithreading gain. Remote and interleaved placements lower the
achievable bandwidth (NUMA paragraph, pointer-chase benchmark).
- Machine: 2 × E5-2667 v2 (8 cores, 2-way SMT each); local latency 86 ns, remote
  ≈ 184 ns (§IV).
- *NUMA penalty is moderate.* One socket's 8 cores running from interleaved memory: median
  1.16× slower than local memory, one third of the all-remote loss (Fig. 12). The authors
  conclude that explicit NUMA work has limited room on low-diameter graphs that are hard
  to partition (§V).
- *Page size and TLB.* In the random pointer chase, 2 MB pages with a 16 GB array lost
  much of the bandwidth to TLB refills (32 2 MB entries); 1 GB pages restored it (Fig. 3).
  TLB misses hurt only when a moderate memory bandwidth is in use (§VIII).
- SMT: a second thread per core usually helps, mostly < 1.5× (Fig. 13).

**Limits.** One 2015 Intel machine; no compression.

**Takeaways for Everygraph.** (a) On a 2-socket server, interleave costs a median 1.16×
against an ideal local placement: the upper bound on what NUMA placement can win for
these kernels on that machine. (b) For state arrays of many GB, 2 MB pages may not be
enough for random access; 1 GB pages are the next step (Trident, frontier).
*Memory bandwidth is not the roofline of a random-access
kernel; memory-level parallelism is.* For m9-13's report ("memory bandwidth reported"),
measure achieved bandwidth and compare with a pointer-chase MLP ceiling, not only with
STREAM. Our compressed lists add instructions per miss, which this card predicts lowers
MLP; propagation blocking (r2-kernels) raises it. Test: perf counters (LLC misses,
bandwidth) on orkut PageRank, 1–32 threads, on this machine (cheap, needs perf access).

**Safe claims and do-not-claim.** Safe: the four insights as the authors' findings on that
machine. Do not generalize to AMD or to compressed formats.

**Citation leads.** GAP benchmark (r2-kernels), propagation blocking (r2-kernels card
beamer-2017-propagation), Ainsworth–Jones graph prefetching.

**Decision proposed.** adopt (as the measurement method for m9-13).
