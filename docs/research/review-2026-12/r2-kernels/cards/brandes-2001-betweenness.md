---
id: brandes-2001-betweenness
title: A Faster Algorithm for Betweenness Centrality
authors: Ulrik Brandes
year: 2001
venue: Journal of Mathematical Sociology 25(2)
doi: 10.1080/0022250X.2001.9990249
record: crossref:10.1080/0022250X.2001.9990249
fulltext: https://kops.uni-konstanz.de/bitstream/handle/123456789/5739/algorithm.pdf (repository preprint)
local: /home/tux/graphlab/papers/r2-kernels/2001-brandes-betweenness.pdf sha256:3d55ded75164d66bf735ae37bdd60be09b8b53591deba5f89671f28dcc529bfa
read: full
read_parts: [§1–5, Alg. 1, Theorems 6–8] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Dependency accumulation: O(nm) unweighted, O(nm + n² log n) weighted, O(n + m) space.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** The exact oracle for #52's acceptance graphs; for a stable oracle, sum predecessors in CSR order and sources in id order with σ in u128.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as a test oracle.
