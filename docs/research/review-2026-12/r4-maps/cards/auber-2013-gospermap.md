---
id: auber-2013-gospermap
title: "GosperMap: Using a Gosper Curve for Laying Out Hierarchical Data"
authors: David Auber, Charles Huet, Antoine Lambert, Benjamin Renoust, Arnaud Sallaberry, Agnès Saulnier
year: 2013
venue: IEEE TVCG 19(11)
doi: 10.1109/TVCG.2013.91
record: crossref doi:10.1109/TVCG.2013.91 (19(11):1820–1832)
fulltext: https://hal.science/hal-00959383 (stored by the earlier review)
local: /home/tux/graphlab/papers/maps/2013-auber-gospermap.pdf sha256:d317ec7570c8a41851fc14bada1a51c49b78f08c0bce0feb7c8c000a8dd4c3e0
code: Tulip plug-in (not read)
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–10]
retrieved: 2026-11-30
area: r4-maps
cites: [muelder-2008-treemaplayout, gansner-2010-gmap]
cited_by: [paetzold-2025-npvoronoi]
---
**Problem and contract.** A map-like treemap: leaves in DFS order along a Gosper curve,
hexagonal Voronoi cells merged into nested irregular regions with area ∝ value, order of
siblings kept, labels inside concave regions.

**How it works.** DFS leaf order → points on the Gosper flowsnake (locality constant
c = √6.35) → Voronoi (hexagons, O(n)) → merge cells bottom-up (§ 3). Region boundaries
separated by a triangulated graph relaxed with Tutte's barycentric method (§ 4.1). Labels
on a medial-axis path (§ 4.2).

**Results, with their conditions.** 990-node "What We Pay For" tree (Table 2): area
correlation 0.99 (Squarified 0.97, Sunburst 0.92); aspect ratio better than Squarified;
stability between the two; slower than both because of the triangulated graph (33,059
nodes, 88,846 edges for that tree). Usability study: 6 professionals at INA on a
9,420-term thesaurus, 2 h each, no control condition; all tasks completed "with
approximations"; depth hard to read without a lifeline; "the labels in their difference
of sizes confuse the users, with the largest labels attracting them regardless of their
node characteristics" (§ 5.2). Authors: "The irregularity of the concave regions makes it
more difficult to accurately compare areas" (§ 5.1).

**Limits.** n = 6, no baseline; memorability claimed from observation only.

**Takeaways for Everygraph.**
- Two misreadings of map-like regions, from the authors: irregular regions make area
  comparison harder, and label size draws attention regardless of the data. Our labels
  scale with region size (spec § 3.4); m5-12's caption or legend should say label size
  follows node count, nothing else.
- Map order along a space-filling curve gives region locality for free; our F2 (map
  order) and Hilbert tile order are the same idea.

**Safe claims and do-not-claim.** Safe: "a map-like treemap keeps area correlation ≈ 0.99
with ordered, contiguous regions". Do not cite its user study as evidence of better
memory or comprehension.

**Citation leads.** Fabrikant & Skupin (cognitive basis of spatialization); Skupin 2002;
Wattenberg 2005 (space-filling curves); Rooke et al. 2011 (AppMap).

**Decision proposed.** monitor.
