---
id: kaestle-2015-shoal
title: "Shoal: Smart allocation and replication of memory for parallel programs"
authors: Stefan Kaestle, Reto Achermann, Timothy Roscoe, Tim Harris
year: 2015
venue: USENIX ATC 2015, pp. 263–276
doi: none
record: publisher page https://www.usenix.org/system/files/conference/atc15/atc15-paper-kaestle.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/atc15/atc15-paper-kaestle.pdf
local: /home/tux/graphlab/papers/r8-scale/2015-kaestle-shoal.pdf sha256:698e6be668235cac43f8b95eec116d1116c8c44bc01b1f3e998ec34fda068dc1
read: full
read_parts: [abstract, §1–7, Tables 1–3, Figs. 1–10; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [psaroudakis-2018-smartarrays]
---
**Problem and contract.** Choose the NUMA placement of each array from its declared access
pattern, instead of from OS heuristics.

**How it works.** Arrays are allocated through an API that takes an access annotation
(read-only, indexed only, partitioned by thread). The runtime picks replication (only for
read-only arrays: keeping replicas consistent cost more than it saved, §3), distribution,
or partitioning, plus large pages. A Green-Marl compiler emits the annotations.

**Results, with their conditions.** 8 × 8-core AMD Opteron (64 cores): Green-Marl PageRank
and other workloads almost 2× faster than the original, and better than Carrefour's
online page migration, which can harm by moving pages back and forth (§5, Fig. 4).
Streamcluster: 4× by replacing one array (large pages and replication).

- Placement policy (Fig. 2): partition if the array is accessed only by index; replicate
  if it is read-only; otherwise distribute over all memory controllers; large pages if
  available. Partitioning needs a static OpenMP schedule so that work runs next to its
  partition.
- Costs: replication raises initialization time (each replica touched on its node, then
  a copy from the master; Fig. 8); the total time still fell. Writeable replicas lost to
  distribution once consistency had to be kept (§5.4, Table 3). Large pages "not always
  optimal", but better on average; they also cut allocation time (fewer first touches).
- DMA engines for copies gave about 10% with all threads free (§5.5); rank-array copies
  were only 1–5% of PageRank time.

**Limits.** Old 8-socket AMD machines with a high NUMA factor; small set of workloads.

**Takeaways for Everygraph.** Same lesson as psaroudakis-2018-smartarrays, with two
details: replicate only read-only arrays, and prefer a static choice from the known access
pattern over online migration. Our kernels know each array's pattern at plan time, so the
planner can choose the placement and print it in the plan document.

**Safe claims and do-not-claim.** Safe: "static, annotation-driven placement beat online
page migration (Carrefour) on a 64-core 8-socket machine (Kaestle et al. 2015, §5)".

**Citation leads.** Carrefour (Dashti et al., ASPLOS 2013), Green-Marl, smart arrays.

**Decision proposed.** adopt (static placement chosen by the planner).
