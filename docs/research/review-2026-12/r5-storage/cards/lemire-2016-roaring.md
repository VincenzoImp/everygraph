---
id: lemire-2016-roaring
title: Consistently faster and smaller compressed bitmaps with Roaring
authors: Daniel Lemire, Gregory Ssi-Yan-Kai, Owen Kaser
year: 2016
venue: Software: Practice and Experience 46(11)
doi: 10.1002/spe.2402
arxiv: 1603.06549
record: openalex:W2949366051; crossref:10.1002/spe.2402
fulltext: https://arxiv.org/abs/1603.06549 (v4, 2 Mar 2018)
local: /home/tux/graphlab/papers/storage/2016-lemire-roaring.pdf sha256:6e4a1e84d755ac48ddee938cd743b392fe5cbf63df92b1f41fc252c00a862d07
code: https://github.com/RoaringBitmap/RoaringBitmap v0.5 (Java, Apache-2.0; not cloned)
read: full
read_parts: [§1–7, Alg. 1–3, Tables I–VI, App. A]
retrieved: 2026-11-30
area: r5-storage
cites: [chambi-2016-roaring, lemire-2016-simdintersect]
cited_by: [lemire-2018-croaring]
---
**Problem and contract.** Add run containers to Roaring so sorted data with long runs
compresses as well as RLE bitmaps, without losing Roaring's speed. Exact.

**How it works.** Third container: sorted (start, length−1) pairs of 16-bit values, 2 + 4r bytes
(§4). `runOptimize` converts a container to runs only if smaller; run counting on bitmaps uses
popcount of `(C << 1) ANDNOT C` and stops early above 2047 runs (Alg. 1). Six container pairs
for each operation, with predicted output types (§5.1). Lazy unions skip cardinality updates.

**Results, with their conditions.** Java 8 (JMH), i7-4770 3.4 GHz, one thread, 8 datasets × 200
bitmaps (universes 0.2–4.3 M), heap and memory-mapped.
- Size (Table Ic): Roaring+Run 0.34–15.1 bits/int; on sorted data it beats Concise/WAH in 3 of 4
  cases (WeatherSort 0.34 vs 0.43); plain Roaring 3.2 there.
- Speed (Table III, relative to Roaring+Run): random access 14–920× faster than Concise/WAH;
  successive intersections 3.5–460×; unions 1.7–43×. Runs cost at most ~25 % on random access
  and make sorted-data intersections up to 2× faster.
Left out: uncompressed bitsets, sorted arrays, hash sets (only bitmap formats compared, §6);
multi-threading; graph data.

**Limits.** No baseline that Everygraph would use. Gains depend on sorted (run-rich) data.

**Takeaways for Everygraph.** Run containers matter for view masks only if masks are runs of
consecutive ids, which happens after a locality order (Leiden-DFS, BP) or for id-range views.
Cheapest test: count runs per 2^16 chunk of real view masks (for example a k-core or a
community in BP order) and compute Roaring+Run size against n/8 bytes. Frontier use: see
`lemire-2018-croaring`.

**Safe claims and do-not-claim.** Citable, with conditions (Java 8, one thread,
i7-4770, 8 datasets, universes up to 4.3 M): Roaring with run containers is 0.34–15.1 bits
per integer (Table Ic) and runs cost at most about 25% on random access (Table III). Do not
claim: results against uncompressed bitsets or sorted arrays (not compared), or any result
on graph data.

**Citation leads.** CRoaring (carded). Rust `roaring` crate (software).

**Decision proposed.** defer.
