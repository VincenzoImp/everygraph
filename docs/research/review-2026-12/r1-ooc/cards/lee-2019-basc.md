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
record: pending (Semantic Scholar HTTP 429 on 2026-11-30)
read: full
read_parts: [all 16 pages: §§ 1–7, Algorithm 1, Tables 1–3, Figs. 1–13 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, liu-2017-graphene, pearce-2010-asyncsemiext]
cited_by: [yang-2022-ioeorder, xu-2026-survey]
---
**Problem and contract.** BFS-like kernels (BFS, SP, APSP, diameter, BC, WCC) on
semi-external engines (FlashGraph; also Graphene), where each iteration activates vertices
"in a rather random manner".

**How it works.** A static cache (Basc) of edge lists chosen before the run, taken **from**
the page cache's memory, not added to it (§ 3). Greedy Vertex Selection (GVS) minimizes a
penalty for pages loaded mostly for one vertex's list; K rounds select M/K bytes each (§ 3.2).
Norder: bounded BFS (depth 2) from high in-degree vertices assigns consecutive ids, guided by
the cost model `Σ deg(v)·σ²(nbr(v))` (§ 4).

**Results, with their conditions.** Xeon E5-2683 v4, at most 10 GB of the 128 GB for caching,
one SATA SSD, 8 KiB pages, `O_DIRECT` with FlashGraph's own page cache, 8 compute threads + 1
I/O thread, 10 runs; LJ, WK, TW (1.9 B edges) and two small graphs. § 2.2: edge-list
reference counts are **nearly uniform across degrees** (Fig. 1), so "simply storing
frequently accessed edge lists in memory is not an effective approach". § 2.3: a 6× larger
page cache raised hit ratios by only 5–10%. Basc with GVS: 28.87% faster (harmonic mean)
than the same memory as page cache; **high-degree selection (HighD) and low-degree
selection (LowD) are both worse than GVS**, LowD sometimes worse than page cache alone
(Fig. 6, § 5.3). Moving memory from page cache to Basc improves time monotonically from 0% to
90% (Fig. 7). GVS takes 132 s (K = 1) to 5,612 s (K = 1000) on Twitter; loading 44.8 s
(Table 2), excluded from run times. Basc with Norder: 1.54× over page cache with Gorder.

**Limits.** SATA SSD; selection cost excluded from run times; BFS-like kernels only.

**Takeaways for Everygraph.**
- For frontier kernels, a fixed chosen set beats the same memory as LRU page cache: evidence
  for synthesis § 2.2 lesson 1 and § 2.4.
- **Which records:** Basc measured that picking by degree (high or low) is worse than
  picking by page utility (GVS). IOE-Order later claims degree bins beat Norder + GVS;
  ChunkGraph and ACGraph keep the tiniest lists in the index. The evidence disagrees, so
  § 2.4's "keep the blocks of the highest-degree nodes" is not settled; an experiment must
  compare these choices on our compressed records.
- Basc's selection cost (minutes to hours) only pays for repeated queries.

**Safe claims and do-not-claim.**
- Safe: on their workloads a 6× larger page cache raised hit ratios by only 5–10%, and a
  static cache chosen by GVS beat both degree-based choices.
- Do not claim: that this holds for whole-graph scans (PageRank), where every record is read
  each pass; that high-degree residency is best for frontiers.

**Citation leads.** GVS and Norder; IOE-Order (FAST'22, cites it); FlashGraph; Graphene.

**Decision proposed.** experiment (E-R2, frontier variant, with three resident-set choices).
