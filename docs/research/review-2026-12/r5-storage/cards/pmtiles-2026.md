---
id: pmtiles-2026
title: PMTiles Version 3 Specification
authors: Protomaps (Brandon Liu and contributors)
year: 2026 (commit read); spec version 3.6
venue: specification, github.com/protomaps/PMTiles spec/v3/spec.md
doi: none
record: none (specification; no scholarly record)
fulltext: https://github.com/protomaps/PMTiles/blob/main/spec/v3/spec.md
local: /home/tux/graphlab/papers/r5-storage/2026-protomaps-pmtiles-v3-spec.md sha256:2caa91c973f7959b175ee00d09a41998693ef59388ad9c26543a537c0269a49e (copy); clone /home/tux/graphlab/scratch/competitors/PMTiles
code: https://github.com/protomaps/PMTiles @ aec8fa1341222fdddb3318e9ffa8e18e19b312f7 (reference implementations BSD-3-Clause; spec public domain / CC0)
read: full
read_parts: [spec/v3/spec.md 1-475 (all), spec/v3/CHANGELOG.md, js/src/index.ts 325-475, 586-603]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** A single-file archive of map tiles that a client reads with HTTP
range requests from a static host, with no server logic (spec.md 9-40). Readers must reach
any tile in a small, bounded number of requests.

**How it works.**
- Header: fixed 127 bytes at offset 0: magic "PMTiles", version 3, offset and length of root
  directory, metadata, leaf directories and tile data; counts; clustered flag; internal and
  tile compression; tile type; zoom and bounds (spec.md 42-227).
- The header plus the compressed root directory must fit in the first 16,384 bytes, so one
  request gets both (spec.md 26, 264); the JS client reads bytes 0-16383 first
  (index.ts:586). Other sections may sit anywhere.
- Directories: entries (TileID, Offset, Length, RunLength); RunLength 0 points to a leaf
  directory. TileID is a position on Hilbert curves, cumulative over zoom levels (spec.md
  278-292). Encoding is columnar: count, then delta-coded TileIDs, run lengths, lengths,
  offsets, each as varints; an offset equal to the previous end is written as 0 (spec.md
  310-345, A.1). Each directory is then compressed on its own (gzip, brotli, zstd or none;
  spec.md 229-239, 347-348). One level of leaves is the norm; deeper is discouraged
  (spec.md 268).
- Clustered: tile data in TileID order, so offsets are contiguous; dedup lets an entry point
  back to an earlier blob (spec.md 150-163). RunLength covers runs of equal tiles.
- Integrity: none. The spec has no checksum or hash of any section (no match for checksum,
  hash, crc in spec/). The JS client detects a changed file only through a strong HTTP
  ETag that differs between requests, or a 416 status, and then reloads (index.ts 331-336,
  405-452). It ignores weak ETags and does not send If-Match, for CORS and caching reasons
  (index.ts 405-409).
- Determinism: not required. A writer "might need several attempts" to fit the root
  directory under the limit (spec.md 264).

**Results, with their conditions.** The spec has no measurements.

**Limits.** No integrity, no versioning inside the file, no append: any change rewrites the
archive. Offsets are relative to sections, so sections cannot move without rewriting
directories. Leaf directory size is left to the writer.

**Takeaways for Everygraph.**
(a) Container. PMTiles is the reference for "single file, static host, range reads". Three
points. First, open latency: `.eg` needs the header blocks (first 4,224 bytes) and then the
TOC, which sits at the committed end of the file (`eg-container.md` §§ 7-8). Over HTTP that
is two sequential round trips; PMTiles needs one. Without a format change, a remote reader
can send the head request and a suffix range request (`bytes=-N`) at once, and use the tail
when the header's TOC offset falls inside it; m9-01 can measure this. Second, consistency:
`.eg` has a stronger tool than an ETag; the header generation and the TOC hash identify
the commit, and every section hash is fixed by it. A remote reader should pin the
generation it opened and re-read the header on any mismatch, as PMTiles does with ETags.
Third, integrity: PMTiles trusts every byte; `.eg` hashes sections but checks them only
whole (§ 7). Range reads in m9-01 therefore need the verified-range outboard proposed in
oconnor-2021-blake3 to give more than PMTiles does. (b) Columns: PMTiles directories are a
small columnar, delta-plus-varint, then general-compressed layout: the same "light
encoding, then optional zstd" cascade as a TOC-like index. No transfer needed; the `.eg`
TOC is fixed-width for direct access. (c) Segments: says nothing (no append); Hilbert
clustering is a locality order like Everygraph's planned hierarchy order for the map
viewer's tiles (r4-maps area).

**Safe claims and do-not-claim.** Safe: "PMTiles v3 puts a 127-byte header and the root
directory in the first 16 KiB so a client can start with one range request; the format has
no checksums, and the reference JS client detects a replaced file only by strong ETags
(spec.md 26, 264; index.ts 331-452)". Do not claim PMTiles verifies data or supports
updates in place.

**Citation leads.** r4-maps card pmtiles-2026 (map side); go-pmtiles and planetiler
writers (directory sizing); COG (Cloud-Optimized GeoTIFF) and FlatGeobuf as other
range-read single-file formats; zstd seekable format (zstd-seekable-2026 card in this
area).

**Decision proposed.** experiment: in m9-01, measure remote open with parallel head and
suffix requests, and pin the opened generation. No format change from PMTiles itself.
