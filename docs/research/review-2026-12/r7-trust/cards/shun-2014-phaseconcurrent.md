---
id: shun-2014-phaseconcurrent
title: Phase-concurrent hash tables for determinism
authors: Julian Shun, Guy E. Blelloch
year: 2014
venue: SPAA '14, 96–107
doi: 10.1145/2612669.2612687
record: openalex:W2047662881
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2014-shun-phase-concurrent-hash.pdf sha256:0465bcb58dd4ea6a23f0356c628ff58de849b545905e990077e53f3eca0a2b6c
read: full
read_parts: [§1–7, Fig. 1–5, Tables 1–8; correctness proofs of §4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal]
cited_by: []
---
**Problem and contract.** A concurrent hash table whose state at any quiescent point
depends only on the set of operations applied, not their order (internal determinism of
the structure). Phase-concurrent: inserts with inserts, deletes with deletes, finds and
elements() together; types never mixed in time. Definitions (§1): external determinism
= same output for the same input; internal = some intermediate steps deterministic too.

**How it works.** Open addressing with prioritized linear probing, extending the
sequential history-independent table of Blelloch and Golovin: a higher-priority key
displaces a lower one (CAS), so the layout equals the one built by inserting in priority
order (§3–4). Deletes shift a replacement back, no tombstones. Duplicate keys combine
values with a commutative function (min or +) via double-word CAS (§4, "Combining").
elements() packs the table, so its output order is deterministic.

**Results, with their conditions.** 40-core 4× Xeon E7-8870, 80 hyperthreads, n = 10^8.
- Table ops: deterministic linearHash-D is 1.3–4.1× faster than hopscotch and chained
  hashing (phase-concurrent use), "only slightly" slower than its non-deterministic twin
  linearHash-ND; up to 52× over sequential linear probing; inserts 1.3× slower than
  random writes at load 1/3 (abstract, Tables 1–2).
- Applications, det ÷ non-det at 40h: remove duplicates 7–23% slower (Table 3); Delaunay
  refinement 0.033 vs 0.031 s (Table 4); suffix tree about equal (Table 5); edge
  contraction about 15% slower (Table 6: 0.154/0.136, 0.265/0.229, 0.272/0.235 s on
  3D-grid, random, rMat); BFS with a hash frontier vs non-det table about equal, but
  16–35% slower than array-based BFS (Table 7); spanning forest via hash reservations
  14–26% slower than array reservations (Table 8).

**Limits.** No resizing implemented (outlined only); phases must be separated by the
programmer; the "+" combine is deterministic only for an associative, commutative
operation in the machine type: for floats, CAS-accumulated + depends on arrival order
(not discussed). Integer keys and values only in the experiments.

**Takeaways for Everygraph.**
1. Edge contraction with a combining function is Leiden's aggregation step (community
   pairs → summed weights). Their 15% deterministic overhead is the cost of priority
   placement, with integer values. Our aggregation sums fixed-point i64 weights, so a
   "+" combine is order-free; any hash-based aggregation we add (m4-03, out-of-core
   buckets) can use a phase-concurrent, history-independent table and stay deterministic
   at ~1.15×, provided weights stay integer (R5). Note for the spec: never combine f64
   weights in a concurrent table.
2. The output order of a hash-based step must be a function of the key set: either a
   history-independent layout or a sort. Applies to any frontier or candidate list we
   build with a hash set (R8 covers std hash maps; this extends it to concurrent tables).
3. For question (2) the lesson is narrow: deterministic data structures cost 7–26% over
   non-deterministic twins on 40 cores, far below our 2.4–3.0×. So our gap is not
   explained by data-structure determinism; look at rounds and locality
   (nguyen-2014-dig, gottesburen-2022-deterministic).

**Safe claims and do-not-claim.** Safe: "a deterministic phase-concurrent hash table
costs about 15% over a non-deterministic one in edge contraction on 40 cores (Shun and
Blelloch 2014)". Do not claim it covers float combining.

**Citation leads.** Blelloch and Golovin 2007 (strongly history-independent hashing);
Shun et al. 2014 connected components ("simple parallel and deterministic" CC, their
[31]); Gao et al. lock-free linear probing; Herlihy et al. hopscotch hashing.

**Decision proposed.** monitor; adopt the two rules (integer combine only; key-set-
determined output order) into the spec of any future concurrent aggregation.
