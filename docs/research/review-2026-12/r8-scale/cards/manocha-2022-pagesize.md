---
id: manocha-2022-pagesize
title: "The implications of page size management on graph analytics"
authors: Aninda Manocha, Zi Yan, Esin Tureci, Juan Luis Aragón, David Nellans, Margaret Martonosi
year: 2022
venue: IISWC 2022, pp. 199–214
doi: 10.1109/IISWC55918.2022.00026
record: crossref:10.1109/IISWC55918.2022.00026
fulltext: https://webs.um.es/jlaragon/papers/manocha_IISWC22.pdf (co-author copy)
local: /home/tux/graphlab/papers/r8-scale/2022-manocha-pagesize.pdf sha256:2bff1bf79ae5560ea516da839776be055a52a1c0915b399699800126572539a5
read: partial
read_parts: [abstract, §1 (Figs. 1–2, contributions), §2.3 Linux THP policy, §3 setup (machine, graphs), §5 selective huge pages (Fig. 5) skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [manocha-2023-hubs]
---
**Problem and contract.** How page size (4 KB vs 2 MB) and Linux's THP policy affect graph
kernels (GAP-style BFS, PageRank, SSSP and others) when memory is under pressure or
fragmented, as on a shared machine.

**How it works.** Characterization on a 2-socket Haswell (E5-2667 v3, 8 cores per socket,
64 GB per socket), with Kronecker-25, Twitter and other graphs. Memory pressure is
emulated by leaving free memory only 3 GB above the working set and fragmenting 50% of
the free memory (§1).

**Results, with their conditions.**
- Fig. 1: with huge pages abundant, 1.63× mean speedup over 4 KB pages; under pressure and
  fragmentation, THP gives 1.02×.
- THP "cannot achieve peak performance when free system memory is near the size of the
  graph workload memory footprint or is just 20% fragmented" (§1).
- The irregularly accessed *property array* (per-vertex state) causes almost all TLB
  misses; access frequency follows degree.
- Selective huge pages for the hot part of the property array (after degree-based
  placement), 0.58–2.92% of the footprint, give 1.26–1.57× over THP under pressure,
  77.3–96.3% of the ideal (§1).

**Limits.** One 2-socket machine; emulated pressure; GAP-like kernels, uncompressed CSR.

**Takeaways for Everygraph.**
1. *Our budgeted runs are the "memory pressure" case by design.* Under a budget close to
   the working set, THP alone gives almost nothing. The page backend of m2-19 should
   request huge pages explicitly for per-node state (`madvise(MADV_HUGEPAGE)` on 2 MiB
   aligned maps; `MAP_HUGETLB` only if the user configured hugetlbfs), and the planner
   should count huge-page rounding in the budget. Where: m2-19, #169 (the state array
   change is the moment to do it). Cost: small; Linux-only; no effect on results.
   Test: PageRank on orkut and Friendster, state with and without `MADV_HUGEPAGE`, under
   `MemoryMax` = budget + 1 GiB, interleaved A/B. The lab's "≤ 10%" was on an idle box.
2. *Hot state first.* Degree-descending ordering puts hot vertices together, so a few huge
   pages cover most misses. Our graph order is the input order; a derived order (r5)
   would help TLB reach too.

**Safe claims and do-not-claim.** Safe: "under memory pressure and 50% fragmentation, THP
gave 1.02× over 4 KB pages for graph kernels on a 2-socket Haswell (Manocha et al. 2022,
Fig. 1)". Do not claim a gain for compressed adjacency, which is read sequentially.

**Citation leads.** manocha-2023-hubs (MICRO 2023); Ingens (kwon-2016-ingens); HawkEye
(ASPLOS 2019); Gill 2020 (page size on Optane).

**Decision proposed.** experiment (explicit huge pages for state arrays under budget).
