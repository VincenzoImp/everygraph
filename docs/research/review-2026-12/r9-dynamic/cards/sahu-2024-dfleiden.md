---
id: sahu-2024-dfleiden
title: "A Starting Point for Dynamic Community Detection with Leiden Algorithm"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint
arxiv: 2405.11658
record: arxiv:2405.11658
fulltext: https://arxiv.org/abs/2405.11658
local: /home/tux/graphlab/papers/dynamic/2024-sahu-df-leiden.pdf sha256:6fd1795776f3bad61d6d20354eeddfa9e1592c6a89fabfcf6ca1b029da961c60
code: https://github.com/puzzlef (author's repositories; not cloned)
read: partial
read_parts: [abstract, §4 method (changedCommunities, affected-vertex marking), §5.1 setup, §5.2 results text and Fig. 9 caption]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [sahu-2024-heuristicleiden, bokov-2025-ldleiden, lin-2026-hitleiden]
---
**Problem and contract.** Update a Leiden partition after a batch of edge insertions and
deletions by re-processing only affected vertices: Naive-dynamic (ND), Delta-screening
(DS) and Dynamic Frontier (DF) variants.

**How it works.** Memberships, vertex weights and community totals from the previous
snapshot seed the next run; the variants differ in which vertices are marked affected
(all, delta-screened, or a frontier that grows with moves) (§4). Only the first pass's
local moving is incremental. The implementation is asynchronous: "threads independently
… increasing variability in the final result" (line 605 of our text copy).

**Results, with their conditions.** 64-core AMD EPYC 7742. Mean speedups over static
Leiden of 1.37×, 1.47× and 1.98× (ND, DS, DF) on large graphs with random batch updates;
up to 3.72× at small batches; 1.20× and 1.33× (DS, DF) on real temporal graphs
(abstract and §5; all confirmed at the text).

**Limits.** Not deterministic; batches applied independently to the base graph, so
drift over a long sequence is not measured.

**Takeaways for Everygraph.** The speed-ups are modest (≤ 2× on average) for a large
loss: determinism. For Everygraph, a deterministic incremental Leiden must use
synchronous rounds; the attainable gain is bounded by this paper's numbers plus the
cost of synchrony. Supports "research, after #60" (m9-04), not a 0.x feature.

**Safe claims and do-not-claim.** Safe: "DF Leiden is 1.98× faster on average than
static Leiden on large graphs with random batches (64-core EPYC 7742)." Do not claim
the result equals a static run.

**Citation leads.** Sahu's GVE-Leiden (r3); DF-Louvain; HIT-Leiden; LD-Leiden.

**Decision proposed.** defer (research).
