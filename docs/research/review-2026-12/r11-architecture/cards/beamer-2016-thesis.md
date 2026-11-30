---
id: beamer-2016-thesis
title: Understanding and Improving Graph Algorithm Performance (PhD thesis; includes GAIL, the Graph Algorithm Iron Law)
authors: Scott Beamer
year: 2016
venue: UC Berkeley, Technical Report UCB/EECS-2016-153 (GAIL first published at IA3 2015, doi 10.1145/2833179.2833187)
doi: 10.1145/2833179.2833187 (the GAIL workshop paper; not open, Unpaywall is_oa false)
record: Crossref 10.1145/2833179.2833187
fulltext: https://www2.eecs.berkeley.edu/Pubs/TechRpts/2016/EECS-2016-153.pdf
local: /home/tux/graphlab/papers/r11-architecture/2016-beamer-thesis.pdf sha256:e33cdf14ed979286269a33f63ada9dd572a0e5b80432774017723c6ece98b3fd
read: partial
read_parts: [Ch. 1 overview, Ch. 6 §6.1–6.2 (GAIL definition), list of figures of Ch. 5–6]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
**Problem and contract.** Why graph kernels run as fast as they do on a real server, and
a simple model that attributes the time.

**How it works.** GAIL factors kernel time into three measured terms (§6.2):
time = traversed edges × memory requests per traversed edge × seconds per memory request.
The first term is the algorithm's work; the second is cache effectiveness (DRAM requests,
prefetches included); the third is the inverse of the memory bandwidth used. Chapter 5's
characterization finds graph kernels usually latency-bound, not bandwidth-bound: the
cache hit rate, which depends on the graph and the kernel, sets the second term.

**Results, with their conditions.** Case studies on an Ivy Bridge server (Ch. 6) show the
middle term changing with the graph and the implementation; the figures were not read in
detail.

**Limits.** Needs hardware counters to measure the middle term. Not a predictive model by
itself: it explains a run after the fact.

**Takeaways for Everygraph.**
- Our time model (`planner/cost.rs:537-570`) uses one constant per entry per kernel,
  measured on orkut only (`cost.rs:34-42`). It hides GAIL's middle term, which grows when
  the per-node state stops fitting the last-level cache. On Friendster the in-heap
  PageRank costs about 0.96 ns per entry per iteration (34.67 s, 10 iterations,
  3.61 × 10^9 entries, f32, 16 threads; `bench/results/semi-external/
  20261127T002845Z-2510b9c16c0a.jsonl`, `pr-ram`), while the model's constant is
  0.126 ns (`cost.rs:48`, orkut, f64). The official orkut run gives 0.097 ns
  (0.452 s, 20 iterations, f64, mmap, 16 threads; `bench/results/edge-map/
  20261127T000435Z-2510b9c16c0a.jsonl`, `planner-kernels/kernel=pr64/source=mmap/t16`).
  So the per-entry cost differs by about 8–10× between the two graphs (different
  precision too: f32 against f64; arithmetic on official result files).
- An explainable cost model for the planner should carry GAIL's shape: work (entries per
  pass × passes) × a cost per entry chosen by the ratio of the random-access state to the
  cache, calibrated on at least two graphs on either side of the cache size.
- Cheapest test: the existing `planner-kernels` benchmark on orkut, twitter-sym and
  Friendster; fit the per-entry cost against state bytes ÷ L3 bytes.

**Safe claims and do-not-claim.** Safe: "GAIL factors graph-kernel time into edges,
memory requests per edge and seconds per request." Do not claim GAIL predicts time before
a run.

**Citation leads.** Beamer, Asanović, Patterson, "Locality exists in graph processing:
workload characterization on an Ivy Bridge server", IISWC 2015 (Ch. 5 of the thesis);
GAP Benchmark Suite (r2-kernels).

**Decision proposed.** adopt GAIL's factorization as the shape of the time model;
experiment E3 calibrates it.
