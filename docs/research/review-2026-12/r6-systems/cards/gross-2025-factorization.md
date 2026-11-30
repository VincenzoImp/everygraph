---
id: gross-2025-factorization
title: Adaptive Factorization Using Linear-Chained Hash Tables
authors: Paul Groß, Daniël ten Wolde, Peter Boncz
year: 2025
venue: CIDR 2025
fulltext: https://vldb.org/cidrdb/papers/2025/p21-gro.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/factorization-cidr25.pdf sha256:ca3f23154365a844b486ad7da9d1ce5e62db828f10564effb75fb410d327792d
record: OpenAlex W7162909202 (CWI repository record, no DOI)
read: full
read_parts: [§1-5, Figs. 1-9, Table 1]
retrieved: 2026-11-30
area: r6-systems
cites: [feng-2023-kuzu, tenwolde-2023-duckpgq]
cited_by: []
---
**Problem and contract.** Factorized aggregation and worst-case-optimal joins in DuckDB,
used only when they pay, decided at run time without base-table statistics (§1).

**How it works.**
- Linear-Chained hash table (§2, Fig. 1): linear probing between different keys,
  chains only for duplicates of one key; a 15-bit salt and a collision bit in the
  pointer's top 16 bits. Adopted in DuckDB 1.1.0.
- A probe can emit a chain pointer instead of expanding (a d-representation). For
  SUM and COUNT over the probe side, multiply by chain length; partial aggregates are
  cached per chain (Fig. 4).
- Triangle as WCOJ: two lookups return two chain pointers; intersect the lists (Fig. 6).
- Run-time choice (§3): AMS and HLL sketches built from the hashes already computed during
  the hash-join build, plus average chain lengths, feed a heuristic or a small model that
  picks binary join or WCOJ before the probe starts. Sketch overhead 0.35% on average.

**Results, with their conditions.** TPC-H: the new table is faster at every scale factor
with the salt (Fig. 2). Microbenchmark, 500K × 1M rows: factorized aggregation 1.25×,
with caching 17.58× (Fig. 5). Triangle joins on web-BerkStan (685K nodes, 7.6M edges),
40 threads Xeon Gold 5115: DuckDB WCOJ slightly ahead of Kùzu 0.4.2's WCOJ, which needed
hints to pick it; Umbra's binary join fastest overall (Fig. 9). WCOJ speedups range from
0.23× to 14.91× across relations (Fig. 8), so choosing matters.

**Limits.** Only cyclic triangle shapes are adaptive; parts of the WCOJ are not parallel;
the model is trained on their workloads. Whether the factorized operators are in a DuckDB
release is not stated (only the hash table is).

**Takeaways for Everygraph.**
- A cheap sketch built during a pass that runs anyway, used to choose the strategy before
  the next pass: the same shape as the owner's "cost model that chooses the fraction"
  (emphasis 1). For us: degree statistics and list-size histograms gathered at ingest
  could pick residency per list class at run time. Where: r1/r11 planner. Cost: small.
  Test: none here; r11 owns the design.
- For m9-03, DuckDB now has the hash table that factorized plans need, but not yet a
  general factorized planner. No change.

**Safe claims and do-not-claim.** Safe: "DuckDB 1.1.0 adopted a linear-chained join hash
table; factorized aggregation and WCOJ are chosen at run time from build-side sketches
(Groß et al. CIDR 2025)". Do not claim that DuckDB releases ship WCOJ by default.

**Citation leads.** 3D hash join (Birler et al.); "Saving Private Hash Join" (VLDB 2025);
Umbra's lookup and expand split (Birler, Kemper, Neumann).

**Decision proposed.** monitor; pass the sketch-then-choose pattern to r11.
