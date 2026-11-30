---
id: tippecanoe-2026
title: "tippecanoe: vector tiles from large feature collections"
authors: Felt (fork of Mapbox's tippecanoe), Erica Fischer and contributors
year: 2026
venue: software
doi: none
record: GitHub felt/tippecanoe
fulltext: https://github.com/felt/tippecanoe
local: none
code: https://github.com/felt/tippecanoe @ a888304b19cf1ed144341a8218a9421f47248d4e (BSD-2-Clause)
read: code
read_parts: [main.cpp lines 121–241 (file limits), 405–430, 745–1140 (radix sort); tile.cpp lines 439–525 (rewrite to child tiles), 1118–1210, 1661–1765 (write_tile), 3268–3300 (traverse_zooms); projection.cpp lines 151–165; pmtiles_file.cpp lines 150–300]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Build a tile pyramid from billions of features with memory
bounded by a fraction of physical RAM and disk as the spill.

**How it works.**
1. *Parse* features into per-reader geometry and index temp files.
2. *Sort by spatial index on disk* (`radix`, main.cpp 1089–1140): the index is a 64-bit
   Hilbert or quadkey value of the feature (`encode_hilbert`, `encode_quadkey`,
   projection.cpp 151–165; the default is chosen at main.cpp ~3676). The radix step splits
   the input by key prefix into as many files as can be open at once, and recurses until
   a part fits in `memsize / 2` (`radix1`, main.cpp 745); in-memory sorting is used only
   for parts that fit (main.cpp ~906).
3. *Zoom by zoom* (`traverse_zooms`, tile.cpp 3268): at zoom z, each tile reads its
   features in order, writes the tile, and **rewrites each feature into the temp file of
   its child tiles** for zoom z+1 (`rewrite`, tile.cpp 439–525; `child_shards`). So each
   zoom reads the previous zoom's output, not the original input, and the input shrinks
   as features are dropped.
4. *Output.* To mbtiles (SQLite) or a directory; for PMTiles (`pmtiles_file.cpp`): read all
   tile ids from SQLite into memory, `stable_sort` them by PMTiles tile id, copy the blobs
   into a temp file in clustered order while deduplicating identical tiles by hash, then
   build root and leaf directories (lines 150–300).

**Results.** No numbers read (README not checked for benchmarks).

**Limits.** The PMTiles path writes the tile data twice (SQLite, then the clustered copy)
and holds every tile id in memory (8 B per tile). Feature dropping per zoom is by rate
or by density, not by a declared monotone rule (sota-2026-11-26 G3).

**Takeaways for Everygraph.**
- *Sort once by a space-filling key, then stream.* For our `.egmap`, the PMTiles tile id
  within a zoom is the Hilbert index at that zoom, and the Hilbert index of a point at
  zoom z is the prefix of its index at a deeper zoom (the curve is self-similar; checked
  with `zxy_to_tileid` of the PMTiles Python reference, `python/pmtiles/pmtiles/tile.py`,
  on 20,000 random (z, x, y, k): 0 mismatches). So one
  sort of node records by their Hilbert key at zoom 16 orders them for every zoom at
  once. Where: #69 builder. Conditions: entities whose disc meets several tiles (regions,
  large nodes) need one record per tile met, emitted at the zoom where that happens.
  Cost: a sort of 65.6 M (key, id) pairs ≈ 1 GB, in RAM (arithmetic). Test: build lj's
  tiles both ways and compare bytes and peak RSS.
- *Per-zoom temp streams, then concatenate.* Writing each zoom's tiles to its own temp
  file and concatenating them in zoom order gives the clustered order PMTiles needs, with
  one tile per zoom open at a time. This replaces the lab builder's "every tile in RAM".
- *Degrade gradually:* the in-RAM run size is a fraction of the memory available; with
  less memory there are more runs and more merge passes, not a failure. This is the shape
  the owner asks for (budget use without cliffs).
- *Architecture:* parse → sort → per-zoom traversal → output backend (mbtiles, dir,
  pmtiles) are separate stages with files between them; the output format is a backend.

**Safe claims and do-not-claim.** Safe: "tippecanoe sorts features by a Hilbert or
quadkey index with a memory-bounded radix sort and builds zooms from the previous zoom's
output (code)". Do not claim tippecanoe's selection is monotone across zooms.

**Citation leads.** Planetiler (planetiler-2026), geojson-vt, Tile-reduce; COPC/untwine
and the Potree converter for out-of-core level-of-detail builds of billions of points.

**Decision proposed.** adopt the pattern (external or in-RAM sort by Hilbert key, per-zoom
streams) in #69; experiment on lj and Friendster under 16 GiB.
