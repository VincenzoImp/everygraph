---
id: jeub-2018-consensus
title: Multiresolution Consensus Clustering in Networks
authors: Lucas G. S. Jeub, Olaf Sporns, Santo Fortunato
year: 2018
venue: Scientific Reports 8:3259
doi: 10.1038/s41598-018-21352-7
arxiv: 1710.02249
record: openalex W2963041679 (arXiv 1710.02249)
fulltext: https://arxiv.org/pdf/1710.02249
local: /home/tux/graphlab/papers/r3-communities/2018-jeub-consensus.pdf sha256:87ce6a43b8166c883e3c37e06b6d105be56298855dcd159102f6085c4b58cc0f
code: none read
read: partial
read_parts: [abstract, introduction (contributions, relation to LF consensus and ModBP), Fig. 1 setup, ensemble-size discussion]
retrieved: 2026-11-30
cites: [lancichinetti-2012-consensus, zhang-2014-significant]
cited_by: []
area: r3-communities
---
**Problem and contract.** Build a hierarchy of significant communities from an ensemble of
partitions across resolutions.

**How it works.** Sample resolutions evenly in the "event" space of modularity; build the
co-classification of node pairs; cluster it with a modularity whose null model is the
ensemble itself, so only co-classification above chance counts; recurse inside each
cluster until no significant sub-cluster remains. It does not find communities in random
networks (introduction).

**Results, with their conditions.** Synthetic benchmarks of 1,000–10,000 nodes with
ensembles of 250–1,000 partitions. The smallest detectable community depends on the
ensemble size and the significance level.

**Limits.** Hundreds of runs; co-classification over node pairs. Not for 10^9 edges.

**Takeaways for Everygraph.** Same stop principle as zhang-2014-significant, from
ensembles. A cheap restriction: co-classification only on edges (what FastEnsemble does),
O(runs × m). For the map, the per-edge support (share of seeds that keep an edge inside
one region) is an uncertainty layer that costs R runs. Where: m4-05, a future m9-10.

**Safe claims and do-not-claim.** Safe: "an ensemble-based null avoids communities in
random graphs (Jeub et al. 2018)". Do not claim feasibility at Friendster scale.

**Citation leads.** lancichinetti-2012-consensus; ModBP; tabatabaee-2025-fastensemble; ECG.

**Decision proposed.** defer (offline evaluator on small graphs).
