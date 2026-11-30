---
id: datashader-2026
title: "Datashader: exact rasterization by aggregation"
authors: HoloViz contributors (Anaconda)
year: 2026
venue: software
doi: none
record: GitHub holoviz/datashader
fulltext: https://github.com/holoviz/datashader
local: none
code: https://github.com/holoviz/datashader @ 0e9b2566803ab94e5b37c00c4ef34377af672d01 (BSD-3-Clause)
read: code
read_parts: [datashader/core.py `Canvas.points` (line 187) and `Canvas.line` (line 234) signatures and docstrings; datashader/reductions.py class list (count 533, by 697, any 826, sum 1031, count_cat 1264, summary 2170); datashader/bundling.py function list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Render very large point and line data exactly: each pixel holds
an aggregate (count, sum, any, by-category counts, summaries) of the records that fall in
it; colour mapping ("shading") happens after aggregation, so nothing is overplotted.

**How it works.** Canvas → aggregate (a reduction per pixel over points or line segments)
→ shade (a colour map, often histogram-equalized). Graphs are drawn as line segments from
an edge table (`connect_edges`, or `hammer_bundle` for bundled paths in
`bundling.py`). Out of core and in parallel through Dask (not read).

**Results.** None read.

**Limits.** Raster output: no picking of individual edges; bundling changes geometry.

**Takeaways for Everygraph.**
- *Exact per-pixel edge counts are the honest "fog".* A per-tile raster of exact edge
  counts (or weights) at a fixed resolution, computed at build time, shows where edge
  mass is without drawing lines that read as individual edges. It fits D18's "exact
  numbers" and the "omitted" accounting. Cost: one pass over the edges per zoom, or one
  pass emitting (tile, pixel) keys and a sort (the tippecanoe/planetiler pattern);
  size ≈ tiles × pixels × 2–4 B before compression. Unknown at Friendster scale: to
  measure on lj first (proposed already as sota-2026-11-26 G7; still not run).
- *Aggregate first, colour later* is the rule our legends follow already (stepped ramps
  over exact counts).

**Safe claims and do-not-claim.** Safe: the pipeline and reductions (code). Do not claim
edge rasters are cheap at 10⁹ edges until measured.

**Citation leads.** "Hammer bundling"; Bokeh/HoloViews integration; Graphistry's
edge-density modes.

**Decision proposed.** experiment (edge-density raster tiles on lj; bytes and build time).
