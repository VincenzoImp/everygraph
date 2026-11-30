---
id: abello-2021-graphcities
title: "Graph Cities: Their Buildings, Waves, and Fragments"
authors: James Abello, Daniel Nakhimovich, Chengguizi Han, Mridul Aanjaneya
year: 2021
venue: BigVis workshop at EDBT/ICDT 2021 (CEUR Vol-2841)
doi: none
record: CEUR-WS Vol-2841 landing page (no DOI); OpenAlex lookup pending (rate-limited 2026-11-30)
fulltext: https://ceur-ws.org/Vol-2841/BigVis_5.pdf
local: /home/tux/graphlab/papers/maps/2021-abello-graph-cities.pdf sha256:bde07b6534d9e1c29cc5e50261b1b4ba5d5b9aa4779113533a57bd0bcb87cb0b
code: https://github.com/endlesstory0428/Graph-Cities @ 483c6cbf426511abc86aa950c30b3e8693b6cf6d (no top-level licence file; wave-decomposition/LICENSE.md is MIT; the decomposition ships as prebuilt static binaries, no source in the repository)
read: full
read_parts: [paper §1–11 and Table 1; repository README.md, wave-decomposition/README.md, wave-decomposition/LICENSE.md, Graph_City_Web/app_addon.js lines 150–160, 313–340, 520–535, 1580–1830 (data serving)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [abello-2022-gigacities]
---
**Problem and contract.** A visual abstraction of a graph too large to lay out: the edge
set is partitioned into maximal connected "fixed points of degree peeling" (an iterated
edge-peeling decomposition related to k-cores). Each connected fixed point is a 3D
building; a building's floors are "fragments" of its "wave" decomposition. Buildings are
bucketed by a poly-log function of their edge count and placed on a spiral; a street
network is the Delaunay triangulation of bucket positions, weighted by the vertex-set
intersection of buildings. It is not a node-link map and does not place nodes.

**How it works.** Pipeline (README "Commands"; paper §1.1, §4–7): sanitize the edge list
to a binary undirected list with union-find components (`make union`); iterative edge
fixed-point decomposition, writing `layer-X-Y.csv` files whenever a write-out buffer fills
(`wave-decomposition/README.md`, "Peel Layers"); wave and fragment decomposition per fixed
point; connected fixed points by union-find; log bucketization; per-building geometry;
the vertex-intersection "meta graph" for streets. The browser (Three.js) receives only
buildings, bushes and streets; inside a building it shows fragments. A Node.js server
(`app_addon.js`) serves precomputed JSON and, for some views, runs `make` jobs on demand
(`exec(... make GRAPH=${filename} ...)`, line ~524) — a live-mode design with the heap set
to 64 GB (`NODE_OPTIONS=--max-old-space-size=65536` in README).

**Results, with their conditions.** Friendster (65,608,366 nodes, 1,806,067,135 edges):
29,692 connected fixed points, peel value of the core 304, up to 212 waves and 3,279
fragments; the city renders in 11.82 s (Table 1). "All the elements … are built in a few
minutes (excluding I/O time)" (§1.1): no table backs this, no machine is named. The
README says the whole computation "takes about 2 hours on a 64 GB RAM commodity
computer": a project claim with no protocol.

**Limits.** No node positions, so no "where is this node" view; the street network is a
spanning tree from the selected building; the decomposition source is not public (only
static binaries); I/O excluded from the timing; no memory figure for the decomposition.

**Takeaways for Everygraph.**
- *A second hierarchy for the map is possible and cheap: the peeling (k-core-like)
  decomposition.* We already have k-core in the kernels. Fixed points give "dense core vs
  periphery" structure that our community map hides (hubs and periphery, G9 of
  sota-2026-11-26). Where: a results-as-layers overlay (core number per node, per-region
  core histogram), not a second map. Cost: small if k-core results become a layer. Test:
  on lj, the share of regions whose members span ≥ 3 core shells.
- *Summary views at building level need no layout at all*: a poly-log bucket chart of
  community sizes (our region-size distribution) answers "what sizes exist" for 10⁹ edges
  in a few KB. Where: the statistical views of the viewer.
- The on-demand `exec` of `make` with request data in the command string is a command
  injection pattern: a reminder for our live mode (#74) to never build shell commands
  from requests.

**Safe claims and do-not-claim.** Safe: "Graph Cities draws Friendster as 29,692
buildings (paper Table 1)". Do not claim "Graph Cities computes Friendster in a few
minutes" (excludes I/O, no table) or "in 2 hours on 64 GB" as a measurement.

**Citation leads.** Abello & Queyroi, "Fixed points of graph peeling" (ASONAM 2013);
Abello & Nakhimovich, "Graph Waves" (Big Data Research 2022); Graph Thumbnails; the
CG&A 2022 version (abello-2022-gigacities, closed).

**Decision proposed.** monitor; adopt only the idea of core-number layers and size-bucket
summaries.
