---
id: afarin-2025-stablevalues
title: "Analysis of Stable Vertex Values: Fast Query Evaluation Over An Evolving Graph"
authors: Mahbod Afarin, Chao Gao, Xizhe Yin, Zhijia Zhao, Nael Abu-Ghazaleh, Rajiv Gupta
year: 2025
venue: arXiv preprint 2502.10579 (a related IPDPS 2026 paper is "UVVs", missing)
arxiv: 2502.10579
record: arxiv:2502.10579
fulltext: https://arxiv.org/abs/2502.10579
local: /home/tux/graphlab/papers/dynamic/2025-stable-vertex-values.pdf sha256:af90ba72a6369067da92afc624cc7e81b806aaee161cca194e2e65f7b1546478
code: none checked
read: partial
read_parts: [abstract, §1 (intersection-union analysis), scope (path-based monotone algorithms)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [afarin-2023-commongraph]
cited_by: []
---
**Problem and contract.** Evaluate a path-based monotone query (BFS, SSSP and similar)
over a sequence of 25–100 snapshots faster, by finding vertices whose value never
changes across the snapshots.

**How it works.** Run the query on the intersection graph and on the union graph of all
snapshots; for monotone path algorithms these give lower and upper bounds of every
vertex's value in every snapshot; where the bounds are equal the value is known for all
snapshots; only the others are computed per snapshot (§1).

**Results, with their conditions.** 53.2% to 99.8% of vertices have stable values over
25 to 100 snapshots (§1, lines 77–78 of our text copy).

**Limits.** Monotone path algorithms only; preprint.

**Takeaways for Everygraph.** For append-only runs the intersection is the earliest
snapshot and the union the latest, so the bounds are two ordinary runs. A cheap,
exact precheck for as-of sweeps of BFS/SSSP: compute at the first and last time point;
vertices with equal values are done. Complements the one-pass sweep of m7-05 C5.

**Safe claims and do-not-claim.** Safe: "For monotone path queries, intersection and union
graphs bound every snapshot's values; 53.2–99.8% of vertices were stable over 25–100
snapshots (Afarin et al. 2025)." Do not claim it for PageRank.

**Citation leads.** UVVs (IPDPS 2026, missing); CommonGraph; MEGA accelerator (excluded,
hardware).

**Decision proposed.** adopt as an optional precheck in the as-of design; experiment
later.
