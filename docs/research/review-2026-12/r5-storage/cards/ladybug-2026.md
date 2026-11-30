---
id: ladybug-2026
title: LadybugDB — the icebug-disk reader (Parquet-backed relationship tables)
authors: LadybugDB contributors (Kùzu fork)
year: 2026
venue: software (GitHub)
record: none (software)
fulltext: https://github.com/LadybugDB/ladybug
local: /home/tux/graphlab/scratch/competitors/ladybug (clone made by r6-systems)
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266, 2026-11-29 (MIT)
read: code
read_parts: [docs/icebug-disk.md, src/storage/table/ice_disk_rel_table.cpp:1-230]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** Query a graph stored as icebug-disk Parquet files with Cypher,
without importing it. Tables are immutable (`docs/icebug-disk.md`).

**How it works.** A relationship table backed by icebug-disk opens two `ParquetReader`s per
scan state, one for `indices` and one for `indptr` (`ice_disk_rel_table.cpp:76-99`). The
whole `indptr` file is decoded once into a `std::vector` shared by all threads
(`loadIndptrData`, `:192-230`). A scan from a set of bound source nodes reads only the rows
`[indptr[minNode], indptr[maxNode + 1])` and the row groups that cover them
(`:124-176`); the comment says this turns a full-query scan "from O(#batches × #edges) into
O(#edges) total". The edge rows are then decoded by the Parquet reader, row group by row
group. Object-store URIs (`s3://`, `https://`) are accepted as storage.

**Results, with their conditions.** None read. The r6-systems area owns LadybugDB's speed.

**Limits.** This is decoding, not zero-copy: every query that touches a list decodes the
Parquet pages (zstd, then PLAIN `u64`) that hold it. Random access is at row-group or page
granularity: a 1-neighbour lookup decodes at least one page. Range pruning uses the
min-max of the bound nodes, so a scattered frontier reads the whole span between them.

**Takeaways for Everygraph.**
- Evidence that "running on an external CSR without import" in a database means a
  per-query decode of a columnar file, with the row pointers held decoded in RAM. The same
  shape fits our `CompressedStream` source: index in memory, data read through
  `ByteSource`. A Parquet-backed `Source` would decode pages instead of Stream VByte
  records and could serve sequential scans; it would be slow for random lists.
- For the bridge to LadybugDB (S13, ADR 0021), icebug-disk export is enough; LadybugDB does
  not need our bytes.

**Safe claims and do-not-claim.** Citable from the code (commit ea5848c): an icebug-disk
relationship scan decodes the whole `indptr` file once into memory and reads only the row
groups that cover `[indptr[minNode], indptr[maxNode + 1])`
(`ice_disk_rel_table.cpp:124-230`). Do not claim: zero-copy access, or any speed (none read;
r6-systems owns it).

**Citation leads.** Kùzu (CIDR 2023, queue); r6-systems' LadybugDB card.

**Decision proposed.** monitor; use as the reader side of the export experiment of
`icebug-format-2026`.
