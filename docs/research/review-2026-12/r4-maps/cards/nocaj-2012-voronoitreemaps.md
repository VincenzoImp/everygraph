---
id: nocaj-2012-voronoitreemaps
title: "Computing Voronoi Treemaps: Faster, Simpler, and Resolution-independent"
authors: Arlind Nocaj, Ulrik Brandes
year: 2012
venue: Computer Graphics Forum 31(3) (EuroVis 2012)
doi: 10.1111/j.1467-8659.2012.03078.x
record: openalex search 2026-11-30 (doi 10.1111/j.1467-8659.2012.03078.x)
fulltext: KOPS (Konstanz) author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2012-nocaj-voronoi-treemaps.pdf sha256:df96edda3d4c83e08842a3b497400a0f688cc0552b5d44fc1150f758704cc928
code: none
read: full
read_parts: [§1–6, Algorithms 1–4, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [paetzold-2025-npvoronoi, li-2026-ncp]
---
**Problem and contract.** Lay out a weighted hierarchy as nested convex polygons (a
Voronoi treemap): each child gets a cell inside its parent with area proportional to its
weight, and cells are near-centroidal for good aspect ratio. Exact geometry, no pixel
resolution.

**How it works.** One parent at a time (Alg. 1): Lloyd's method on a power diagram
(distance ‖p − s‖² − w). Each iteration: move every site to its cell centroid and cap
its weight by the squared distance to its cell border (Alg. 2 line 5); compute the power
diagram; scale each weight by √(target area / current area), capped by the distance to
the nearest site (lines 9–15); compute the diagram again. The invariant
‖s − t‖ > max(√w_s, √w_t) guarantees no empty cell (Lemmas 1–2, Thm 3). The power
diagram comes from a 3D lower convex hull of lifted points (x, y, x² + y² − w)
(Aurenhammer; § 4.4, Alg. 3), randomized incremental hull, then clipping to the convex
parent (O'Rourke linear polygon intersection). Cost O(n log n) per iteration for n
children. A displacement heuristic (Alg. 4) pushes neighbours of under-sized large cells
outward and cuts iterations by about 70 % with the same final area error (Fig. 7).

**Results, with their conditions.** Faster per iteration than the GPU sampling method of
Sud et al. on a comparable laptop CPU, at every tested size up to 600 sites (Fig. 5; their
numbers taken from the other paper, Java 6, Core2 2.5 GHz). A 16 K-node software
hierarchy in 35 s (Java) against 5:48 min for Balzer–Deussen's C code on the same Xeon
(Fig. 1); 12.5 s on a Core i7-2600K. Area error and aspect ratio are shown only as
convergence plots for 50 random sites (Fig. 7).

**Limits.** Only locally optimal area (§ 6). Weights and sites interact, so the
result depends on the start positions and the iteration order. No parallel scheme beyond
"levels below the top can run in parallel". No numbers for deep hierarchies.

**Takeaways for Everygraph.**
- The lab `cells` code (`lab/e-map/gmap/src/cells.rs`) clips with O(k² · vertices) per
  Lloyd step and was 2.4–2.9× `hcls` (lab m1-07). The O(k log k) hull method and the
  displacement heuristic would remove most of that cost. So the m1-07 time penalty of
  cells is a property of the lab code, not of the method. This weakens one of the three
  m1-07 reasons against cells, not the other two (local metrics, bubble style).
  Where: m9-15 (the after-0.1 experiment). Cheapest test: none needed now; if m9-15 runs,
  implement the hull method and time it against `hcls`.
- Same weight cap as the lab code (nearest-site bound), so determinism and no-fallback
  results of m1-07 stay valid.

**Safe claims and do-not-claim.** Safe: "power-diagram treemaps can be computed in
O(n log n) per Lloyd iteration with no empty cells". Do not claim converged or optimal
areas, or any speed at 10⁶ cells: the paper has none.

**Citation leads.** Balzer & Deussen 2005 (Voronoi treemaps); Sud, Fisher, Lee 2010;
Gotz 2011 (dynamic Voronoi treemaps); Hahn et al. 2014 (stable Voronoi treemaps).

**Decision proposed.** monitor (input to m9-15 if it runs).
