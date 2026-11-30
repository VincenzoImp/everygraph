---
id: pmtiles-2026
title: "PMTiles version 3 specification and reference readers and writers"
authors: Protomaps (Brandon Liu and contributors)
year: 2026
venue: specification and software
doi: none
record: GitHub protomaps/PMTiles, spec/v3/spec.md
fulltext: https://github.com/protomaps/PMTiles/blob/main/spec/v3/spec.md
local: none
code: https://github.com/protomaps/PMTiles @ aec8fa1341222fdddb3318e9ffa8e18e19b312f7 (reference implementations BSD-3-Clause; the specification CC0)
read: full
read_parts: [spec/v3/spec.md (whole; lines 22–38, 150–191, 261–308, 348, 366 cited); js/src/index.ts lines 1, 160–195, 905–1000; python/pmtiles/pmtiles/tile.py lines 178–200; python/pmtiles/pmtiles/writer.py lines 25–55]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A single-file tile archive readable by HTTP range requests:
a 127-byte header, a root directory that must end within the first 16,384 bytes,
optional leaf directories, metadata (JSON) and tile data. Tile ids number tiles zoom by
zoom along a Hilbert curve.

**How it works.** Directories are varint columns (id deltas, run lengths, lengths,
offsets with "0 = contiguous"), compressed by the header's internal compression
(`tile.py` 178–200). A run length 0 marks a leaf directory entry. "It is discouraged to
create an archive with more than one level of leaf directories" (spec line 268); the
JavaScript reader follows up to 4 directory levels (`for (let depth = 0; depth <= 3;
…)`, index.ts 967). The reference Python writer starts at 4,096 entries per leaf and
doubles until the root fits, with no upper bound (`writer.py` 43–53). The JS reader
decompresses gzip with the browser's `DecompressionStream`, falling back to `fflate`
(index.ts 1, 160–195). Tile type `0x06` is MapLibre Vector Tile (spec line 191);
`0x00` is "unknown/other". "Clustered" means tile data is in tile-id order
(spec 150–163).

**Results.** Our check of the Hilbert numbering: for 20,000 random (z, x, y, k), the
in-zoom index of the ancestor at z − k equals the descendant's index shifted right by
2k (`zxy_to_tileid`; 0 mismatches). Our arithmetic on directory size: a root of leaf
entries, with leaf lengths of 150–400 KB and id gaps of 6·10⁴–4·10⁶, compresses to
about 6.0 bytes per entry (1,000–3,000 entries, `serialize_directory`).

**Limits.** The spec allows deeper leaves but discourages them; latency-optimized clients
assume the root is in the first request.

**Takeaways for Everygraph (for the `.egmap` freeze).**
- *Tile-count ceiling of our rule set.* Our spec: one level of leaves, at most 65,536
  entries per leaf, and the root plus the section table (48 + 64 × arrays bytes) within
  16,384 bytes. With 20 arrays the root has about 14,900 bytes, so about 2,480 leaves of
  65,536 tiles: ≈ 162 M tiles; with 100 arrays, ≈ 107 M (arithmetic from the 6 B/entry
  measure above). The Friendster lab map had 847,925 tiles. So the ceiling is far for
  0.1, but a graph of ~10⁹–10¹⁰ nodes (#114, u64 ids) may reach it. A two-level leaf rule
  is readable by the official JS reader today; deciding it now avoids a major version.
- *The head budget is shared.* Every array costs 64 bytes of the first 16 KiB, so the
  section table caps the number of arrays at about 230, and each array lowers the tile
  ceiling. Results as layers (one array per layer) would hit this. Freeze item: either
  one array family per layer kind with an index, or a second-level section table stored
  as a chunked array.
- *Gzip only is right for the browser:* `DecompressionStream("gzip")` is native, so the
  viewer needs no decoder library (the 150 KB budget of #77).
- *Writer shape:* the official writers buffer all entries, sort them, and size leaves by
  trial — the same as our `MapWriter`; nothing to change.

**Safe claims and do-not-claim.** Safe: "`.egmap` is a valid PMTiles v3 archive of tile
type 0". Do not claim that any PMTiles viewer can draw an `.egmap` (type 0 is opaque to
them).

**Citation leads.** MLT spec (maplibre-tile-spec), Tremmel 2025 (read earlier); COG and
FlatGeobuf for range-request formats; Overture/Protomaps practice for deep leaves.

**Decision proposed.** adopt (keep PMTiles v3); add the two freeze items above to the
`.egmap` checklist.
