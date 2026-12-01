---
id: lemire-2016-simdintersect
title: SIMD Compression and the Intersection of Sorted Integers
authors: Daniel Lemire, Leonid Boytsov, Nathan Kurz
year: 2016
venue: Software: Practice and Experience 46(6)
doi: 10.1002/spe.2326
arxiv: 1401.6399
record: openalex:W2951870329; crossref:10.1002/spe.2326
fulltext: https://arxiv.org/abs/1401.6399 (v13, 20 Apr 2020)
local: /home/tux/graphlab/papers/storage/2016-lemire-simdintersect.pdf sha256:8423c15c9f1377052cc27fc421dee459e716dba9bf7758f87ddd7d05f99adf66
code: https://github.com/lemire/SIMDCompressionAndIntersection (Apache-2.0, per §7.1; not cloned)
read: full
read_parts: [§1–8, Tables I–VIII, Fig. 1–10, Alg. 1–4, App. A–B]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [chambi-2016-roaring, lemire-2016-roaring, lemire-2018-croaring]
---
**Problem and contract.** Decode sorted 32-bit lists compressed with deltas fast, and intersect
sorted lists fast, for conjunctive queries. Exact results.

**How it works.** Codecs: S4-BP128 (bit packing in blocks of 128 interleaved for 4-lane SIMD),
S4-FastPFOR (patched), VARINT. Deltas D1 (x_i − x_{i−1}), D2, DM, D4 (x_i − x_{i−4}); D4 is
4× larger deltas (~2 bits/int more) but needs one `paddd` per 4 ints (Table III). The prefix
sum is fused into unpacking, halving register stores (§5, Alg. 1). Intersections on
uncompressed arrays (§6): V1 compares one value of the short list with T = 8 values of the long
list; V3 adds a two-level search in 4T blocks; SIMD galloping doubles the step in units of T.
Hybrid: V1 if ratio < 50, V3 if < 1000, galloping above (§6.2.1). Lists are always decompressed
before intersecting (§7.7).

**Results, with their conditions.** Xeon E5-1620 (Sandy Bridge) 3.6 GHz, one thread, GCC 4.7,
data in RAM, SSE only.
- Decode (Table V, ClusterData, 2^16 ints): S4-BP128-D4 5.4 G ints/s at 6.0 bits/int (dense),
  4.4 G at 16.5 (sparse); D1 3.9 / 3.0; VARINT 1.2 / 0.3 G ints/s at 8.0 / 17.2 bits/int.
- Intersection (Fig. 7, synthetic): long list 2^22 ints, short list from 2^22 down to ~420.
  V1 best up to 16:1, galloping best beyond 1024:1; SIMD hybrid up to 2× scalar galloping up to
  64:1, near equal beyond. Uniform data is up to 2.5× slower than clustered (§7.6).
- Real queries (Table VI, uncompressed): SIMD SvS 0.5 / 0.7 / 1.5 ms per query vs galloping
  0.7 / 1.4 / 2.8 vs merge 2.8 / 3.3 / 6.6 (GOV2 sorted, GOV2 unsorted, ClueWeb09). Short lists
  in these queries have 140 K–480 K entries (Table IV).
- Compressed plus bitmaps (Table VII): ClueWeb09 S4-BP128-D4 5.6 ms at 7.5 bits/int without
  bitmaps, 1.9 ms at 9.1 bits/int with B = 32; VARINT 17.5 ms.
- Skipping inside compressed lists (Table VIII, VARINT, blocks of 32 or 256): slower than
  decode-and-gallop in most cases (up to 60 %), faster in a few (up to 15 %).
Left out: lists of tens of entries (the shortest list tested is ~420); multi-threading;
AVX2/AVX-512, ARM; cost of the scalar tail when lengths are not multiples of T.

**Limits.** Posting-list workloads with long lists. Graph intersections in triangle counting
on a degree-ordered forward adjacency are mostly short-vs-short (both lists bounded by about
√(2m) out-degree) with a hub tail. That regime is not measured here.

**Takeaways for Everygraph.**
- Triangle and common-neighbour kernels: the lab merge is a branchless scalar merge
  (`79446ebc88b2:lab/m1-13-compressed/src/kernels.rs:426`). Candidates: V1 with T = 8 for ratios < 50, and
  galloping for ratios ≥ 1000 (hub against a small list). Pure Rust with `core::arch` SSE2,
  NEON and wasm simd128 `i32x4.eq`; counts are exact, so D14 holds. Cheapest test: interleaved
  A/B of merge vs merge+galloping-above-ratio vs V1 on orkut and twitter-sym forward lists, in
  one harness run.
- Compressed-domain intersection: the evidence says decode-then-intersect wins for fast
  codecs; skipping needs a sampled index (~2 bits/int for Skipper) and still loses. Do not
  pursue intersection on Stream VByte blocks without full decode.
- Codec: D4 or DM deltas would speed the prefix sum of Stream VByte decode at a size cost of
  1–2 bits/entry; Everygraph's lists are short, so the prefix sum is a small share of decode.
  Not worth a format change without a measured decode profile.
- Bitmap hybrid for hub lists (HYB+M2, up to ~3× faster queries, larger index) maps to "hub
  rows as bitsets" for triangle counting; it costs n/8 bytes per hub and must fit the budget.

**Safe claims and do-not-claim.** Citable, with conditions (Xeon E5-1620,
one thread, SSE only, warm): S4-BP128-D4 decodes 5.4 G ints/s at 6.0 bits/int on dense
ClusterData (Table V); the V1/galloping hybrid is up to 2× scalar galloping up to 64:1 size
ratios (Fig. 7); skipping inside VARINT lists was slower than decode-and-gallop in most
cases (Table VIII). Do not claim: results for lists of tens of entries (shortest tested
about 420), for AVX2, ARM or wasm, or for graph triangle workloads.

**Citation leads.** Stream VByte, SIMD-BP128, Culpepper–Moffat
HYB+M2 (queue). Code: github.com/lemire/SIMDCompressionAndIntersection.

**Decision proposed.** experiment (intersection kernel A/B; no format change).
