---
id: malicevic-2017-multicore
title: "Everything you always wanted to know about multicore graph processing but were afraid to ask"
authors: Jasmina Malicevic, Baptiste Lepers, Willy Zwaenepoel
year: 2017
venue: USENIX ATC 2017, pp. 631–643
doi: none
record: publisher page https://www.usenix.org/system/files/conference/atc17/atc17-malicevic.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/atc17/atc17-malicevic.pdf
local: /home/tux/graphlab/papers/r8-scale/2017-malicevic-multicore.pdf sha256:1ea0c9b337ab634f20b5ed7c0c8396cd42b8937cef84a269864d31e15f182f35
code: https://github.com/epfl-labos/EverythingGraph (not cloned)
read: full
read_parts: [§1–9, Figs. 1–10, Tables 1–4; NUMA section §6 read closely]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Which single-machine graph-processing choices pay off once
pre-processing (building adjacency lists, grids, partitions) is counted, on two NUMA
machines: A (2 × 8-core Xeon E5-2630, 128 GB, 2 NUMA nodes) and B (4 × 8-core Opteron
6272, 256 GB, 4 NUMA nodes) (§2).

**How it works.** One code base (EverythingGraph) with the layouts (edge array, adjacency
lists, grid), push and pull, locks or not, and NUMA-aware partitioning, timed end to end:
pre-processing + partitioning + algorithm.

**Results, with their conditions.**
- *NUMA-aware partitioning* (§6, Fig. 9, RMAT26): PageRank algorithm time improves 1.3× on
  A and 2× on B against random interleaving; end to end it pays only on B (4 nodes).
- BFS: the NUMA-aware version is 3.5× (A) and 1.8× (B) slower end to end, and slower
  **even in algorithm time alone**: a BFS level's vertices sit in one partition, so all
  cores hit one NUMA node (memory contention). On US-Road (high diameter) it is **12×
  slower** than interleaving (Fig. 10).
- Summary (§6): NUMA-aware partitioning has a high pre-processing cost, pays for long
  dense algorithms, and may worsen contention for frontier algorithms.
- Other findings: radix sort to build adjacency is 4.9× faster than the dynamic build;
  push-pull never beat the best single mode once pre-processing is counted (§5).

**Limits.** 2017 hardware, up to 32 cores; RMAT plus a few real graphs; no compression.

**Takeaways for Everygraph.**
1. *Default to interleaved placement for per-node state on NUMA servers.* NUMA-aware
   partitioning is an option only for long dense kernels (PageRank), on ≥ 4 NUMA nodes,
   and must beat interleave in an A/B including its preparation time. Never for BFS or
   other frontier kernels. Where: m9-13 ("NUMA-aware allocation where the scaling runs
   show it pays" — this card says what to test and what to expect). Cost: nothing for
   interleave (one `mbind`/`set_mempolicy` call in the page backend of m2-19).
   Test: PageRank and BFS, interleave vs first-touch vs partitioned, 2- and 4-socket
   rented machines.
2. Pre-processing counts. Any derived layout for NUMA (partitioned copies, grids) is a
   derived representation with a break-even (r5-storage's break-even model).

**Safe claims and do-not-claim.** Safe: "NUMA-aware partitioning made BFS 12× slower than
interleaving on US-Road on a 4-node machine (Malicevic et al. 2017, Fig. 10)". Do not
claim NUMA-awareness never pays: it paid 2× for PageRank algorithm time on 4 nodes.

**Citation leads.** Polymer (missing), Gemini and GraphGrind (r2-kernels), Carrefour,
X-Stream; Zhang et al. (Polymer) for the opposite view.

**Decision proposed.** adopt (interleave by default; partitioning only behind an A/B).
