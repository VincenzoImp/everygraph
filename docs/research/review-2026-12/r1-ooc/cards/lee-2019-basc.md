---
id: lee-2019-basc
title: Pre-Select Static Caching and Neighborhood Ordering for BFS-like Algorithms on Disk-based Graph Engines
authors: Eunjae Lee, Junghyun Kim, Keunhak Lim, Sam H. Noh, Jiwon Seo
year: 2019
venue: USENIX ATC 2019
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc19/presentation/lee-eunjae
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/recent/basc-atc19.pdf sha256:06d0879ff077229fb884f0dbb76c2551200824a44287b647d25586f59e26487f
code: not checked
record: pending (Semantic Scholar answered HTTP 429 on 2026-11-30; resolve in checkpoint 2)
read: partial
read_parts: [title block, § 2.3 ineffectiveness of the page cache with Fig. 2, § 3 BFS-aware static cache (intro and the page-sharing argument), the evaluation passage on the page cache and Basc split (Fig. 7), Table 2]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [yang-2022-ioeorder]
---
**Problem and contract.** BFS-like algorithms (BFS, WCC, and similar) on a disk-based,
semi-external engine (FlashGraph), where each iteration activates vertices "in a rather
random manner".

**How it works.** A static cache (Basc) of edge lists chosen before the run (vertex
pre-selection, GVS) to minimize weighted I/O requests; it takes memory from the page cache,
not in addition to it (§ 3). Vertices whose edge lists would bring in a page that is
otherwise useless are pre-selected. A neighbourhood ordering (Norder) adds locality.

**Results, with their conditions.** § 2.3, Fig. 2 (Twitter, FlashGraph's algorithms): page
cache hit ratios stay low, and "increasing the page cache has little impact on the hit
ratio, improving only by 5 to 10% even with a six factor increase in page cache size".
Evaluation, Fig. 7: with the total of page cache and Basc fixed, performance "consistently
improves as Basc size is increased" from 0% to 90% of the total. Table 2: selection time
grows with K (Twitter: 132 s at K = 1 to 5,612 s at K = 1000); loading Basc 44.8 s on
Twitter. Their machine.

**Limits.** BFS-like kernels on FlashGraph; selection can cost more than a run when K is
large.

**Takeaways for Everygraph.**
- For frontier kernels, memory given to a chosen, fixed set of records is worth more than
  the same memory in an LRU page cache. This is direct evidence for synthesis § 2.2
  lesson 1 and § 2.4 ("which records" matters for frontiers). Where: #46, #45, m7-03.
- A cheap selection (by degree, as IOE-Order's bins) avoids GVS's cost. Test: inside E-R2,
  BFS with a resident set chosen by degree against the same memory as page cache.

**Safe claims and do-not-claim.**
- Safe: on their workloads a 6× larger page cache raised hit ratios by only 5–10%, and
  moving memory from the page cache to a static cache improved performance.
- Do not claim: that this holds for whole-graph scans (PageRank), where every record is
  read each pass.

**Citation leads.** GVS and Norder (this paper); IOE-Order (FAST'22, cites it); FlashGraph.

**Decision proposed.** experiment (E-R2, frontier variant).
