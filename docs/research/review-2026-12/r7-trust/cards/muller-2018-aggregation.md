---
id: muller-2018-aggregation
title: Reproducible Floating-Point Aggregation in RDBMSs
authors: Ingo Müller, Andrea Arteaga, Torsten Hoefler, Gustavo Alonso
year: 2018
venue: IEEE 34th International Conference on Data Engineering (ICDE 2018), 1049–1060
doi: 10.1109/ICDE.2018.00098
record: openalex:W2789037937 (arXiv 1802.09883, extended version)
fulltext: https://arxiv.org/abs/1802.09883
local: /home/tux/graphlab/papers/numerics/2018-muller-repro-aggregation-rdbms.pdf sha256:49cfc5939a00f6244fb0cc528c19a06aa20021d7ced1ef33631ef125ac6d935a
read: full
read_parts: [§I–VII, Fig. 4, Fig. 10, Tables II–IV; appendix skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [demmel-2015-reproducible, arteaga-2014-bitrep]
cited_by: []
---
**Problem and contract.** GROUP BY with SUM over floats that gives the same bits for any
physical order, thread count and partitioning ("data independence"). Motivation includes
a graph case: PageRank on permutations of web-Google (900 k pages) swapped the ranks of
about 10–20 pages from run to run (§I).

**How it works.** A drop-in type repro<T,L> (L levels of pre-rounding, after Demmel–
Nguyen and Arteaga; SIMD version RSumSimd, §III). Naive use in hash aggregation costs
4–12× (§IV, Fig. 4: 16 groups; "between 4× and 12× slower … than with integers or IEEE
floats"; about 12 FP ops and 4 loads/stores per level per add). Fix (§V): summation
buffers. Each group keeps a small buffer of raw values plus its repro state; values are
appended and summed in a vectorized batch when the buffer is full; partitioning (fan-out
256, recursive) keeps buffers in cache; per-thread private tables are merged into a
shared table with repro += repro.

**Results, with their conditions.** 2× Xeon E5-2630 v3 (16 cores, HT and frequency
scaling off), n = 2^30 key/value pairs, 2^0..2^30 groups:
- Slowdown vs built-in floats, geometric mean over group counts (Table III/§VI-D):
  1.87–2.35 for float-based types, 2.12–2.41 for double-based; up to more than that
  for 2^8–2^12 groups and for almost distinct keys (> 2^26 groups).
- End to end, TPC-H Q1 in MonetDB with DOUBLE columns (Table IV, CPU time): +14.4%
  unbuffered, +2.7% with summation buffers; sorting the input instead: 727% of baseline.
- Integers cost what floats cost in the same operator (Fig. 4).

**Limits.** One machine; aggregation in isolation is the worst case; DECIMAL baselines
are unbuffered. Not exact: L levels set the precision. The paper notes integer sums can
also be non-reproducible on overflow (footnote 6).

**Takeaways for Everygraph.**
1. Our case "schedule-dependent sums" (bucket aggregation of (community, community,
   weight) triples in out-of-core Leiden; future m4-03 aggregation) is their GROUP BY.
   Their best float answer costs about 2×; their integer baseline costs 1×. Our fixed-
   point i64 is that integer baseline. This is the strongest evidence that fixed point
   is the least-cost mechanism for per-group sums. Keep R5.
2. Sorting to fix the order cost 7× CPU on Q1: do not fix order by sorting buckets in
   the aggregation path (sota-numerics option A rejected; this confirms it).
3. Summation buffers are a pattern for any per-entity float sum we cannot make integer:
   buffer, then sum in a fixed or exact way. Applies to map tiles with float payloads.
4. Their PageRank example is a citable fact for the docs: float order changes ranks,
   not only last bits (10–20 swaps on 900 k pages).

**Safe claims and do-not-claim.** Safe: "reproducible float GROUP BY costs about 2× in
isolation and 2.7% end to end on TPC-H Q1 with summation buffers (Müller et al. 2018)".
Do not claim 2.7% for aggregation-heavy graph kernels: Q1 is dominated by other work.

**Citation leads.** Cieslewicz and Ross 2007 (adaptive aggregation); Müller et al.
SIGMOD 2015 (cache-efficient aggregation); Goodrich and Eldawy SPAA 2016.

**Decision proposed.** adopt as evidence (docs, ADR 0014 rationale for fixed point);
nothing to build.
