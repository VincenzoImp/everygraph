---
id: lin-2026-hitleiden
title: "Maintaining Leiden communities in large dynamic graphs (HIT-Leiden)"
authors: Chunxu Lin, Yixiang Fang, and co-authors (see arXiv record)
year: 2026
venue: arXiv preprint
arxiv: 2601.08554
record: arxiv:2601.08554
fulltext: https://arxiv.org/abs/2601.08554
local: /home/tux/graphlab/papers/dynamic/2026-lin-maintaining-leiden.pdf sha256:d01978b44bc018c874dba7e2db93701e88c09076b69b81cd62a61abc67873e95
code: none checked
read: partial
read_parts: [abstract, §I, method overview (incremental movement, incremental refinement, incremental aggregation with per-level connected components), experiment setup line, production case studies (Fig. 23–24 text)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
---
**Problem and contract.** Keep a Leiden hierarchy current under batches of edge updates
at ByteDance scale (anomaly detection, social recommendation, Graph-RAG summaries).

**How it works.** The whole hierarchy is kept: per level, the sub-communities as
super-vertices, and the connected components that refinement needs; updates propagate
level by level (incremental movement, refinement, aggregation) (abstract, §I).

**Results, with their conditions.** "Up to five orders of magnitude" faster than earlier
dynamic Leiden on small batches (abstract); 7.7× in one production case and 56.1× for
Graph-RAG with 0.8% of the token cost (Fig. 23–24 text); Intel Xeon Platinum (setup
line). The implementation is sequential.

**Limits.** Sequential; no determinism discussion; equality with a static run not
claimed.

**Takeaways for Everygraph.** Keeping the hierarchy and per-level aggregates is the
right state for incremental community updates — the same state Everygraph's hierarchy
artifact (m4-06) stores with integer weights. Evidence that the stored hierarchy is
"incrementally useful" if Everygraph ever builds this. No reservation beyond keeping
m4-06's exact integer aggregates.

**Safe claims and do-not-claim.** Safe: "HIT-Leiden maintains the full hierarchy with
per-level component information." Do not quote "five orders of magnitude" without
"up to" and the batch size.

**Citation leads.** Production users (ByteDance); Graph-RAG community summaries.

**Decision proposed.** monitor.
