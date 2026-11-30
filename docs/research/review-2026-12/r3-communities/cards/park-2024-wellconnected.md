---
id: park-2024-wellconnected
title: Well-connectedness and community detection
authors: Minhyuk Park, Yasamin Tabatabaee, Vikram Ramavarapu, Baqiao Liu, Vidya Kamath Pailodi, Rajiv Ramachandran, Dmitriy Korobskiy, Fabio Ayres, George Chacko, Tandy Warnow
year: 2024
venue: PLOS Complex Systems 1(3)
doi: 10.1371/journal.pcsy.0000009
arxiv: 2303.02813 (v2 "Well-Connected Communities in Real-World and Synthetic Networks")
record: openalex W4404059958 (Semantic Scholar 911bda526973cf9f5e5b910ec1b1b9da08e30442)
fulltext: https://arxiv.org/pdf/2303.02813 (latest arXiv version, not the journal text)
local: /home/tux/graphlab/papers/r3-communities/2024-park-wellconnected.pdf sha256:0d82d417eb469e4ce027f4784c94bc0b06ae2b14fcbc29c95a7f246a5d0c9ca9
code: CM pipeline (github.com/illinois-or-research-analytics/cm_pipeline; not read)
read: partial
read_parts: [arXiv v2: §1, results on Open Citations (Fig. 1), definition f(n) = log10 n, Fig. 2 text, CM description]
retrieved: 2026-11-30
cites: [traag-2019-leiden]
cited_by: [tabatabaee-2025-fastensemble, dindoost-2026-wcc]
area: r3-communities
---
**Problem and contract.** Are the clusters of common methods well connected (minimum edge
cut above a slowly growing bound)?

**How it works.** A cluster of n nodes is well connected if its minimum edge cut is above
f(n) = log10 n. The Connectivity Modifier (CM) post-processes a clustering: drop trees and
small clusters, split clusters by min cuts until well connected, re-cluster parts.

**Results, with their conditions.** Open Citations (75 M nodes), Leiden-modularity: "98.7%
of 2,184 clusters ... had a minimum edge cut size of 1". Leiden-CPM at high resolution:
well connected but lower node coverage. Infomap: 5% (orkut) to 92.4% well-connected
clusters, and disconnected clusters up to 75% on orkut.

**Limits.** The bound log10 n is a choice; min-cut cost per cluster; CM lowers coverage.

**Takeaways for Everygraph.** Our Leiden guarantees connectivity, not well-connectedness.
A map region with min cut 1 is a region held by one edge: the map should not show it as a
strong community. Add "share of regions with min cut ≤ log10 n" to the quality protocol
(m4-05), computed on a sample of regions (min cut per region in RAM). Cost: moderate.

**Safe claims and do-not-claim.** Safe: "modularity-Leiden clusters on a large citation
graph were almost all cut by one edge (their Fig. 1)". Do not generalize to social graphs
without our own count.

**Citation leads.** dindoost-2026-wcc; CM++ (JOSS 2024); Wedell et al. 2022; tabatabaee-2025-fastensemble.

**Decision proposed.** adopt the metric in the quality protocol; reject CM in the product (coverage loss).
