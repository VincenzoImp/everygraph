---
id: ahmed-2022-graphtango
title: "GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis"
authors: Alif Ahmed, Farzana Ahmed Siddique, Kevin Skadron
year: 2022
venue: arXiv 2212.11935; journal version International Journal of Parallel Programming 2024 (DOI 10.1007/s10766-024-00768-x)
arxiv: 2212.11935
record: arxiv:2212.11935v1 (authors from the paper)
fulltext: https://arxiv.org/pdf/2212.11935
local: /home/tux/graphlab/papers/r9-dynamic/2022-islam-graphtango.pdf sha256:7c3e12371788bcfd584bdeb47d90976f5d4ed8a9b61ee594c9b725e5b39d66ae
code: none checked
read: partial
read_parts: [abstract, §1, design (three degree classes), §5 setup (Ryzen 3900X, 12 cores, SAGA-Bench)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A streaming graph representation with good update and
analytics throughput on any degree distribution.

**How it works.** Three formats by degree: low-degree vertices keep edges inline in one
cache line; medium-degree vertices use adjacency lists; high-degree vertices use an
adjacency list plus an open-addressing hash table for constant-time update lookups
(abstract). Evaluated inside SAGA-Bench on a Ryzen 3900X, 12 cores (§5).

**Results, with their conditions.** Faster than SAGA-Bench's formats on updates and
analytics (abstract); tables not read.

**Limits.** In memory; uncompressed.

**Takeaways for Everygraph.** Same family as Terrace (degree-adaptive containers). The
only transferable point: high-degree vertices dominate update cost; in Everygraph's runs
they dominate merge cost, which the per-list k-way merge handles. No change.

**Safe claims and do-not-claim.** Safe: "GraphTango switches representation by degree."
No numbers.

**Citation leads.** SAGA-Bench; Terrace.

**Decision proposed.** reject as a store.
