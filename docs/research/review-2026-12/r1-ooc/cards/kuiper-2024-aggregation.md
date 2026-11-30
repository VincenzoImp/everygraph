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
read: full
read_parts: [the whole paper: §§ I–IX, Tables I–III, Figs. 1–6 (plot values only where the text states them); reference list skimmed]
retrieved: 2026-11-30 (full read in checkpoint 2)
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
axes, read from the figure). The text quantifies it: at HyPer's switch, time grows "more
than 10x, despite the data size growing by only 2x"; DuckDB and ClickHouse show a "bump"
of about 3× (§ VIII). Machine: AWS c6id.4xlarge, 8 cores (16 threads), 32 GB, 1 TB local
NVMe, DuckDB 0.9.2 (§ VI, § VIII).

**Eviction order is workload-dependent (§ VII, Fig. 4).** Thin grouping 4 at SF 128,
repeated 10 times. One connection, 4 threads, 3.5 GB: Mixed (one LRU queue for every page,
DuckDB's default then) 69.8 s, TemporaryFirst 72.1 s, PersistentFirst 66.8 s. Four
connections, 16 threads, 14 GB: Mixed 216.4 s, TemporaryFirst **135.9 s**, PersistentFirst
293.5 s, "the opposite order". With PersistentFirst, the scan's persistent pages are evicted,
every read goes to storage, temporary data clogs memory, and the run thrashes. The authors
keep Mixed as "a decent compromise" and say more research on eviction policies is needed.

Other details: 256 KiB pages for persistent and temporary data, so one can reuse the other;
the operator never writes partitions itself, the buffer manager evicts pages (§ V,
"RAM-oblivious" phase 1); over-partitioning keeps phase 2 within memory; the page layout
recomputes pointers lazily after a reload instead of serializing (§ IV). Allocating 256 MiB
when memory is full costs 0.9 ms because 1,024 pages must be evicted (§ VII).

**Limits.** Aggregation only; one machine class; no determinism concern. The authors name
the open problem that matters to us: several memory-hungry operators at once need
coordination, which this paper does not do (§ IX).

**Takeaways for Everygraph.**
- The cliff comes from switching to an external algorithm that ignores the memory it was
  given. Our streamed regime has the same shape: at a budget just below the in-RAM need it
  reads every byte of every pass (synthesis § 2). Where: #45, #46. Test: E-R2.
- Leiden's sequential aggregation (#60) already holds buckets in RAM while the
  accountant allows and spills the rest: keep that property in production.
- **No fixed eviction order between clean and dirty data is safe.** Evicting clean
  (re-readable) pages first was best with one query and worst with four (§ VII). For our
  plan-time split (synthesis § 3), the eviction order should come from the cost model
  (bytes to re-read against bytes to write, per phase), not from a fixed rule. Test: the
  Leiden split experiment of synthesis § 3.

**Safe claims and do-not-claim.**
- Safe: in this evaluation, DuckDB's unified memory management degraded gradually where
  HyPer's switch to an external algorithm made a cliff.
- Safe: in § VII, evicting persistent pages first was fastest with one connection and
  slowest with four.
- Do not claim: that DuckDB is faster than HyPer or Umbra in memory (it is not, in their
  tables); that the result transfers to graph kernels; that DuckDB evicts persistent
  pages before temporary ones in this paper (its policy here is one mixed LRU queue).

**Citation leads.** HyPer's external aggregation; Umbra (Neumann'20); Graefe's sort and
hash duality; Kuiper'25 (hash join); ELSAR (earlier review).

**Decision proposed.** adopt the principle (spill only the overflow), as part of § 2.
