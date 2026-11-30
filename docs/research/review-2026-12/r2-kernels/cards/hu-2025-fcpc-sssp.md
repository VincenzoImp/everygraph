---
id: hu-2025-fcpc-sssp
title: Adaptive Optimizations for Parallel Single-Source Shortest Paths
authors: Runbang Hu, Chaoqun Li, Xiaojiang Du, Yuede Ji
year: 2025
venue: FCPC'25 (1st FastCode Programming Challenge, PPoPP), pp. 53–56
doi: 10.1145/3711708.3723450
record: crossref:10.1145/3711708.3723450
fulltext: ACM, supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2025-hu-fcpc-sssp.pdf sha256:e61583cc178bfeb58c51aba7d6157d4c6ba0ba3dd06a08cff986e3bf51427707
code: none
read: full
read_parts: [§1–5, Tables 1–2, Figs. 1–3]
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping]
cited_by: []
---
**Problem and contract.** Δ-stepping SSSP with a graph-dependent Δ and bucket fusion.

**How it works.** Each adjacency list is sorted by weight, with one extra offset per node
for the light/heavy split; bucket fusion re-relaxes the current bucket locally under a
size threshold; Δ is chosen by graph class (dense small-diameter vs sparse large-diameter).

**Results, with their conditions.** Speedcode, 48 threads, 96 GB. Against serial Dijkstra
only (Table 2): 7.1× mean; slower than serial Dijkstra on three of 11 graphs (collab
network 0.18×, social network 0.40×, kNN 0.21×). Weight-sorted lists: 1.4× mean (Fig. 1).

**Limits.** Serial baseline only; slower than one thread on three graphs; Δ rule needs a
hand-tuned constant.

**Takeaways for Everygraph.** Confirms T9's point that Δ choice is fragile on real
weights. Sorting each list by weight would break our id-sorted lists (a derived layout
only). No decision changes. Where: P7 background.

**Safe claims and do-not-claim.** Safe: "an adaptive Δ-stepping was slower than serial
Dijkstra on three of eleven FCPC'25 graphs." Do not claim: a speed-up over GAP or Wasp.

**Citation leads.** None new.

**Decision proposed.** reject (weak baseline; no new technique for us).
