---
id: vitter-2008-emalgorithms
title: "Algorithms and Data Structures for External Memory"
authors: Jeffrey Scott Vitter
year: 2008
venue: Foundations and Trends in Theoretical Computer Science 2(4), 2006 issue, printed 2008
doi: 10.1561/0400000014
record: crossref:10.1561/9781601981073 (book form)
fulltext: https://www.ittc.ku.edu/~jsv/Papers/Vit.IO_survey.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2008-vitter-emalgorithms.pdf sha256:8666d51c698ada953fb6f94b0b280f91bec46b5021a3f3f26a2f4d25d823d508
code: none
read: partial
read_parts: [Ch. 1 overview, Ch. 3 definition of Sort(N) and disk striping (skimmed), Ch. 9 Batched problems on graphs with Tables 9.1–9.2]
retrieved: 2026-11-30
area: r8-scale
cites: [chiang-1995-emgraph]
cited_by: []
---
**Problem and contract.** The parallel disk model: N items, internal memory M, block B,
D disks. Bounds in I/Os: Scan(N) = N/(DB), Sort(N) = (N/DB)·log_{M/B}(N/B).

**How it works / results.** Table 9.1: list ranking Θ(Sort(V)); connected components and
spanning forests near Sort(E) (deterministic bounds with log factors); maximal
independent set and matching Θ(Sort(E)) or O(Sort(E)). Table 9.2: undirected BFS and
SSSP need `O(√(V·e) + Sort(E) + SF(V,E))` and worse — substantially harder than sorting.
Ch. 9 also notes the functional, scan-based style of Abello et al., which "permits
checkpointing to increase reliability".

**Limits.** Asymptotic bounds; constants and modern NVMe random access (where a 4 KiB
random read is cheap) change the practical picture.

**Takeaways for Everygraph.**
1. *Kernels differ in what the fully external regime costs.* PageRank and min-label WCC
   cost a scan plus a sort-like routing per iteration; BFS and SSSP with external node
   state have no sort-like bound. A fully external BFS or SSSP should not be promised.
   Where: the m9-07 design note (state which kernels the regime covers).
2. *Several drives:* disk striping is optimal for sorting up to constant factors (Ch. 3),
   which supports treating D NVMe drives as one striped device in the cost model.
3. Scan-based phases with no side effects are the natural checkpoint units (Ch. 9) —
   relevant to m9-18.

**Safe claims and do-not-claim.** Safe: the bounds in Tables 9.1–9.2. Do not claim they
predict times on NVMe.

**Citation leads.** Chiang et al. SODA 1995 (time-forward processing); Munagala–Ranade
and Mehlhorn–Meyer BFS; Abello, Buchsbaum, Westbrook (functional EM graph algorithms).

**Decision proposed.** adopt (as the reference for which kernels the fully external
regime may cover).
