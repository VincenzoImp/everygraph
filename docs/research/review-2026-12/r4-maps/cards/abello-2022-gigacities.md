---
id: abello-2022-gigacities
title: "Giga Graph Cities: Their Buckets, Buildings, Waves, and Fragments"
authors: James Abello, Haoyang Zhang, Daniel Nakhimovich, Chengguizi Han, Mridul Aanjaneya
year: 2022
venue: IEEE Computer Graphics and Applications 42(3):53–64
doi: 10.1109/MCG.2022.3172650
record: crossref doi:10.1109/MCG.2022.3172650; PubMed 35511855
fulltext: supplied by the owner (review-2026-12/found.tsv, status found)
local: /home/tux/graphlab/papers/found/10_1109_MCG_2022_3172650.pdf sha256:20ac1ce6967db66b026f656b1163bc697a7da156b44165927212b26fb761f309
code: see abello-2021-graphcities
read: full
read_parts: [all sections, Table 1, Figs. 1–4]
retrieved: 2026-11-30 (full text read in round 2)
area: r4-maps
cites: [abello-2021-graphcities]
cited_by: []
---
**Problem and contract.** An overview of a graph too large to lay out: partition the
edges into fixed points of degree peeling, decompose each into waves and fragments, and
draw each connected fixed point as a 3-D building on a spiral, grouped in log-size
buckets, with a street network between buildings that share vertices.

**How it works.** Input: an edge partition into fixed points, "assumed" given (the
"Problem Formulation" and "What is a Graph City" sections; the iterative edge
decomposition of Abello–Queyroi 2013). Waves from minimum-degree seed sets; floors =
fragments; a Meta-DAG of fragment components per building. Buckets i hold fixed points of
size log^{i−1} n < s ≤ log^i n; one building per (bucket, peel) sub-bucket, others as
L-system bushes. Streets = Delaunay triangulation of building positions, weighted by
Jaccard overlap of vertex sets. A 2-D glyph map indexes every (peel, bucket) cell.
"All the algorithms used here are linear both in time and storage."

**Results, with their conditions.** Table 1, Friendster = SNAP com-Friendster
(65,608,366 nodes, 1,806,067,135 edges): 29,692 connected fixed points, core peel 304,
max 212 waves, max 3,279 fragments; wave decomposition 501.45 s; city render 11.82 s.
Movies 115 M edges: 15.42 s and 3 s. Patents 16.5 M: 1.93 s and 3.3 s. No machine, no
memory, no I/O time, and the edge decomposition itself is not timed. No user study:
"we are currently identifying a list of basic tasks … to conduct … user experiments".

**Limits.** The decomposition source is not public (abello-2021-graphcities); times
exclude I/O and the peeling; no evaluation of what users learn.

**Takeaways for Everygraph.**
- Confirms the earlier card: Graph Cities is an alternative overview (core structure),
  not a node map. The cheap parts to take stay the same: a size-bucket chart of regions
  and a core-number layer (§ 4 rows). The new number: a wave pass over Friendster takes
  about 8 minutes on their (unstated) machine after peeling.
- The "glyph map" (peel × log-size grid, one glyph per cell) is a compact index of a
  billion-edge graph's dense parts; it fits our "graph profile charts" (m6-09).

**Safe claims and do-not-claim.** Safe: "Graph Cities decomposed Friendster into 29,692
connected fixed points; the wave step took 501 s (machine not stated)". Do not claim
"a few minutes end to end": peeling and I/O are excluded.

**Citation leads.** Abello & Queyroi 2013 (fixed points of graph peeling); Abello &
Nakhimovich 2020 (graph waves); Yoghourdjian et al. 2018 (graph thumbnails); Zhang,
Wang, Parthasarathy 2017 (terrain metaphor).

**Decision proposed.** monitor; take the glyph-map idea for m6-09.
