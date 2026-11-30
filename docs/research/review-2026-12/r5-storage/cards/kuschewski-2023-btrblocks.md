---
id: kuschewski-2023-btrblocks
title: "BtrBlocks: Efficient Columnar Compression for Data Lakes"
authors: Maximilian Kuschewski, David Sauerwein, Adnan Alhomssi, Viktor Leis
year: 2023
venue: Proceedings of the ACM on Management of Data 1(2), article 118 (SIGMOD 2023)
doi: 10.1145/3589263
record: crossref:10.1145/3589263
fulltext: author's version (TUM), local copy below
local: /home/tux/graphlab/papers/ingest-query/2023-kuschewski-btrblocks.pdf sha256:e3e8ae1911a776d83786bb511db1845fa7cbde4db604d01705d93e16cc9e65ac
code: https://github.com/maxi-k/btrblocks @ c950c3c01c1fbf91007936b05781d431a29a60d3 (MIT; not cloned, licence file read)
read: full
read_parts: [§1–8 (body text), Table 1, Listings 1–3, Figs. 1–8, Tables 2–5; related work §7 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128, lemire-2016-roaring, parquet-2026-format]
cited_by: [afroozeh-2025-fastlanesfile, vortex-2026, zeng-2023-columnar]
---
**Problem and contract.** A columnar compression scheme for data lakes: compress typed
columns (integers, doubles, strings) losslessly, bit-exact, so that a scan from S3 at
100 Gbit/s is not bound by decompression. It only produces compressed blocks; metadata,
statistics and indexes are "completely orthogonal" and left to other layers (§2.1,
"Metadata & Statistics"). No update model: blocks are written once.

**How it works.** Each column is cut into blocks of 64,000 values (§2.2). Per block, a
recursive scheme picker (Listing 1, §3): collect min, max, unique count and average run
length; drop schemes that cannot win (RLE if mean run < 2; Frequency if ≥ 50% unique);
compress a sample with every remaining scheme and keep the best ratio; recurse on the
scheme's outputs (RLE values and lengths, dictionary codes, ...) up to depth 3. The sample
is 10 runs of 64 values from random positions in non-overlapping parts of the block (1%,
Fig. 2). The pool (Table 1, Fig. 3): RLE, One Value, Dictionary, Frequency (top value +
bitmap + exceptions), FOR + bit-packing (SIMD-FastBP128, SIMD-FastPFOR from Lemire's
library), FSST for strings, and Pseudodecimal Encoding, new, for doubles (§4: a double
becomes (digits, exponent) when some power of ten round-trips exactly; −0.0, ±Inf, NaN
and the rest are patches; Listing 2). NULLs and exceptions are Roaring bitmaps (C++
CRoaring). Decoders are AVX2 and may write up to 32 bytes past the output end (Listing 3).

**Results, with their conditions.** One c5n.18xlarge (36 cores, AVX-512, 192 GiB), GCC
10.3, TBB, memory pre-touched, repeated runs averaged (§6). Data: 43 largest tables of
the Public BI benchmark, 119.5 GB in memory, 2,451 columns (§6.1), plus TPC-H. Sampling
costs 1.2% of compression time, picks a scheme within 2% of the best 77% of the time and
compresses 3.3% worse than the optimum (§6.3, Figs. 5–6). Compression ratio beats every
format except Parquet+Zstd (Fig. 7). In-memory decompression, all threads: 2.6×, 3.6×,
3.8× faster than Parquet, Parquet+Snappy, Parquet+Zstd on Public BI; 2.6×, 3.9×, 4.2× on
TPC-H (§6.6, Fig. 8). Full-dataset loads from S3, five largest workbooks, 10,000 loads
each: cost $0.97 vs $2.47 (Parquet), $1.74 (Snappy), $1.70 (Zstd); BtrBlocks reaches
T_c = 86.2 Gbit/s of compressed data against 91 Gbit/s for the raw S3 client (Table 5).
Scalar versions of every decoder are only 17% slower, still 2.3× faster than the best
Parquet (§6.8). What it counted: decode into memory only, no query work. What it left out:
the column-at-a-time S3 test (9× cheaper) is skewed by BtrBlocks storing one file per
column against Parquet's three dependent footer reads, as the authors say (§6.7, "Cost
comparability"); compression is "similar to Parquet" but given only qualitatively;
Parquet readers were Arrow C++ low-level API with row group 2^17.

