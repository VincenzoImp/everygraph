---
id: beamer-2015-locality
title: "Locality Exists in Graph Processing: Workload Characterization on an Ivy Bridge Server"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IISWC 2015, pp. 56–65
doi: 10.1109/IISWC.2015.12
record: crossref:10.1109/iiswc.2015.12
fulltext: http://scottbeamer.net/pubs/beamer-iiswc2015.pdf
local: /home/tux/graphlab/papers/r2-kernels/2015-beamer-locality.pdf sha256:73bae3a345ae81f1ecb230fc336174b3943f04b0fe5e44f1ff4ba1865bf8c6c3
code: none read (GAPBS, Ligra, Galois of 2015)
read: full
read_parts: [§I–X, Table I, Figs. 1–15]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, shun-2013-ligra, nguyen-2013-galois]
cited_by: [beamer-2017-propagation]
found_via: citegraph r2-kernels-seeds.tsv (rank 138)
---
**Problem and contract.** What limits optimized shared-memory graph codes (GAPBS, Ligra,
Galois; BFS with parents, SSSP, PageRank, CC, BC) on a two-socket server: memory
bandwidth, latency, the instruction window, TLB, NUMA or SMT.

**How it works.** A parallel pointer-chase microbenchmark sets the ceilings (latency,
outstanding misses, window, page size); performance counters (PCM, PAPI) place 75
workload runs against them; a model MLP = min(MLP_max, window/IPM + 1).

**Results, with their conditions.** 2 × E5-2667 v2 (8 cores, 3.3 GHz, Turbo off), 25 MB
L3, 128 GB DDR3-1600; graphs road, twitter, web (.sk), kron and uniform (Table I).
- No graph run reaches the 10 outstanding misses per core the hardware supports; most are
  limited by the 168-entry reorder buffer because L3 hits make misses rare (§V,
  Fig. 6). Full use of memory bandwidth "could improve performance by 1.3–47× (median
  2.4×)" (§VI, an upper bound from the linear model, not a measured gain).
- Page size (Fig. 8, GAPBS, one thread): 4 KB pages only are ≥ 10% slower than THP in
  19/25 cases; 1 GB pages are ≥ 10% faster than THP in only 4/25.
- NUMA, interleaved: median 1.16× slowdown (Fig. 12). SMT: most gains < 1.5× (Fig. 13).

**Limits.** Ivy Bridge (2013); Zen 4 has a 320-entry reorder buffer and more outstanding
misses per core, so the window limit moves. Single-socket results are a subset of a
two-socket study. The 2.4× is a model bound.

**Takeaways for Everygraph.**
- P0 (is our Friendster pull bandwidth- or latency-bound?): the prior from this work is
  latency/window-bound, with idle bandwidth. That makes P3 (software prefetch a fixed
  distance ahead) worth running and gives it a ceiling to compare with.
- P4 (huge pages): THP is already `always` on this machine (harness records); the prior is
  that 4 KB pages cost ≥ 10% and 1 GB pages rarely gain. P4 should test `madvise`
  against `always` only where the product might run without THP, not chase 1 GB pages.
- Where: P0, P3, P4 in synthesis § 5.

**Safe claims and do-not-claim.**
- Safe: "On an Ivy Bridge server, optimized graph codes left memory bandwidth unused; the
  reorder buffer limited outstanding misses (Beamer et al. 2015)."
- Do not claim: that our kernels are latency-bound, or a 2.4× gain on any machine.

**Citation leads.** Beamer's thesis (2016); "Analysis and Optimization of the Memory
Hierarchy for Graph Processing Workloads" (HPCA'19, hardware); "The Implications of Page
Size Management on Graph Analytics" (IISWC'22, missing).

**Decision proposed.** adopt as the prior for P0, P3 and P4 (no new experiment).
