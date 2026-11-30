---
id: lemire-2018-croaring
title: "Roaring Bitmaps: Implementation of an Optimized Software Library"
authors: Daniel Lemire, Owen Kaser, Nathan Kurz, Luca Deri, Chris O'Hara, François Saint-Jacques, Gregory Ssi-Yan-Kai
year: 2018
venue: Software: Practice and Experience 48(4)
doi: 10.1002/spe.2560
arxiv: 1709.07821
record: openalex:W2759878005; crossref:10.1002/spe.2560
fulltext: https://arxiv.org/abs/1709.07821 (v6, 7 Feb 2022)
local: /home/tux/graphlab/papers/storage/2018-lemire-roaringsoftware.pdf sha256:ee5dcfcbbe5b7f6e20db5a9b122d81a13efb2b257ddd002007891510087e8e95
code: https://github.com/RoaringBitmap/CRoaring v0.2.33 (C, Apache-2.0; not cloned)
read: full
read_parts: [§1–6, Tables 1–13, Fig. 1–9, Alg. 1–3, App. A–C]
retrieved: 2026-11-30
area: r5-storage
cites: [chambi-2016-roaring, lemire-2016-roaring, lemire-2016-simdintersect]
cited_by: []
---
**Problem and contract.** CRoaring, a C Roaring library with SIMD set operations, benchmarked
against an uncompressed bitset, a sorted `std::vector`, `std::unordered_set`, BitMagic,
EWAH, WAH and Concise. Exact sets of 32-bit integers.

**How it works.** Roaring (bitset, array, run containers; see `chambi-2016-roaring`,
`lemire-2016-roaring`) plus: `bts`/`sbb` to set bits and track cardinality at ~1.8
cycles/bit (§3.2); AVX2 Harley–Seal popcount, ~2× `popcnt` (§4.1); SSE4.2 `pcmpistrm`
array intersection (§4.2, Fig. 6); SIMD merge network for unions (§4.3); SIMD difference and
symmetric difference (§4.4–4.5).

**Results, with their conditions.** i7-6700 (Skylake) 3.4 GHz, turbo off, one thread, GCC 5.4
`-O3 -march=native`, warm, inputs immutable, outputs materialized. Densities from Table 3.
| per input value | bitset | sorted vector | Roaring |
|---|---|---|---|
| memory, bits (Table 4) | 5.7 (d 0.17) … 888 (d 0.0008) | 32 | 0.34 … 15.1 |
| iterate, cycles (Table 5) | 6.7–10 (d ≥ 0.06); 33–46 (d ≈ 0.001) | "practically free" | 5.2–9.6 |
| membership, cycles/query (Table 6) | 2.4–3.7 | 152–661 | 17–77 |
| 2-by-2 AND, cycles (Table 7a) | 0.13–0.42 (d ≥ 0.06); 19.5–33 (d ≈ 0.001) | 3.3–7.8 | 0.08–1.43 |
| 2-by-2 OR, cycles (Table 7b) | 0.13–0.40; 13.6–23.7 | 5.5–7.7 | 0.17–3.87 |
| wide union of 200 (Table 8) | 0.09–0.35; 9.9–16 | 37–619 | 0.04–3.26 |
Large set (App. B, Table 12: 100 × 10^7 ClusterData ints in [0, 10^9), density 1 %): bitset
100 bits/value, AND 25.4 cycles; vector 32 bits, AND 11.2; Roaring 13.5 bits, AND 2.58,
membership 381 cycles vs bitset 4.9. SIMD code gives 1.2–5× over CRoaring's own scalar code
(Tables 10, 13).
Left out: multi-threaded operations; frontier-style workloads (a set built once per BFS level
and scanned once); the cost of clearing a bitset between uses; ARM; universes above 10^9.

**Limits.** The authors: no single structure wins everywhere; run-container operations are not
vectorized; random access is up to 3× slower than BitMagic because of the key binary search.
Ours: the tests are database bitmaps, not graph frontiers.

**Takeaways for Everygraph.** (Frontier sets, view masks, visited sets.)
- Visited sets and dense frontiers: use a plain bitset. At densities ≥ ~6 % a bitset is 1.5–2×
  faster than Roaring on AND/OR and 5–20× faster on membership (Tables 6–7). A visited set
  over Friendster (65.6 M nodes) is 8.2 MB as a bitset (arithmetic), small next to the
  adjacency, and its membership test is the hot path of BFS. Roaring would cost 17–77 cycles
  per test.
- Sparse frontiers: a sorted array (which Everygraph's frontier drivers already take as node
  lists, `crates/everygraph-kernels/src/edge_map/mod.rs:21-65`) iterates for free; building
  one is a sort or a scan. Roaring helps only when sparse sets must be intersected or unioned
  with each other, which BFS-like kernels do not do.
- View masks: Roaring fits masks kept between calls over large universes at low density
  (≤ 1 %), for example a community or k-core shell in a 65 M-node graph: 13.5 bits/value at
  1 % vs 100 bits for a bitset (Table 12). With run containers and a locality order it can be
  far smaller (see `lemire-2016-roaring`).
- Cost and risk: results are exact and order-free, so D14 holds; parallel set operations are
  by key range. Pure Rust: a Rust port exists (`roaring` crate; licence and wasm build not
  checked here); CRoaring is C and is excluded from the core.
- Cheapest falsifiable test: record frontier densities per BFS level on orkut, twitter-sym and
  Friendster (counts only), and the densities of the view masks the API creates. If no
  persistent mask falls below ~1 % density on graphs ≥ 10 M nodes, Roaring has no role.

**Safe claims and do-not-claim.** Citable, with conditions (i7-6700, one thread,
turbo off, warm): membership costs 2.4–3.7 cycles in a bitset and 17–77 in Roaring
(Table 6); at 1% density over [0, 10^9) Roaring takes 13.5 bits per value against 100 for a
bitset (Table 12). Do not claim: multi-threaded results, frontier workloads (not tested),
or ARM results.

**Citation leads.** Rust `roaring` crate (licence and wasm build to
check); BitMagic (software).

**Decision proposed.** defer (bitset for visited/dense frontiers, sorted arrays for sparse
frontiers stay; revisit Roaring only for persistent sparse view masks after the density count).
