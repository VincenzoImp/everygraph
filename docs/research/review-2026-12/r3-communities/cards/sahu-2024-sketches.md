---
id: sahu-2024-sketches
title: Memory-Efficient Community Detection on Large Graphs Using Weighted Sketches
authors: Subhajit Sahu
year: 2024 (IPDPSW 2026)
venue: IPDPS Workshops 2026
doi: 10.1109/ipdpsw71298.2026.00082
arxiv: 2411.02268
record: openalex W4404354208 (openalex (same author query))
fulltext: https://arxiv.org/abs/2411.02268
local: /home/tux/graphlab/papers/communities/2024-sahu-sketches.pdf sha256:165d8304eb1bc54c8dc9d4fe1b4019e645d22a01f7e9ab44bbc08457b9dc7942
code: https://github.com/puzzlef/leiden-lowmem-communities-openmp (not read)
read: abstract
read_parts: [abstract, §1, §2 (grep), search summary of the Leiden result]
retrieved: 2026-11-30
cites: []
cited_by: [sahu-2026-lowmemlpa]
area: r3-communities
---
Weighted Misra–Gries sketches replace GVE's per-thread O(n) tables in Louvain, Leiden and
LPA. A search summary reports Leiden with k = 64 slots 3.19× slower at about 1% lower
modularity (not checked at the table). Same verdict as sahu-2026-lowmemlpa: approximate
decisions, so not a strategy of the same contract. 
**Safe claims and do-not-claim.** See the body.

**Citation leads.** sahu-2026-lowmemlpa.

**Decision proposed.** reject (monitor).
