---
id: graph500-2026-spec
title: "Graph 500 benchmark specification (BFS and SSSP kernels)"
authors: Graph 500 Steering Committee
year: 2026
venue: specification page https://graph500.org/?page_id=12 (read 2026-11-30); background Murphy et al., "Introducing the Graph 500", Cray User Group 2010
doi: none
record: web page
fulltext: https://graph500.org/?page_id=12
local: none
read: full
read_parts: [§ generator (Kronecker parameters, edgefactor, SCALE), problem classes table, vertex permutation, randomness, validation rules for BFS and SSSP, data widths]
retrieved: 2026-11-30
area: r8-scale
cites: [leskovec-2010-kronecker, chakrabarti-2004-rmat]
cited_by: []
---
**What it specifies.** A Kronecker generator with initiator A = 0.57, B = 0.19, C = 0.19,
D = 0.05; N = 2^SCALE vertices; M = 16·N edges. Classes: toy SCALE 26 (17 GB), mini 29
(140 GB), small 32 (1 TB), medium 36 (17 TB), large 39 (140 TB), huge 42 (1.1 PB).
Vertex labels must be randomly permuted and edges shuffled before kernel 1. Pseudorandom
generation is allowed; no fixed seed is required (the reference driver uses seed 103), so
exact results do not match across implementations. Validation: the BFS/SSSP tree has no
cycle, tree edges differ by one level (or by at most the weight), every input edge
respects the level/distance bound, the tree spans the component, parents are joined by
real edges. **At least 48 bits per vertex number.**

**Takeaways for Everygraph.**
1. *SCALE 32 is the first class whose vertex range is 2^32*; with our dense renumbering only
   non-isolated vertices get ids, so n may fall below 2^32 − 1, but the ingest refuses
   2^32 or more keys (ingest `ids/mod.rs:348`, MAX_NODES = 2^32 − 1). SCALE 33 (8.6 B
   vertices, 137 B edges, about 2.2 TB as a 16-byte edge list; arithmetic) is the clean
   synthetic test above 2^32 for m9-07. It must be generated deterministically and
   streamed, not stored as text.
2. *Validation by certificate, not by digest*, is the Graph500 way; our D14 contract gives
   identical digests instead, which is stronger, but a certificate check scales to graphs
   we cannot run twice. Where: r7-trust (certifying checkers).
3. Graph500 RMAT has tiny diameter (gill-2020-optane): not a proxy for web crawls.

**Safe claims and do-not-claim.** Safe: the parameters and classes as quoted. Do not
claim our results are Graph500-conformant (timing rules, 64 roots, and validation are not
implemented).

**Citation leads.** Murphy et al. 2010 (CUG); Graph500 reference code; KaGen
(funke-2019-kagen); TrillionG (missing).

**Decision proposed.** adopt (SCALE 33 Graph500 Kronecker, seeded, as m9-07's synthetic
acceptance graph).
