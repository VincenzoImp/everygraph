---
id: kong-2010-treemapperception
title: "Perceptual Guidelines for Creating Rectangular Treemaps"
authors: Nicholas Kong, Jeffrey Heer, Maneesh Agrawala
year: 2010
venue: IEEE TVCG 16(6) (InfoVis 2010)
doi: 10.1109/TVCG.2010.186
record: crossref doi:10.1109/TVCG.2010.186 (16(6):990–998)
fulltext: https://idl.cs.washington.edu/files/2010-Treemaps-InfoVis.pdf
local: /home/tux/graphlab/papers/r4-maps/round2/2010-kong-treemapperception.pdf sha256:7155997556e32d6eb265365059ea8f5a12833125c452475aecd85b3a011660a5
code: none
read: full
read_parts: [§1–8, Appendix, Figs. 1–11]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2010-crowdperception]
cited_by: [woodburn-2019-hierarchyeval]
---
**Problem and contract.** How aspect ratio, luminance and data density affect area
judgements in treemaps, against hierarchical bar charts.

**How it works.** Mechanical Turk, "what percentage is the smaller of the larger",
log₂(|error| + 1). Pilot 41 subjects, 2,400 responses; Exp. 1 2,600 responses on
aspect-ratio pairs {2/9 … 9/2}; Exp. 2 8,640 responses, 256–8,000 leaves, 600×400 px.

**Results, with their conditions.** Luminance has no effect on area judgements
(F = 0.086, p = .767). Squares and extreme ratios (9/2 × 9/2) give the largest error
(Fig. 7). Area is underestimated (Stevens α ≈ 0.7, cited); Heer & Bostock 2010 found
circle and rectangle area equally accurate, both worse than length. Bar charts beat
treemaps for leaf comparisons up to 2,048 leaves; equal from 4,096; treemaps faster at
high density (≈ 5 s at 8,000 leaves). Treemaps more accurate for non-leaf comparisons at
all densities.

**Limits.** Two-level trees; value comparison only (no structure tasks); MTurk display
not controlled.

**Takeaways for Everygraph.**
- Circles are no worse than rectangles for area judgement, so cells (irregular polygons)
  do not gain on reading sizes; GosperMap's authors say irregular shapes are worse.
  Neither discs nor cells give accurate sizes: put exact counts in labels and tooltips
  (r10 W6 and m5-12).
- Luminance can carry a second variable over region area without biasing size reading
  (a "colour by result" layer, F4), within the limits of this rectangle study.

**Safe claims and do-not-claim.** Safe: "luminance did not bias rectangle-area
judgements in a large crowdsourced study". Do not claim it for hue or for circles in
nested displays.

**Citation leads.** Cleveland & McGill 1984; Cleveland, Harris, McGill 1982 (circle sizes
on maps); Lu & Fogarty 2008; Ziemkiewicz & Kosara 2008 (metaphor in task wording).

**Decision proposed.** adopt (as rationale for exact counts and luminance layers).
