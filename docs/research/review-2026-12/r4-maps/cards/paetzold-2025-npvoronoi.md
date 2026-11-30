---
id: paetzold-2025-npvoronoi
title: "Neighborhood-Preserving Voronoi Treemaps"
authors: Patrick Paetzold, Rebecca Kehlbeck, Yumeng Xue, Bin Chen, Yunhai Wang, Oliver Deussen
year: 2025
venue: IEEE TVCG (2025), arXiv 2508.03445
doi: 10.1109/TVCG.2025.3633905
record: openalex search 2026-11-30 (doi 10.1109/tvcg.2025.3633905); arXiv 2508.03445v2
fulltext: https://arxiv.org/pdf/2508.03445
local: /home/tux/graphlab/papers/maps/2025-neighborhood-preserving-voronoi-treemaps.pdf sha256:1a5153842533ee45e5780df1b79216cec9fdefeb3c5e847f37bc4f1654bea1e9
code: https://github.com/cgmi/Neighborhood-Preserving-Voronoi-Treemaps (not read)
read: full
read_parts: [§1–8, Algs. 1–2, Tables 1–2, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: [nocaj-2012-voronoitreemaps, goertler-2018-bubbletreemaps, auber-2013-gospermap]
cited_by: []
---
**Problem and contract.** A Voronoi treemap whose sibling (and cousin) cells share a
border when their data are similar. Area ∝ weight; containment kept.

**How it works.** Bin and filter pairwise similarities into constraints (five bins, stop
at the first empty one; § 4.4). Per level: random CVT, Kuhn–Munkres matching of nodes to
CVT cells by distance, greedy swaps; then a round-robin optimisation of all diagrams of a
level, where a cell moves toward constrained cells that are not yet neighbours, and cells
grow to their weights only in the last 20 % of 150 iterations (Algs. 1–2). Estimated
cost d · n³ (§ 6).

**Results, with their conditions.** Table 2, share of constraints realised as shared
borders at the lowest level: countries 83 % (3 levels, 29 leaves), CIFAR-10 74 %, IMDB 69 %,
Flare 40 % (5 levels, 220 leaves, 547 constraints), **SP500 10 % (6 levels, 429 leaves,
1,798 constraints)**; random CVT 6–75 %, projection + scale (Nocaj–Brandes style) 6–71 %.
"With increasing hierarchy levels and constraints, the number of preserved neighborhoods
decreases significantly … works best for hierarchies of height 2 and 3" (§ 6). They also
cite Nocaj et al.: up to 50 % of neighbourhoods set at initialisation change during
optimisation. "If all nodes are highly connected … it is generally impossible to realize
all similarities as cell neighborhoods" (§ 4.4).

**Limits.** JavaScript prototype, a few seconds per level for ≤ 655 nodes; d · n³; no
user study of the interlocking edge glyph.

**Takeaways for Everygraph.**
- Independent confirmation of the m1-07 finding at small scale: in a space-filling
  layout with deep containment, sibling adjacency cannot carry graph neighbourhood once
  the similarity graph is dense; the best method keeps 10 % at depth 6. Our top quotient
  graph is nearly complete (lj: each top region linked to 44 of 70). So neither cells nor
  discs can make "touching = linked" true at the top levels; the map must say so
  (m5-12) and show coupling explicitly (matrix, ribbons).
- Nothing to adopt: the method's cost (d · n³) does not reach our 10⁵–10⁷ regions.

**Safe claims and do-not-claim.** Safe: "neighbourhood preservation in Voronoi treemaps
falls to about 10 % at six levels on a dense similarity graph". Do not generalise its
small datasets to our scale.

**Citation leads.** Buchin et al. 2011 (adjacency-preserving spatial treemaps);
Abuthawabeh & Aupetit 2020 (force-directed power diagrams); Hahn et al. 2014; Yao et al.
(power hierarchy).

**Decision proposed.** reject (as a layout); cite as evidence for m5-12's caption.
