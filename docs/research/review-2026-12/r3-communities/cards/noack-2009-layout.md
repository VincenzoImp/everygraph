---
id: noack-2009-layout
title: Modularity clustering is force-directed layout
authors: Andreas Noack
year: 2009
venue: Physical Review E 79, 026102
doi: 10.1103/PhysRevE.79.026102
arxiv: 0807.4052
record: openalex W2047583926 (arXiv 0807.4052)
fulltext: https://arxiv.org/pdf/0807.4052
local: /home/tux/graphlab/papers/r3-communities/2009-noack-layout.pdf sha256:158bffb909d0f5cbe9cf67f63775286b6e8ce4c7c1d898eae141b946a149d615
code: none
read: partial
read_parts: [abstract, §II energy models and modularity, §III–IV main result statements, discussion of interpretability]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
---
**Problem and contract.** Relates layout quality (attraction–repulsion energy) to
clustering quality (modularity).

**How it works.** The (a, r)-energy models with edge attraction and degree-weighted
repulsion subsume modularity: layouts of optimal energy are relaxations of clusterings of
optimal modularity (LinLog when a = 0, r = −1).

**Results, with their conditions.** Theory plus small examples.

**Limits.** Optimal layouts and optimal clusterings, not what heuristics reach.

**Takeaways for Everygraph.** Supports Q2: a modularity hierarchy and a degree-repulsion
force layout tell the same story, so a map built from both is internally consistent. It
also means the layout will draw modularity's random-graph "communities" as visual clusters
too: the map's honesty cannot rely on the layout to expose weak splits. Where: r4-maps
(layout), m4-07.

**Safe claims and do-not-claim.** Safe: "modularity and LinLog-type layouts optimize
consistent objectives". Do not claim a ForceAtlas2 layout is a modularity relaxation
without checking its energy model.

**Citation leads.** Noack LinLog (2007); ForceAtlas2 (Jacomy 2014).

**Decision proposed.** adopt as rationale (no code).
