---
id: afroozeh-2023-fastlanes
title: "The FastLanes Compression Layout: Decoding > 100 Billion Integers per Second with Scalar Code"
authors: Azim Afroozeh, Peter Boncz
year: 2023
venue: PVLDB 16(9), 2132–2144
doi: 10.14778/3598581.3598587
record: crossref:10.14778/3598581.3598587
fulltext: https://www.vldb.org/pvldb/vol16/p2132-afroozeh.pdf (local copy below)
local: /home/tux/graphlab/papers/ingest-query/2023-afroozeh-fastlanes.pdf sha256:d0d54a946303eca46f10b8e596af04669c2f358567d2bb2cf5f86366dd936910
code: https://github.com/cwida/FastLanes @ 916286313e0c0a43ee6f990a098b1727b36e1a76 (MIT; not cloned); Rust port https://github.com/spiraldb/fastlanes @ 19f8696350d87043ce1ce9d22504e25080b2976f (Apache-2.0; crate `fastlanes` 0.8.3, used by Vortex)
read: full
read_parts: [§1–5, Listings 1–2, Figs. 1–16, Tables 1–3]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128, plaisance-2015-maskedvbyte, parquet-2026-format]
cited_by: [afroozeh-2025-fastlanesfile, vortex-2026]
---
**Problem and contract.** A data layout for lightweight integer encodings (bit-packing,
FOR, DELTA, DICT, RLE) whose decoders are data-parallel on any SIMD width and fast even as
plain scalar code. Lossless; values are decoded a vector of 1,024 at a time; the layout
may permute values inside a vector. No file format here (that is the 2025 paper,
`afroozeh-2025-fastlanesfile`).

**How it works.** (1) Interleaved bit-packing for a virtual 1024-bit register: values of
width W are spread round-robin over 1024/T lanes of T bits (Fig. 1); 116 generated
unpack kernels, one per (W, T) (§2.1, Listing 2). The instruction set is load, store,
shift-with-mask, and/or/xor, add, set (Listing 1); a scalar path on `u64` emulates the
lanes. (2) The "transposed" layout for DELTA: a 1024-value vector is cut into register
rows so every lane holds an independent delta chain; one base per lane (Fig. 4). (3) The
Unified Transposed Layout: eight 8×16 tiles in the order 0,4,2,6,1,5,3,7 give full lane
use for T = 8, 16, 32 and 64 at once, so all columns of a table share one permutation
(§2.3, Fig. 6, with a proof that the order is unique). (4) FastLanes-RLE maps RLE to a
dictionary of run values plus a 1-bit DELTA index vector (Fig. 7). Bases cost 1 bit per
value, or about 0.21 bit when delta-coded per row group (§4, 7 → 7.21 bits for T = 64).

**Results, with their conditions.** Micro-benchmarks decode one vector 30 M times, data in
L1, turbo off, cycles per value; six CPUs (Ice Lake, Zen 3, Zen 4, M1, Graviton 2 and 3;
Table 2), clang (§3). Bit-unpacking reaches 70 values per cycle for T = 8, W = 1 (Fig. 8).
The `u64` scalar path is up to 8× faster than naive scalar for 8-bit lanes (Fig. 9).
Clang auto-vectorizes the scalar code to the speed of explicit intrinsics (Fig. 8, point
2). DELTA on the transposed layout is 3–40× faster than D4, DM, four-cursor and horizontal
SIMD (Fig. 15). FastLanes-RLE wins until runs exceed about 333 (Fig. 16). End to end:
`SUM(col)` over 10 GB of `u32` in RAM, Tectorwise, Ice Lake, up to 8 threads: up to 7×
faster than an uncompressed scan; the break-even falls from 4× compression (scalar) to
about 25% (Fig. 12). Left out: compression speed, real data (uniform random values for
Fig. 12), patching/exceptions (deferred), random access cost.

**Limits.** Authors: no exception scheme yet; cascades left to future work. Ours: the
1,024-value vector is the unit; a list shorter than that shares a vector with others, so
per-list access needs the vector's bases and a partial decode. The value permutation is
harmless in a relational scan but not for adjacency lists, where order inside a list is
the data. Uniform data only in the end-to-end test.

**Takeaways for Everygraph.**
- (a) Container: says nothing. One indirect point: the scalar code path auto-vectorizes,
  so a pure-Rust decoder needs no `unsafe` intrinsics and runs on wasm32 (the Rust crate
  `fastlanes` exists, Apache-2.0). That fits the core's rules better than hand-written
  SSSE3/NEON/simd128 decoders.
- (b) Property columns: per-pair or per-event `u32`/`i64` times and integer weights are
  the case FastLanes FOR/DELTA fits: long arrays aligned with the adjacency, read in
  order by kernels. The permutation inside a vector breaks alignment with entry offsets
  unless the column is decoded back to entry order, which the transposed layout makes
  free only for scans of whole vectors. Where: a future column codec (TOC codec field,
  `eg-container.md` § 5). Cheapest test: bytes and decode time of the orkut time or
  weight column with `fastlanes` FOR+bitpack vs raw `u32`, in one process.
- Adjacency (outside this bundle, for the codec readers): gap lists in 1,024-value
  interleaved vectors would cross list boundaries; the existing node-aligned Stream
  VByte records keep lists whole. Not a reason to change codec 0.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "an interleaved 1024-bit layout lets scalar code,
auto-vectorized by clang, decode bit-packed integers as fast as explicit intrinsics on
x86 and ARM (Afroozeh and Boncz 2023, Fig. 8)". Do not claim: "100 billion integers per
second" for real columns (L1-resident micro-benchmark, 1-bit width, one core); that it
is faster than Stream VByte on graph lists (not compared); that rustc auto-vectorizes it
equally (only clang++ was tested).

**Citation leads.** Follow-ups: the FastLanes file format (carded), GPU FastLanes
(DaMoN 2024, 10.1145/3662010.3663450), ALP (10.1145/3626717), G-ALP; "Can Delta Compete
with Frame-of-Reference?" (VLDB workshops 2024). References: Lemire and Boytsov
(SIMD-BP128), Damme et al. (lightweight integer compression survey), Polychroniou and Ross.

**Decision proposed.** monitor — no change to codec 0 or to raw Arrow columns for 0.1.
If a column codec is added later, prefer the pure-Rust `fastlanes` crate over writing
SIMD intrinsics.
