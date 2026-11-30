---
id: pandey-2021-terrace
title: "Terrace: A Hierarchical Graph Container for Skewed Dynamic Graphs"
authors: Prashant Pandey, Brian Wheatman, Helen Xu, Aydin Buluc
year: 2021
venue: SIGMOD 2021, 1372–1385
doi: 10.1145/3448016.3457313
record: crossref:10.1145/3448016.3457313
fulltext: local copy (author-distributed PDF already in the library)
local: /home/tux/graphlab/papers/storage/2021-pandey-terrace.pdf sha256:c2a16d3f263a098627fa6e36fac99fc6e55cbad4e5b17322ebb76722efb372b0
code: none read
read: full
read_parts: [§1–8, Tables 1–11, Figs. 2–12; references skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2019-aspen, shun-2015-ligraplus, zhang-2017-cagra]
cited_by: [wheatman-2024-byo]
---
**Problem and contract.** An in-memory, uncompressed, updatable graph container that keeps
CSR-like scan speed on skewed graphs. Directed, optionally weighted; batch inserts and
deletes run in phases separate from queries (locks per vertex and in the PMA; §5, §6).

**How it works.** Three levels chosen by degree (§3–4, Fig. 5): (1) a vertex block of one
cache line holding degree, a B-tree pointer and up to S = 13 neighbours in place (S = 14
with weights, two lines); (2) one shared Packed Memory Array (PMA) for vertices with
degree ≤ S + L = 1024, so a list fits in a few 4 KB pages; (3) one B-tree per higher-degree
vertex. Neighbours stay globally sorted across levels. Batch update: sort the batch, merge
per vertex, move a vertex between PMA and B-tree when it crosses the cutoff (§5). PMA lower
density bounds 0.125–0.25, upper 0.75 to (log N − 1)/log N; it uses about twice a packed
array (§6.3, §8).

**Results, with their conditions.** 48 cores of a Xeon 8275CL on one socket (24 cores,
48 threads), 189 GB, Cilk/Tapir clang 9 for Terrace, g++ 7.5 for Ligra and Aspen; all
graphs symmetrized and **randomly relabelled** (§6, Datasets).
- Kernels (Table 7, 48 threads): BFS Terrace 1.2× faster than Ligra on average; PR 1.3×
  faster; CC 1.2× faster; BC 0.8–1.1×. Against Aspen 1.6–3×. SSSP 1.6–1.9× slower than
  Ligra (Table 8); TC up to 2.2× slower except rMAT (Table 9).
- Memory (Table 10): Terrace 1.43 GB on LJ, Ligra 0.34, Aspen 1.18; Twitter 43.78 vs
  9.87 vs 20.85 GB. So Terrace is about 4.2–4.4× uncompressed CSR (Ligra) and up to 2.1×
  Aspen.
- Updates (Table 6): up to 48 M inserts/s; faster than Aspen to 1 M-edge batches on LJ,
  slower at 10 M; deletes slower than Aspen above 1000 edges.
What was counted: kernel time, warm. Left out: compressed baselines (Ligra+ "was slower",
§1, not shown), build time, and a fixed framework: Terrace and Ligra differ in compiler,
runtime and Terrace's VertexSubset "all vertices" flag (§5). BYO later re-ran Terrace in one
framework and found it 1.20× *slower* than CSR on average (BYO Table 5), not faster.

**Limits.** Authors: no compression; batch deletes not optimized; B-tree level weak on
Twitter (52% of edges there, Table 11). Ours: the "faster than Ligra" claim does not
survive a fixed framework (BYO); random relabelling helps no format but removes the locality
a static order would give CSR.

**Takeaways for Everygraph.**
- (c) The cost of in-place updatability is space: about 4× the bytes of uncompressed CSR
  (Table 10). Under a hard memory budget this rules out PMA-style gapped in-place stores
  for the base. Segments that are immutable and dense do not pay this.
- The skew split (small lists inline, large lists separate) is a layout idea for a mutable
  in-memory delta, not for `.eg`.
- (a) says nothing about files. (b) weights: storing them in the PMA level is costly
  (SSSP 1.6–1.9× slower, §6.2); says nothing about columns. Determinism: says nothing;
  PMA layout depends on insertion history.

**Safe claims and do-not-claim.** Safe: "Terrace, an uncompressed updatable container,
uses about 4× the memory of a CSR (Ligra) on LJ and Twitter (Table 10)." Do not claim
Terrace is faster than static CSR; that result depends on its framework and did not hold
in BYO.

**Citation leads.** PCSR/PPCSR (Wheatman and Xu 2018, 2021); SSTGraph (2021); BYO (2024)
for the controlled re-run.

**Decision proposed.** reject as a store design; keep Table 10 as the space price of
in-place updatability.
