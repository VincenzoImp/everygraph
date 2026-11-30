---
id: liu-2022-batchkcore
title: "Parallel Batch-Dynamic Algorithms for k-Core Decomposition and Related Graph Problems"
authors: Quanquan C. Liu, Jessica Shi, Shangdi Yu, Laxman Dhulipala, Julian Shun
year: 2022
venue: SPAA 2022 (arXiv 2106.03824)
arxiv: 2106.03824
doi: 10.1145/3490148.3538569
record: crossref:10.1145/3490148.3538569; arxiv:2106.03824
fulltext: https://arxiv.org/abs/2106.03824
local: /home/tux/graphlab/papers/dynamic/2022-liu-batch-dynamic-kcore.pdf sha256:71cc7e87b6f0e3230aa8e672f472b116be07c2cdf5efec8dc3c669aee6e42b2c
code: in GBBS (not cloned)
read: partial
read_parts: [abstract, §1 contributions and results summary, §4 level data structure (overview), deterministic-version paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sariyuce-2013-streamingkcore]
cited_by: []
---
**Problem and contract.** Maintain a (2 + ε)-approximation of every vertex's core
number under batches of insertions and deletions, in parallel.

**How it works.** A parallel level data structure (PLDS), inspired by sequential level
structures: vertices sit on O(log² n) levels and move level by level in synchronous
rounds; randomized and deterministic versions are given (§1, §4).

**Results, with their conditions.** 30-core machine with two-way hyper-threading, 11
graphs: up to 114.52× over the best parallel implementation, 544.22× over the best
approximate sequential algorithm, 723.72× over the best exact sequential one (abstract);
graphs orders of magnitude larger than earlier studies.

**Limits.** Approximate; the approximate values depend on the update history.

**Takeaways for Everygraph.** Fast parallel core maintenance exists only in approximate
form. Everygraph's core numbers are exact (m3-07); for appends, either exact sequential
maintenance (`sariyuce-2013-streamingkcore`) for small batches or recomputation. A
labelled approximate variant is possible later but not needed.

**Safe claims and do-not-claim.** Safe: "PLDS maintains (2 + ε)-approximate core numbers
under batches, up to 114.52× faster than the best parallel baseline (30 cores)." Do not
call it exact.

**Citation leads.** GBBS; Sarıyüce et al.; Hanauer et al. survey.

**Decision proposed.** reject for the default; monitor.
