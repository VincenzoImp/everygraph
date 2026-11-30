---
id: ren-2025-embeddingatlas
title: "Embedding Atlas: Low-Friction, Interactive Embedding Visualization"
authors: Donghao Ren, Fred Hohman, Halden Lin, Dominik Moritz
year: 2025
venue: arXiv preprint (Apple)
arxiv: 2505.06386
record: arXiv API 2505.06386v2
fulltext: https://arxiv.org/abs/2505.06386
local: /home/tux/graphlab/papers/maps/2025-ren-embedding-atlas.pdf sha256:3c1a9c85a5cac36683683404bbf0678bc0e6ee73806034a769cb1d6aede79dba
code: https://github.com/apple/embedding-atlas (MIT; not cloned)
read: partial
read_parts: [abstract, §1–2, feature list F1–F4, implementation section (Mosaic, DuckDB, WebGPU), performance section and Fig. 5]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2024-mosaic]
cited_by: []
---
**Problem and contract.** Explore millions of embedded points with linked metadata views
in the browser or a notebook widget.

**How it works.** The point view is WebGPU (order-independent transparency); a density
map is a WebGPU compute kernel (kernel density estimation with Deriche's approximation)
drawn as levels and contours. Metadata columns get automatic charts in a side bar
(numerical, categorical, multi-value), and a virtualized table. All views crossfilter
through Mosaic over DuckDB (implementation section). Selections can be exported to a
DataFrame from the Jupyter widget (`widget.selection()`), then charted in Altair.
Automatic cluster labels come from density-based clustering in 2D.

**Results, with their conditions.** 60 fps up to 4 M points and 25 fps at 10 M+, on an
Apple M1 Pro at 2× display scale (Fig. 5). Density mode costs more in pixel space.

**Limits.** Points only, no edges or hierarchy. Interactive crossfilter limited by
DuckDB-WASM memory (see heer-2024-mosaic §8).

**Takeaways for Everygraph.**
- *The closest product precedent for "map + automatic charts + table + crossfilter +
  notebook selection round trip"*: our design has the map and the Python round trip
  (`m.selection`), not the automatic per-column charts or the virtualized table
  (visual.txt G3, G7). Where: #72 (viewer UX), #76 (widget).
- *Automatic charts per column* is a low-cost default: each result column gets a
  histogram (numeric) or ranked bars (categorical) at region level from pre-aggregates.
- *Density as a layer*: an exact density raster per tile (Datashader-style) is our
  equivalent for "where is the edge mass", already proposed (sota-2026-11-26 G7).
- WebGPU is used for the hot path; our baseline stays WebGL 2 (D18; Firefox on Linux
  lacks WebGPU per the earlier review).

**Safe claims and do-not-claim.** Safe: the frame rates on the stated machine. Do not
compare with our viewer.

**Citation leads.** WizMap (Wang et al. 2023; WebGL + web workers + multi-resolution
summaries); Nomic Atlas; deepscatter; Latent Scope.

**Decision proposed.** adopt the feature pattern (automatic linked charts + table +
round-trip selection) as a target for the viewer and widget.
