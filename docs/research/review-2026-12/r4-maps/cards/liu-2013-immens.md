---
id: liu-2013-immens
title: "imMens: Real-time Visual Querying of Big Data"
authors: Zhicheng Liu, Biye Jiang, Jeffrey Heer
year: 2013
venue: Computer Graphics Forum 32(3) (EuroVis 2013)
doi: 10.1111/cgf.12129
record: crossref doi:10.1111/cgf.12129
fulltext: https://idl.cs.washington.edu/files/2013-imMens-EuroVis.pdf
local: /home/tux/graphlab/papers/r4-maps/2013-liu-immens.pdf sha256:293316f6729fa581184500d9efa0eab8588f2c04077f4c0a3aff400cbe1e3a0c
code: none read
read: partial
read_parts: [abstract, §1, §2 (related work), the contribution list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [moritz-2019-falcon, heer-2024-mosaic]
---
**Problem and contract.** Brushing and linking among binned plots over billions of
records at interactive rates, in the browser.

**How it works.** "Scalability should be limited by the chosen resolution of the
visualized data, not the number of records" (abstract). The data cube is decomposed into
3- and 4-dimensional projections ("multivariate data tiles"), precomputed like map
tiles; the browser fetches tiles and runs the brushing aggregation on the GPU with WebGL
shaders in two passes (§1).

**Results.** 50 frames per second for brushing and linking among dozens of views,
invariant from thousands to billions of records (abstract; benchmark section not read).

**Limits.** Dense cubes: the size grows with bin count and dimensions (Mosaic §8 says
dense-index methods run out of memory on its Gaia case).

**Takeaways for Everygraph.**
- *Data tiles of aggregates, not of records*, are the idea behind our `.egmap` already
  (D18). imMens extends it to linked views: per-tile (or per-region) binned histograms of
  a node attribute let a brush on a histogram recolour the map without reading nodes.
  Where: `attributes.*` arrays of #79 and the results-as-layers proposal. Cost: bins ×
  regions × attributes; at 32 bins × 11 M regions × u32 = 1.4 GB per attribute for
  Friendster (arithmetic): too much for every region at every level, so only for regions
  above a size, or only at coarse levels.
- *Resolution-bound cost* is the right acceptance criterion for viewer interactions.

**Safe claims and do-not-claim.** Safe: the design principle and the 50 fps claim as the
authors' benchmark. Do not claim imMens handles arbitrary predicates.

**Citation leads.** Nanocubes (Lins 2013), Hashedcubes, Falcon, Mosaic, "binned
aggregation" (Carr 1987).

**Decision proposed.** adopt the principle (per-region binned aggregates for linked
brushing), bounded by a size rule.
