---
id: afroozeh-2025-fastlanesfile
title: "The FastLanes File Format"
authors: Azim Afroozeh, Peter Boncz
year: 2025
venue: PVLDB 18(11), 4629–4643
doi: 10.14778/3749646.3749718
record: crossref:10.14778/3749646.3749718
fulltext: https://www.vldb.org/pvldb/vol18/p4629-afroozeh.pdf
local: /home/tux/graphlab/papers/r5-storage/2025-afroozeh-fastlanesfile.pdf sha256:06747c0181f459b6c0234dbaf61237aadf4d05410d2a104409158c6f74a28dc2
code: https://github.com/cwida/FastLanes @ 916286313e0c0a43ee6f990a098b1727b36e1a76 (MIT; not cloned)
read: partial
read_parts: [abstract, §1, §2 (operators, expression pool, sampling; read quickly), §3 file format in full (Figs. 3–7), §4 evaluation in full (Tables 3–7), §5 related work skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [kuschewski-2023-btrblocks, afroozeh-2023-fastlanes, parquet-2026-format, nimble-2026]
cited_by: []
---
**Problem and contract.** An open columnar file format built only on lightweight,
data-parallel encodings (no Zstd/Snappy), with cascades written as "encoding expressions"
and multi-column compression (equality, one-to-one map between correlated columns).
Decoding is a vector (1,024 values) at a time; the API can return compressed vectors
(FOR, DICT) for compressed execution. Immutable files.

**How it works.** A table is cut into row groups of a fixed number of rows, a multiple of
1,024 (default 64 × 1,024; §3). Each row group has one column chunk per column; a chunk is
a set of **segments**, each holding one kind of encoded data (bit-packed codes, bases,
bit widths, dictionary bytes, offsets) plus an **entry-point array** with the offset of
each vector's data, so any vector can be decoded alone (§3, Figs. 5–7). The footer is a
FlatBuffer with row-group, column and segment descriptors (offset, size, expression, min
and max). The authors propose storing the footer apart from the data, in another file or
object (§3, "File Format Overview"). Encoding choice: rules first (constant, equal,
one-to-one columns), then trying a fixed expression pool (Table 2) on three sample
vectors, first, last and middle (Fig. 2: > 99% of the best ratio). The sample positions
are fixed, so the choice is a function of the data.

**Results, with their conditions.** One i4i.4xlarge (Ice Lake, 16 vCPU, 128 GiB); thread
count not stated (§4). Data: 36 Public BI tables, 64 K rows each (32 K for three), and
TPC-H (64 K rows per table). Size relative to FastLanes (Table 3): Public BI, Parquet+Snappy
+41%, Parquet+Zstd +2%, BtrBlocks +18%, DuckDB +66%; TPC-H, Parquet+Zstd 15.3% *smaller*
than FastLanes. Decode throughput (Table 4, row groups per second): on average 43× faster
than Parquet+Snappy, 44× than Parquet+Zstd, 7× than BtrBlocks, 29× than DuckDB. First-row
access (Table 5): 0.14 ms, 315× faster than Parquet+Snappy, 800× than BtrBlocks, 5× than
DuckDB — but Parquet is measured through a DuckDB `LIMIT 1` query and BtrBlocks by decoding
a whole block (§4, "Random access"), so this compares systems, not formats. AVX-512
cuts FastLanes decode time 42% vs SSE; Parquet and BtrBlocks gain nothing (Table 6).
Left out: encoding speed ("extremely basic", Table 4), files larger than 64 K rows, I/O,
cold cache, and any integrity check.

**Limits.** Authors: v0.1 encoder is slow; pool tuned on Public BI, weaker on TPC-H.
Ours: tiny samples per table make the throughput ratios fragile; no checksum anywhere in
the format; no alignment rule for segments (byte offsets in the footer, Fig. 7); C++.

**Takeaways for Everygraph.**
- (a) Container: per-vector entry points inside a segment are the same idea as `.eg`'s
  block directories (Elias–Fano byte offsets in the adjacency index): a fixed decode unit
  with an offset array. It has no integrity, no alignment and no commit protocol, so
  nothing to adopt for the container. Its footer-apart proposal is the opposite of
  `.eg`'s one-file rule (ADR 0007, 0027); the two-read open of `.eg` already gives the
  metadata-first access it wants.
- (b) Property columns: per-vector decode with entry points is how a compressed column
  could keep random access by row (a pair or event offset) at the cost of one vector
  (1,024 values) decoded. Fixed sample positions show that sampling-based selection can
  be deterministic, which D14 byte identity needs. Where: a future column codec, after
  0.1. Cheapest test: as in `afroozeh-2023-fastlanes`.
- Multi-column compression (equality, one-to-one) is relevant to `.eg` only where two
  columns are copies (e.g. a per-pair aggregate equal to a per-event value when every pair
  has one event); ADR 0028 already avoids that by storing per-event columns only when an
  `.events` section exists.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "a lightweight-only format can match Parquet+Zstd
size on Public BI (+2% for Parquet+Zstd, Table 3) while decoding much faster (Table 4)".
Do not claim: that it beats Zstd in size generally (TPC-H: −15.3%); the 800× random-access
figure as a format property; any multi-threaded or I/O-bound result.

**Citation leads.** Related work names Bullion (CIDR 2024), Nimble, LanceDB, Albis,
Artus/Capacitor; surveys [3, 49, 67, 102]; "Data formats in analytical DBMSs" (VLDBJ
2025). ALP for floats. GPU decoding (G-ALP, GPU FastLanes).

**Decision proposed.** monitor — nothing for the 0.1 container; keep as the reference
design for a seekable compressed column codec if one is ever added.
