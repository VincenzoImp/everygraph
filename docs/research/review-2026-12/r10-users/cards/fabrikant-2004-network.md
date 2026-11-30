---
id: fabrikant-2004-network
title: The distance–similarity metaphor in network-display spatializations
authors: Sara Irina Fabrikant, Daniel R. Montello, Marco Ruocco, Richard S. Middleton
year: 2004
venue: Cartography and Geographic Information Science 31(4), 237–252
doi: 10.1559/1523040042742402
record: crossref:10.1559/1523040042742402
fulltext: https://user.geo.uzh.ch/sfabri/pubs/Fabrikant_etal_cagis04.pdf (author's site)
local: /home/tux/graphlab/papers/r10-users/2004-fabrikant-network.pdf sha256:dd94411c3135738f6a3d0456dcbef23d0f1249bb09ff356610e2bee9127d77f3
read: full
read_parts: [abstract, intro, Exp. 1 method and results, Tables 1–4, Exp. 2 replication/width/value results, hue results skimmed (Fig. 14), Discussion, Conclusions]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw]
cited_by: [fabrikant-2006-regions, hograefer-2020-maplike]
---
**Found via.** Backward citation from fabrikant-2006-regions (ref. 3). Not on the brief's list;
added because it is the only study in this cluster that asks what people read from a node-link
drawing when links are shown versus when only positions are.

**Problem and contract.** When documents are points joined by links, which "distance" do viewers
use to judge similarity: straight-line, length along links, or number of hops? And do link width,
lightness and hue change it?

**How it works.** Same paradigm as montello-2003-firstlaw (rate A:1 vs A:2 on a 9-point scale).
Exp. 1: the 44 students of Montello's Exp. 1, 10 network trials. Exp. 2: 35 new students (33
analysed after excluding two who rated every trial "equal"), replication trials plus trials
varying link width, value and hue. Per-person correlations (Fisher z) and t-tests against 5.0.

**Results, with their conditions.**
- With links drawn, people used length *along the links*, not straight-line distance. Exp. 1
  mean per-person r: network distance .49 (positive for 36/44, t(43) = 6.76), straight-line .14,
  hop count .40 but only because hops correlated > .80 with network distance (Exp. 1 results,
  Table 1). Where straight-line distance was twice as large for the pair that was closer along
  the links, that pair was still judged more similar (6.5, t(43) = 4.82, Fig. 7).
- Hop count alone did not matter: four vs one intervening node at equal network distance gave
  5.0 (Fig. 6). Exp. 2 replication: network r = .38, hops −.07 n.s. (Table 2).
- Link width overrode length: thicker links were read as more similar by over a full scale point
  and the network-distance correlation fell to .05 (15 width trials; positive for 15/33)
  (Table 3, Fig. 12). Darker links had a weaker, less consistent effect (about half a point;
  r = .14) and some participants read it the other way round (Table 4).

**Limits.** Students, small synthetic drawings, one relative judgment, no task. Some Exp. 1
stimuli confounded hop and network distance (the authors say so). Hue results are complex and I
did not extract numbers from them.

**Takeaways for Everygraph.**
- *Drawn links change what position means.* When links are visible, viewers judge relation from
  the links and largely ignore straight-line distance. Everygraph draws links for the selection
  only (D25), so outside the selection the only cue left is position — the weak one at the top
  level (D17). Showing a few links does not help unless they are the right ones: the optional
  "strongest links" ribbons will be read as "these are the related pairs", and wider ribbons as
  "more related". On lj the 12 heaviest links all but one touch the largest region and none of
  the 10 most tightly coupled pairs is among them (DECISIONS, "Connections with nothing
  selected"). Ribbon width by raw edge count would therefore teach a size effect as relation.
  Where: a design decision in `design/DECISIONS.md` — if ribbons are drawn, choose pairs and
  width by coupling (edges over expected), the quantity the matrix already shades; or say on the
  ribbon layer which quantity sets the width. Cost: small (the coupling values exist). Test:
  same triad-rating task with ribbons by count vs by coupling; which reading agrees with the
  matrix.
- *Hop count is not read.* Do not rely on "number of steps" being visible in a drawing.

**Safe claims and do-not-claim.** Safe: "in node-link drawings untrained viewers judged
relatedness by length along links and by link width, not by straight-line distance". Do not
claim it for large hairball drawings (stimuli were small and clean).

**Citation leads.** Fabrikant & Montello 2008 IJGIS (instructions) — in missing file.

**Decision proposed.** adopt (for the ribbon-layer design and the m5-12 caption).
