---
id: dhulipala-2024-terahac
title: "TeraHAC: Hierarchical agglomerative clustering of trillion-edge graphs"
authors: Laxman Dhulipala, Jason Lee, Jakub Łącki, Vahab Mirrokni
year: 2024
venue: SIGMOD 2024 (PACMMOD 1(3), 2023) (read as arXiv 2308.03578)
doi: 10.1145/3617341
arxiv: 2308.03578
record: arXiv:2308.03578
fulltext: https://arxiv.org/abs/2308.03578
local: /home/tux/graphlab/papers/r8-scale/2024-dhulipala-terahac.pdf sha256:8e664e92f1167085640a8fbd9371365ed26199af8d086740add6b42a9600d326
read: partial
read_parts: [abstract, §1 (contributions, related single-machine ParHAC scale), §1.1 results summary, dataset list (ClueWeb, Hyperlink from WDC)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** (1+ε)-approximate hierarchical agglomerative clustering (average
linkage) of graphs up to trillions of edges, in few distributed rounds, with a quality
guarantee.

**How it works.** A new notion of (1+ε)-good merges that can be applied inside partitions
independently; each round partitions the graph, merges good edges locally, and contracts.

**Results (§1).** At most 17 rounds over all datasets for ε = 0.1; the residual graph
shrinks geometrically; over 100× fewer rounds than prior distributed approaches; 8.3×
faster than SCC at its best quality and 1.16× better quality; an 8-trillion-edge graph of
31 B web queries. Single-machine ParHAC [their ref. 25] scaled to "several billion
vertices and about 100 billion edges". Datasets include ClueWeb12 and the WDC hyperlink
graph.

**Limits.** Distributed (Google); average-linkage HAC, not modularity; approximate.

**Takeaways for Everygraph.** For m9-13/m9-14, the hierarchy phase at 10^10–10^11 edges
has precedents on one machine (ParHAC) and shows the shape we want: few rounds, geometric
shrinkage, so the serial tail is small. Our Leiden hierarchy's coarse levels are in-RAM
quotients (audit C20); geometric shrinkage means level ≥ 1 fits in RAM when level 0 is
streamed, if the first contraction ratio is large. Test: record the quotient size after
level 0 on Friendster and on the WDC host graph.

**Safe claims and do-not-claim.** Safe: the round counts and shrinkage as reported. Do not
claim HAC quality equals Leiden's.

**Citation leads.** ParHAC (NeurIPS 2022), SCC (Monath et al. KDD 2021), r3-communities'
hierarchy cards.

**Decision proposed.** monitor (cross-reference r3; measure our first contraction ratio).
