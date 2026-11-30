---
id: sondag-2018-stabletreemaps
title: "Stable Treemaps via Local Moves"
authors: Max Sondag, Bettina Speckmann, Kevin Verbeek
year: 2018
venue: IEEE TVCG 24(1) (InfoVis 2017)
doi: 10.1109/TVCG.2017.2745140
record: crossref:10.1109/tvcg.2017.2745140
fulltext: https://pure.tue.nl/ws/files/90606317/StableTreemapCorrected.pdf
local: /home/tux/graphlab/papers/dynamic/2018-sondag-stable-treemaps-local-moves.pdf sha256:86d01eb870e15625fd77b1aa3a662dcaa56d46c4f06c99786446ed2ce5c07bda
code: none checked
read: partial
read_parts: [abstract, §1, §3 layouts and local moves, §4 algorithm incl. the aspect-ratio threshold c = 4, stability measure (relative positions)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [vernier-2020-timetreemaps]
---
**Problem and contract.** Update a treemap when weights change, keeping it stable and of
good quality.

**How it works.** Keep the old layout and repair it with local moves (flip, stretch);
accept a move only when it improves quality enough; treat levels one by one. The
experiments use c = 4 for the aspect-ratio threshold (§4, line 361 of our text copy).
A new stability measure uses the relative positions of pairs of rectangles (§2).

**Results, with their conditions.** Real-world data; more stable than all but
slice-and-dice on the relative-position measure (earlier report; tables not re-read).

**Limits.** Rectangles; hundreds of items.

**Takeaways for Everygraph.** Hysteresis (move only above a margin) is the rule that
prevents a map from drifting on every append; the margin must be measured on our own
maps. Relative-position change is a better stability metric than absolute travel for
nested layouts.

**Safe claims and do-not-claim.** Safe: "Local moves with a quality threshold keep
treemaps stable (Sondag et al. 2018)." Do not transfer the threshold value.

**Citation leads.** Vernier et al. 2020; Hahn et al. 2014; Bubble treemaps.

**Decision proposed.** adopt hysteresis for the map-update research issue.
