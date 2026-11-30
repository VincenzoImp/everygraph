---
id: planetiler-2026
title: "Planetiler: vector tiles of the whole planet on one machine"
authors: Michael Barry and contributors
year: 2026
venue: software
doi: none
record: GitHub onthegomap/planetiler
fulltext: https://github.com/onthegomap/planetiler
local: none
code: https://github.com/onthegomap/planetiler @ 08c18de76bd5145b84673a0727b004476335d389 (Apache-2.0)
read: code
read_parts: [ARCHITECTURE.md §1–3, PLANET.md, collection/ExternalMergeSort.java lines 55–175, collection/FeatureGroup.java lines 1–100, file lists of archive/ and pmtiles/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Build OpenStreetMap vector tiles for the planet on one machine,
with memory as a parameter and disk as the spill.

**How it works.** Three phases (ARCHITECTURE.md): (1) read sources, and for every zoom a
feature appears in, slice it into the tiles it touches and encode each piece as a 64-bit
sort key (zoom, x, y, layer, order) plus a MessagePack value; (2) `ExternalMergeSort`
appends pieces to chunk files, sorts each chunk in RAM, then reads them back with a k-way
merge (lines 55–60). A chunk is at most 2 GB and at most a third of the JVM heap; the
number of parallel sort workers is capped by `memLimit / chunkSize` (lines 121–126), so
less memory means fewer workers and more chunks, not a failure. (3) Emit tiles by
iterating the sorted pieces, group by tile id, encode and write to a `WriteableTileArchive`
(mbtiles, pmtiles, files). The tile order (`TileOrder`, e.g. Hilbert for PMTiles) is a
parameter of the feature group (FeatureGroup.java lines 71–100). User behaviour plugs in
through a `Profile`.

**Results, with their conditions.** Planet (`planet-211011.osm.pbf`, 64.7 GB): 3 h 21 min
on 16 CPUs, 128 GB RAM, 1.17 TB disk, to a 99 GB mbtiles (PLANET.md). `--storage=mmap`
with `-Xmx20g` is the documented low-memory mode. Author's numbers, one run.

**Limits.** Node locations need a large map (RAM or mmap) in OSM pass 1; the low-memory
mode is a switch, not a continuous trade.

**Takeaways for Everygraph.**
- *Emit one record per (tile, entity) at every zoom, then one external sort, then one
  streaming pass in tile-id order* is the simplest bounded design for #69. Compared with
  tippecanoe's zoom-by-zoom rewrite, it sorts more data once but needs no per-zoom pass.
  For our node records (~42 B with the name) and 2–4 zooms per node on average
  (assumption), Friendster gives 5.5–11 GB of records: one external sort with 1–4 GB
  chunks (arithmetic, not measured).
- *Memory-aware parallelism:* workers = min(cores, budget / chunk). This is a direct
  answer to the owner's "use the budget smoothly".
- *Architecture:* a `Profile` (what goes in a tile) separate from the sorter and from the
  archive writer. Our builder should keep the same seams: tile content rule (§ 3 of the
  spec) / sort / `MapWriter`.

**Safe claims and do-not-claim.** Safe: "Planetiler builds the planet's tiles with an
external merge sort whose chunk size and worker count follow the memory limit (code)".
Do not compare its times with any graph pipeline.

**Citation leads.** tippecanoe-2026; geojson-vt (stripe clipping); Protomaps basemap
builds; `TileOrder.HILBERT`.

**Decision proposed.** adopt the pattern (with tippecanoe's) in #69.
