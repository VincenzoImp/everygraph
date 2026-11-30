---
id: yu-2023-layph
title: "Layph: Making Change Propagation Constraint in Incremental Graph Processing by Layering Graph"
authors: Song Yu, Shufeng Gong, Yanfeng Zhang, Wenyuan Yu, Qiang Yin, Chao Tian, Qian Tao, Yongze Yan, Ge Yu, Jingren Zhou
year: 2023
venue: ICDE 2023 (arXiv 2304.07458)
doi: 10.1109/ICDE55515.2023.00212
arxiv: 2304.07458
record: s2 citegraph row (DOI 10.1109/ICDE55515.2023.00212); arxiv:2304.07458
fulltext: https://arxiv.org/pdf/2304.07458
local: /home/tux/graphlab/papers/r9-dynamic/2023-layph.pdf sha256:23e71cd1c475c4fdcbc52171d1575839258a2edc5a7f5b46b5ac91eb58ff9bd3
code: none checked
read: partial
read_parts: [§1 introduction incl. the two-layer idea and headline result]
retrieved: 2026-11-30
area: r9-dynamic
cites: [gong-2021-ingress]
cited_by: []
---
**Problem and contract.** Incremental iterative processing (SSSP, PageRank) where a small
change propagates over much of the graph.

**How it works.** Two layers: an upper "skeleton" graph that summarizes dense subgraphs
with shortcut edges, and lower disjoint subgraphs; changes propagate globally only over
the skeleton, then locally in the touched subgraphs (§1).

**Results, with their conditions.** 9.08× faster response on average, up to 36.66×, than
earlier incremental systems (§1).

**Limits.** Needs a precomputed layering; convergence semantics (to tolerance) for
PageRank.

**Takeaways for Everygraph.** A hierarchy of communities (m4-06) is a natural skeleton:
propagation over the quotient graph, then inside touched communities. Interesting for a
future approximate update path; it does not change the exactness rules.

**Safe claims and do-not-claim.** Safe: "Layph limits change propagation to a skeleton
plus touched subgraphs, 9.08× faster on average (ICDE 2023)." No exactness claim.

**Citation leads.** Ingress; Maiter; hierarchical PageRank.

**Decision proposed.** monitor.
