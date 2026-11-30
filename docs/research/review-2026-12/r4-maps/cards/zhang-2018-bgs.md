---
id: zhang-2018-bgs
title: "BGS: A Large-Scale Graph Visualization Tool (Big Graph Surfer)"
authors: Fangyan Zhang, Song Zhang, Christopher Lightsey, Sarah Harun, Pak Chung Wong
year: 2018
venue: IS&T Electronic Imaging 2018, Visualization and Data Analysis (VDA), 378-1–378-9
doi: 10.2352/ISSN.2470-1173.2018.01.VDA-378
record: crossref doi:10.2352/ISSN.2470-1173.2018.01.VDA-378
fulltext: owner download (IS&T, open access, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2018-zhang-bgs.pdf sha256:f5f8620daed4e9958c89e8eec2183605d4953a0d2b1680b92204a9e9ca0ffd8e
code: none found
read: full
read_parts: [all 9 pages: architecture, hierarchy, view and visualization modes, case studies, Table 2, discussion]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Explore graphs too large for one machine's memory by a cluster
hierarchy: expand and collapse clusters, search, and show edges between levels.

**How it works.**
- Spark on an HPC cluster builds a Louvain hierarchy and serves filtering and aggregation;
  R/Shiny with visNetwork draws in the browser (Fig. 1).
- Hierarchy view (vertical links) and graph view (links within a level); "crossover edges"
  link an expanded cluster's children to neighbours at other levels. Checking them costs
  m × n candidate pairs for m children and n neighbours.
- Minimum mode (only one expanded path; older expansions collapse) and Add-Up mode (keep
  all expansions); Local-Memory mode (whole graph in the client) and Distributed-Memory
  mode (fetch only the neighbours' and children's data, once per expansion).
- Search shows a node with its hierarchy path, or several nodes with common neighbours.

**Results, with their conditions** (Table 2, cluster size and nodes not stated).
Friendster (65.6 M nodes, 1.8 B edges, 30 GB): clustering 4.2 h, loading 3 min, about 20 s
delay per interaction in Distributed-Memory mode; Facebook (4,039 nodes) and Flight (3,125
nodes): 1–3 s. No user study; the usability claims are the authors' case studies.

**Limits.** The authors': clustering must run before viewing; large memory needed; the
delay grows with the crossover edges of an expansion. Ours: "real time" in the abstract
means about 20 s per expansion on Friendster on an unstated cluster.

**Takeaways for Everygraph.** None new: expand/collapse over a cluster hierarchy is
ASK-GraphView's, already covered; our map shows every level as nested discs with tiles,
so an expansion does not query a back end. Two facts are useful as comparison points:
a 4.2 h distributed Louvain on Friendster, and ~20 s per expansion. Both are distributed
and unspecified, so they are context, not a baseline for our single-machine numbers. The
thesis's sampling benchmark (missing.md M3) is not in this paper.

**Safe claims and do-not-claim.** Safe: "BGS reported about 20 s per expansion on
Friendster after 4.2 h of clustering on Spark (Table 2)". Do not cite "1 billion nodes in
real time".

**Citation leads.** Zhang's PhD thesis (M3); PNNL work by P. C. Wong.

**Decision proposed.** reject as a source of technique; keep as a comparison point.
