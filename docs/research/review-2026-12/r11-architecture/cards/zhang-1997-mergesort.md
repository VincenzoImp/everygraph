---
id: zhang-1997-mergesort
title: Dynamic Memory Adjustment for External Mergesort
authors: Weiye Zhang, Per-Åke Larson
year: 1997
venue: VLDB 1997, pp. 376–385
doi: none
record: Semantic Scholar 09649ced3a284432cea922b4636102ad901509b8
fulltext: copy fetched by the earlier review
local: /home/tux/graphlab/papers/io-memory/1997-zhang-dynamic-memory-mergesort.pdf sha256:5f0cd9d88ee84b6e980d650753ac6a136d2a31d72baa2031a36e9d2a765256d9
read: partial
read_parts: [§1, §2.2–2.3, §3.3, start of §3.4, §4]
cites: [pang-1993-sort, pang-1993-pphj, davison-1994-mcrhj]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area.

**Problem and contract.** A real sort implementation that adapts its memory to its input
size and to competing sorts.

**How it works.** Seven sort stages with priorities ranked by how much extra memory helps
in each; per-stage minimum and maximum bounds; an even share per active sort; wait
queues; no memory cut in the middle of a merge step.

**Results, with their conditions.** DEC Alpha 3000/500S, one disk: the static sort goes
external at 3,585 KB, the adaptive one at 29 MB; throughput falls from about 6 to just
over 1 Mb/s when a sort goes external.

**Takeaways for Everygraph.** Rank holders by memory sensitivity per phase (Leiden's local
moving and its aggregation, for example, have different curves). Add a phase field to the
holder profiles of dageville-2002-oracle.

**Safe claims and do-not-claim.** 1997 hardware; do not carry the ratio over to NVMe.

**Decision proposed.** monitor; fold per-phase profiles into the division of § 2.5.
