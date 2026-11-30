---
id: goertler-2018-bubbletreemaps
title: "Bubble Treemaps for Uncertainty Visualization"
authors: Jochen Görtler, Christoph Schulz, Daniel Weiskopf, Oliver Deussen
year: 2018
venue: IEEE TVCG 24(1) (VIS 2017)
doi: 10.1109/TVCG.2017.2743959
record: crossref doi:10.1109/TVCG.2017.2743959 (24(1):719–728)
fulltext: author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2018-goertler-bubble-treemaps.pdf sha256:a9a9a39d835b3f87ccd55baa4d6e5c7b73248db8203b293c76344ca36291c2d4
code: https://github.com/grtlr/bubble-treemaps (not read)
read: full
read_parts: [§1–10, Algs. 1–2, Table 1, Figs. 1–12]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [li-2026-ncp, paetzold-2025-npvoronoi]
---
**Problem and contract.** A circular treemap that leaves space on purpose: leaves are
circles with area ∝ value; each inner node is an arc contour around its leaves; the extra
space carries uncertainty (contour width, blur, wave).

**How it works.** Start from a Wang-style circular treemap, then a bottom-up force
layout per sub-hierarchy (Box2D, 8,000 iterations; Alg. 2): each child group is a rigid
body pulled by a spring to the parent centre. Contours are circular-arc splines built
from the envelope of the enlarged leaf circles (Alg. 1, O(n²) per contour).

**Results, with their conditions.** Three examples, 252–639 nodes, depth ≤ 6, 3.2–7.7 s
on an i7-4770 (Table 1). No user study. Design arguments: (1) a perfect partition hides
structure; deliberate empty space helps reading (citing McGuffin & Robert 2010 and Schulz
et al. 2011); (2) contours show nesting without colour, while a squarified treemap
"requires colour to avoid structural ambiguities" (Fig. 8); (3) **filling inner areas
with colour biases area judgement**: a coloured group "erroneously appears bigger" than a
single node of equal area (§ 9, Fig. 11), so they advise against filled inner nodes when
leaves must be summed visually; (4) depth is hard to read when deep groups sit in the
centre; deeper hierarchies "will pose greater challenges".

**Limits.** Illustrative only; no measured effect sizes; small trees; the circular
treemap start is not stable.

**Takeaways for Everygraph.**
- Supports the nested-disc design's empty space as a reading aid, but only as an argument;
  no study measures it. Where: the V2 rationale in `design/preview/README.md` (with
  hograefer-2020-maplike).
- Fig. 11's warning applies to our filled region colours: a filled, coloured region can
  read larger than its node count. Keep region fills light or neutral and put the exact
  count in the label or tooltip (m5-12). Test: none cheap without people; decide on
  principle.

**Safe claims and do-not-claim.** Safe: "a design paper argues that deliberate empty
space and contour nesting aid reading". Do not cite it as evidence that bubbles are read
better than cells: there is no study.

**Citation leads.** McGuffin & Robert 2010 (space efficiency of tree drawings; missing);
Schulz, Hadlak, Schumann 2011 (implicit hierarchy design space); Wang et al. 2006
(circle packing); Zhao & Lu 2015.

**Decision proposed.** adopt (as rationale for light fills and outlines; no code).
