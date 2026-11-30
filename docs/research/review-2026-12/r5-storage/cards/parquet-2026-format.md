---
id: parquet-2026-format
title: Apache Parquet format — encodings, pages and the page index
authors: Apache Parquet project
year: 2026
venue: specification (github.com/apache/parquet-format)
record: none (specification)
fulltext: https://github.com/apache/parquet-format/blob/master/Encodings.md
local: none (read through the GitHub API at commit 24102ed5c56e51b610a4897e5f79e76e43732d1d, 2026-08-19)
read: secondary
read_parts: [Encodings.md table of encodings and § Delta Encoding (DELTA_BINARY_PACKED); earlier docs read in sota-ingest-query.md § 2.4 (page index, Zeng et al.)]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** A columnar file format for tables. A column chunk is a sequence
of pages; each page is encoded (PLAIN, RLE_DICTIONARY, DELTA_BINARY_PACKED, …) and then
optionally compressed (Snappy, gzip, LZ4_RAW, zstd, Brotli). The optional page index
(column and offset index) lets a reader skip pages by row range and statistics.

**How it works (for a CSR `target` column).** DELTA_BINARY_PACKED stores, per block of 128
values, a minimum delta (zigzag ULEB128) and four miniblocks of 32 values, each bit-packed
with its own width (Encodings.md, "Delta Encoding"). The deltas run across the whole
column, so in a CSR column the first neighbour of each list is a negative or large delta
that sets the width of its miniblock. PLAIN stores fixed-width little-endian values.

**Results, with their conditions.** Our size count of the target column, lab CSRs, input
order (`/home/tux/graphlab/scratch/r5-storage-work/`; sizes, load-independent):

| bits per entry | lj | web-google | roadnet-ca |
|---|---|---|---|
| DELTA_BINARY_PACKED, target only | 21.62 | 20.49 | 16.06 |
| PLAIN `u64`, zstd level 1 per 1 MiB page (icebug-disk's form) | 19.09 | 25.64 | 13.70 |
| PLAIN `u64`, zstd level 3 per page | 19.18 | 23.84 | 14.40 |
| codec 0, data part only (spec § 7, earlier count) | 17.22 | 20.72 | 12.89 |
| codec 0, index included | 17.99 | 21.92 | 15.57 |

The zstd rows exclude the `indptr` file; the DELTA row excludes the 0.3–0.9 bits of
offsets. So on these three graphs a Parquet CSR is 0–25% larger than codec 0's data, and
smaller than codec 0 with its index on roadnet-ca only (whose per-node index is large,
2.68 bits per entry).

**Limits.** Random access below a page needs the page decoded from its start (and
decompressed). The `parquet` crate is pure Rust, but its zstd and some other codecs bind C
libraries unless pure-Rust alternatives are selected (not checked in detail here).

**Takeaways for Everygraph.**
- The size argument for keeping a graph in Parquet, against `.eg`, does not hold on these
  graphs. The argument is interoperability.
- Parquet is an import and export format (#33, m6-05). Reading a Parquet CSR (icebug-disk,
  GraphAr) is a decode at page granularity followed by our encoder; no id mapping or sort
  is needed when the file is already a sorted dense CSR, which makes it the cheapest
  ingest path we have after `.eg` itself.
- Test: decode-only throughput of a Parquet `u64` CSR column (zstd) with the pure-Rust
  `parquet` crate, one and 16 threads, against Stream VByte decode of the same lists.

**Safe claims and do-not-claim.** Citable: DELTA_BINARY_PACKED uses blocks of 128
values with four bit-packed miniblocks of 32 (Encodings.md). Our size count (input order,
lab CSRs) gives 21.62, 20.49 and 16.06 bits per entry for lj, web-google and roadnet-ca,
against codec 0 with index at 17.99, 21.92 and 15.57. Do not claim: page-index or decode
speeds (not measured), or that the size result holds beyond these three graphs.

**Citation leads.** "An empirical evaluation of columnar storage
formats" (PVLDB 2024), BtrBlocks, FastLanes (queue, bundle I).

**Decision proposed.** adopt as import/export only (already the plan); reject as an
execution format.
