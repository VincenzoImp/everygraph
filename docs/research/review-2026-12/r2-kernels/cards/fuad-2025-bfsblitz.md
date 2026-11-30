---
id: fuad-2025-bfsblitz
title: "BFSBlitz: A Highly Parallel Graph System for Breadth-First Search"
authors: Sakib Fuad, Ashkan Vedadi Gargary
year: 2025
venue: FCPC 2025 (FastCode Programming Challenge), 33–37
doi: 10.1145/3711708.3723444
record: crossref:10.1145/3711708.3723444
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-fuad-bfsblitz.pdf sha256:8e3852eab5faa48a68934649b3aae93b5cfbe480977dbb17c85439145a14dee5
read: full
read_parts: [§1–5, Algs. 1–5, Tables 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: []
---
**Problem and contract.** BFS distances (no parents) on undirected graphs, shared memory.

**How it works.** Direction-optimizing BFS in ParlayLib: top-down with an atomic visited
array, per-thread next frontiers and frontier chunks sized by η/average degree;
bottom-up with a static vertex partition; a vector ↔ bitset frontier switch; graphs
with average degree < 10 run top-down only. VGC local queues were tried and lost
(Table 2).

**Results, with their conditions.** 24 cores (AWS c5d.12xlarge class), 96 GB; 8 contest
graphs. Geomean 1.90 G edges/s; 34.6× over serial BFS and 1.99× over its own best
top-down. No comparison with GAP, GBBS, PASGAL or Toggle Tree.

**Limits.** Distances only; self-relative baselines; parameters (η, α = 23, β = 30) tuned
on the evaluation graphs.

**Takeaways for Everygraph.** None. Nothing here beyond Beamer 2012 and GAP; no
reference to compare our BFS against.

**Safe claims and do-not-claim.** Do not cite as a frontier BFS.

**Citation leads.** The FCPC'25 BFS entries (chen-2025-fcpc-bfs).

**Decision proposed.** reject (not a frontier).
