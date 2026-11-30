---
id: muelder-2008-treemaplayout
title: "A Treemap Based Method for Rapid Layout of Large Graphs"
authors: Chris Muelder, Kwan-Liu Ma
year: 2008
venue: IEEE PacificVis 2008
doi: 10.1109/PACIFICVIS.2008.4475481
record: openalex search 2026-11-30 (doi 10.1109/pacificvis.2008.4475481)
fulltext: author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2008-muelder-treemap-layout.pdf sha256:0f9c39b14da4955340f74f91dea84994782ef2dcdaf69899c728fe2b01ef2a69
code: none
read: full
read_parts: [§1–7, Figs. 1–10]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [auber-2013-gospermap]
---
**Problem and contract.** Lay out a graph fast by giving each cluster of a binary
clustering hierarchy a slice-and-dice treemap cell and placing its nodes in it.

**How it works.** CNM fast-modularity (unweighted) or single linkage (weighted) binary
hierarchy (§ 3.1); slice-and-dice split (§ 3.2); node at the cell centre or at a random
point in it (§ 4.1); "directed splitting" picks which child goes on which side by an
edge-energy test (§ 4.3); optional nesting margins on the first n levels (§ 4.4).
Layout Θ(|V|), with directed splitting O(|V| + |E|) (§ 4.5).

**Results, with their conditions.** 321,270 nodes / 800,172 edges (road graph): hierarchy
80.65 s, layout 1.34 s with directed splitting, 0.125 s without, one core of a 2.66 GHz
Xeon (§ 4.5). As a start for LinLog: 10 iterations from the treemap ≈ 135 from random
(Fig. 10). Quality shown only in pictures.

**Limits.** Their own: collinear nodes, narrow regions where "many outliers get placed
closer to each other than tightly clustered nodes do" (§ 4.2), and "clusters abut each
other, with no white space separating them", fixed by nesting margins (§ 4.4).

**Takeaways for Everygraph.**
- Two geometric misreadings of space-filling layouts, named by the authors: in a filled
  layout, unrelated nodes in narrow cells sit closer than related ones, and abutting
  clusters lose their boundaries. Both are the m1-07 result for `cells` (nearest map
  neighbours include the next region's nodes). Evidence for keeping gaps between
  regions (D17), and for keeping the caption's "distance inside a region carries
  meaning only through stress placement".
- Treemap order = hierarchy DFS order: the same as F2's map order; no new technique.

**Safe claims and do-not-claim.** Safe: "a hierarchy-driven layout is Θ(|V|) after
clustering". Do not cite its quality: pictures only.

**Citation leads.** Fekete et al. 2003 (links on treemaps); Abello, Kobourov, Yusufov 2004
(compound fisheye + treemaps); Quigley & Eades 2000 (FADE).

**Decision proposed.** reject (as a layout); cite for m5-12.
