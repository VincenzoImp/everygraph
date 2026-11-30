---
id: kuiper-2024-aggregation
title: Robust External Hash Aggregation in the Solid State Age
authors: Laurens Kuiper, Peter Boncz, Hannes Mühleisen
year: 2024
venue: ICDE 2024
doi: 10.1109/ICDE60146.2024.00288
fulltext: https://hannes.muehleisen.org/publications/icde2024-out-of-core-kuiper-boncz-muehleisen.pdf
local: /home/tux/graphlab/papers/io-memory/2024-kuiper-external-aggregation.pdf sha256:f161e39bea978d31ac44f990e3d59d59b748acd14ea9cc115cb59c574af51dc3
code: https://github.com/duckdb/duckdb (MIT)
record: S2:3cc2947f8d853efa7b47b8f3827d6b22988846f1
read: partial
read_parts: [abstract, § I, Fig. 1, evaluation text around Fig. 5 and Tables II–III; the earlier review (sota-io-memory.md) read it in full]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [duckdb-2026]
---
**Problem and contract.** Hash aggregation whose intermediates may exceed memory. Goal:
"robust performance that avoids a 'performance cliff' when memory runs out" (abstract).

**How it works.** Two techniques (abstract and § I): (1) one memory manager for
temporary and persistent data, so intermediates use all memory available and spill only
what does not fit; (2) a page layout "optimized for main memory performance" that can
still be spilled to disk without (de)serialization. Integrated into DuckDB's parallel
hash aggregation (thread-local tables, radix partitions; code in `duckdb-2026`).

**Results, with their conditions.** TPC-H-derived groupings at scale factors 1–128,
32 GB memory, 600 s timeout (their machine). For SF 2–32 all four systems are close; at
SF 128 HyPer switches to its external aggregation, which uses "less than 2 GB out of the
available 32 GB", and "can barely finish some queries"; Umbra aborts (no external
aggregation then); DuckDB and ClickHouse finish all. Fig. 5: HyPer's switch for grouping 3
at SF 64 "results in a significant performance cliff"; DuckDB's curve is smooth (log–log
axes, read from the figure).

**Limits.** Aggregation only; one machine class; no determinism concern.

**Takeaways for Everygraph.**
- The cliff comes from switching to an external algorithm that ignores the memory it was
  given. Our streamed regime has the same shape: at a budget just below the in-RAM need it
  reads every byte of every pass (synthesis § 2). Where: #45, #46. Test: E-R2.
- Leiden's sequential aggregation (#60) already holds buckets in RAM while the
  accountant allows and spills the rest: keep that property in production.

**Safe claims and do-not-claim.**
- Safe: in this evaluation, DuckDB's unified memory management degraded gradually where
  HyPer's switch to an external algorithm made a cliff.
- Do not claim: that DuckDB is faster than HyPer or Umbra in memory (it is not, in their
  tables); that the result transfers to graph kernels.

**Citation leads.** HyPer's external aggregation; Umbra (Neumann'20); Graefe's sort and
hash duality; Kuiper'25 (hash join); ELSAR (earlier review).

**Decision proposed.** adopt the principle (spill only the overflow), as part of § 2.
