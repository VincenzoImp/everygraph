---
id: azad-2020-gapframeworks
title: Evaluation of Graph Analytics Frameworks Using the GAP Benchmark Suite
authors: Ariful Azad, Mohsen Mahmoudi Aznaveh, Scott Beamer, et al. (27 authors)
year: 2020
venue: IISWC 2020
doi: 10.1109/IISWC50251.2020.00029
record: openalex:W3107316479
local: /home/tux/graphlab/papers/kernels/2020-azad-gap-frameworks.pdf sha256:1e6b7e132f7e38fae816111f110dbbfbb22fcc0d00487414e2751f7d82bb3249
read: full
read_parts: [§I–VI, Tables I–V] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, beamer-2012-dobfs]
cited_by: [wheatman-2024-byo]
---
**Problem and contract.** Same-hardware, developer-tuned comparison of GAP, SuiteSparse:GraphBLAS (LAGraph), Galois, GraphIt, GKC and NWGraph on the 30 GAP tests, under a Baseline and an Optimized rule set. GBBS and Ligra are absent.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Xeon Platinum 8153 (32 cores, 64 hyper-threads), 384 GB. No framework beat GAP's BFS on Web, Twitter, Kron or Urand (Baseline, Table V); on Road, Galois (asynchronous) reached 351% and GKC 158%. PageRank: Gauss–Seidel codes (Galois, NWGraph, GKC) beat Jacobi GAP, up to 3.3–3.7× on Road. SSSP: GAP best, mostly from bucket fusion. CC: Afforest wins except GKC on Urand. TC: GKC wins everywhere (SIMD, relabelling).

**Limits.** Developer-run with wide latitude in Optimized; verification ambiguous (a BC bug in GAP was found); one machine; Road timings unstable.

**Takeaways for Everygraph.** Use its Baseline rules for our competitor tables. Gauss–Seidel PageRank is the largest algorithmic win but order-dependent; our block count (counts/gs-count.md) says a deterministic block form keeps little of it on social graphs in input order.

**Safe claims and do-not-claim.** Safe: "On one 32-core machine, no framework beat GAP's BFS on the four low-diameter GAP graphs under the Baseline rules." Do not claim it compared GBBS or Ligra.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the Baseline rules as our benchmark protocol; monitor the rest.
