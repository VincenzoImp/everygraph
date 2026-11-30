---
id: matam-2019-partitionedvc
title: "PartitionedVC: Partitioned external memory graph analytics framework for SSDs"
authors: Kiran Kumar Matam, Hanieh Hashemi, Murali Annavaram
year: 2019
venue: arXiv 1905.04264 (v2, 2020)
doi: none
arxiv: 1905.04264
record: arXiv:1905.04264
fulltext: https://arxiv.org/abs/1905.04264
local: /home/tux/graphlab/papers/r8-scale/2019-matam-partitionedvc.pdf sha256:e1b50224235f964f5723fbca3e25bba6d96dfeedd3efccca4967c83b478512cf
code: none checked
read: abstract
read_parts: [abstract, §I first page]
retrieved: 2026-11-30
area: r8-scale
cites: [jun-2018-grafboost]
cited_by: []
---
**Problem and contract.** Vertex-centric external-memory analytics on SSDs where only a few
vertices are active per iteration.

**How it works (abstract).** CSR storage for selective loading of active vertices; updates
go to a separate log per vertex interval (multi-log), so each interval is processed by
loading its own log. Active vertex data is logged too, to avoid page-granular read
amplification.

**Results.** Abstract: up to 17.84× over GraphChi-class systems for BFS, 1.19× for
PageRank.

**Limits.** Abstract only. The small PageRank gain fits the expectation that dense
iterations gain nothing from selectivity.

**Takeaways for Everygraph.** One more instance of per-interval update logs (the
Split-Accumulate bucket). Gains concentrate in sparse-frontier kernels (BFS), not
PageRank.

**Safe claims and do-not-claim.** Safe: the abstract's speedups as the authors' claim. No
mechanism claim beyond the abstract.

**Citation leads.** MultiLogVC (the journal follow-up), GraphChi.

**Decision proposed.** reject for now (no new technique beyond Split-Accumulate logs for
our dense kernels).