**Limits.** Authors: no metadata layer, no compressed execution, x86 intrinsics. Ours:
the sample positions are random (§3.1), so the chosen cascade, and so the bytes, depend on
the RNG unless it is seeded (the code's seeding was not checked). Decoders over-write the
output buffer by up to 32 bytes. Block size 64,000 is not a power of two. C++ only, with
C++ dependencies (FastPFOR, CRoaring, FSST). Data is BI tables, not graph columns.

**Takeaways for Everygraph.**
- (a) Single-file container with 4 KiB sections, per-section hashes, A/B commit,
  deterministic bytes: says nothing. It argues for keeping metadata out of the data file,
  which `.eg` does the other way (one file, TOC at the end). One lesson does carry: the
  S3 result shows that a footer needing dependent reads costs real money on remote
  storage; `.eg` opens in two reads (header blocks, then TOC; ADR 0007), which is the
  right order.
- (b) Property columns as Arrow buffers: the main lesson. A small pool of lightweight
  schemes picked per block by sampling reaches about Parquet+Zstd size at several times
  the decode speed. `.eg` columns are raw Arrow buffers (`eg-columns.md` § 3): zero-copy,
  no decode. For hot per-pair weights and per-event times (ADR 0028) the gain would be
  size, at the cost of a decode step and of the zero-copy Arrow export (ADR 0019). Where:
  a later column codec value in the TOC (`eg-container.md` § 5, codec field), after 0.1.
  Conditions: cold or wide columns, and HTTP-range reads where bytes cost. Risk: the
  picker must be deterministic (seeded, or a fixed rule) for D14 byte identity; the C++
  code cannot be used; Vortex's `vortex-btrblocks` (Rust, Apache-2.0) is the
  alternative (card `vortex-2026`). Cheapest test: write the orkut `f32` weight and a
  `u32` time column with Vortex's compressor and with raw Arrow, compare bytes and the
  weighted PageRank iteration time (#240).
- (c) Static base plus segments: says nothing; blocks are immutable.
- Pseudodecimal shows the cost of exact float round-trip: −0.0 and NaN payloads are
  exceptions. `.eg` already writes canonical NaN and no −0.0 in result sections
  (`eg-container.md` § 1), which makes such a scheme simpler, not harder.

**Safe claims and do-not-claim.** Safe: "cascaded lightweight encodings picked by
sampling decompress 2.6–3.8× faster in memory than Parquet variants on Public BI, at a
ratio below only Parquet+Zstd (Kuschewski et al., §6.6, Fig. 8)". Do not claim: that
BtrBlocks is 9× cheaper to scan than Parquet in general (that test mixes file layout
with compression, §6.7); that it beats Zstd on size; that its results hold for graph
property columns, or for single-threaded decode (Fig. 8 is all threads).

**Citation leads.** Citers (Semantic Scholar, 92): FastLanes file format (carded),
ALP (10.1145/3626717, floats; in Vortex), "Data formats in analytical DBMSs" (VLDBJ,
10.1007/s00778-025-00911-1), Pcodec (arXiv 2502.06112), "Can Delta Compete with FOR?"
(VLDB workshops 2024), G-ALP and GPU FastLanes, "Towards Functional Decomposition of
Storage Formats" (CIDR 2025), "Virtual: Compressing Data Lake Files" (EDBT 2025),
OptFSST, "When Is a Columnar Scan Bandwidth-Bound?" (arXiv 2606.22423). Reference:
Damme et al. on cascades (cost model), FSST (PVLDB 2020).

**Decision proposed.** monitor — no change for 0.1: raw Arrow columns stay. Revisit as a
column codec when a column's size, not its read time, limits a target graph; test with
the Rust implementation in Vortex, never the C++ one.
