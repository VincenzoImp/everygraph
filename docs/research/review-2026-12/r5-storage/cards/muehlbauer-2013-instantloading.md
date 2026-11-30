---
id: muehlbauer-2013-instantloading
title: "Instant Loading for Main Memory Databases"
authors: Tobias Mühlbauer, Wolf Rödiger, Robert Seilbeck, Angelika Reiser, Alfons Kemper, Thomas Neumann
year: 2013
venue: PVLDB 6(14), pp. 1702–1713
doi: 10.14778/2556549.2556555
record: crossref:10.14778/2556549.2556555
fulltext: https://www.vldb.org/pvldb/vol6/p1702-muehlbauer.pdf
local: /home/tux/graphlab/papers/ingest-query/2013-muehlbauer-instantloading.pdf sha256:a6afe57301174545961f8af38110c682aaa59a8c19e362d0a24792beec160a8c
code: none public (HyPer)
read: full
read_parts: [§1–7, Table 1–2, Figs. 1–14]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [langdale-2019-simdjson, ge-2019-speculativecsv, stehle-2020-parparaw, ellmann-2026-csveee]
---
**Problem and contract.** Bulk-load CSV into the HyPer main-memory database at "wire speed":
parse, deserialise and validate typed fields, insert into row or column storage, and build
primary indexes, all task-parallel (§3). Schema given; single-byte special characters (plus
`\r\n`). On error an exception is raised; in offline mode the database may stay partly loaded
(§4). No line numbers are mentioned.

**How it works.** Input is cut into fixed-size chunks; tasks (Intel TBB) parse and deserialise
their chunk into partition buffers that already have the target layout, and build per-buffer
indexes; buffers are then merged into partitions (insert, copy or chunk-reference merge) and
indexes are merged (hash table with chaining, ART) (§3.1–3.6). Chunk borders: in "fast mode" a
task starts at the first unescaped record delimiter and reads past its end ("widows and
orphans"); this is wrong if record delimiters may appear unescaped inside quotes. "Safe mode"
splits by one sequential scan that tracks quotes (§3.3). Parsing uses SSE 4.2 `pcmpistri`
EQUAL ANY to find the next special character 16 bytes at a time, or 64 bytes as four masks;
integer deserialisation validates digits with `pcmpestri` RANGES for fields longer than 3 bytes
and falls back to scalar code below (§3.4). Best chunk size: 0.25–1.0 × L3 / hardware threads
(256 KB–1 MB on their CPU) (§3.3, Fig. 13).

**Results, with their conditions.** Intel i7-3770 (Ivy Bridge), 4 cores / 8 threads, 3.4 GHz,
8 MB L3, 32 GB DDR3-1600; source is ramfs (in memory) to emulate a fast network; file-system
caches flushed before each run (§5).
- Parse + deserialise only, TPC-H SF10 (~10 GB) into heap buffers: > 1.6 GB/s at 8 threads with
  SSE versus ~1.0 GB/s without SSE (Fig. 9). Branch misses 194 → 89 per kB.
- End to end, TPC-H SF10 into an unpartitioned column store with copy merge: 6.9 s (Fig. 12),
  about 1.45 GB/s (our arithmetic). Saturates an HDD (160 MB/s) and an SSD (500 MB/s) with
  `madvise` prefetch; reaches ~10% of in-memory wire speed (Fig. 11).
- Safe mode is 10% slower than fast mode at 8 threads (§3.3).
- perf of lineitem load: 37% of cycles find delimiters, 11.2% numerics, 9.1% dates, 6.5%
  integers (§5.5).
- Linear scale-up SF10 → SF100 on an 8-core Xeon X7560 (Table 2).
What is counted: Fig. 9 is parse + typed deserialisation; Fig. 12 adds storage and indexes.
Determinism: not discussed. Buffers are reused per thread and merged by chunk reference, so row
order in storage can depend on scheduling (our inference, not stated).

**Limits.** Fast mode is incorrect for quoted record delimiters; ParPaRaw reports that the
authors' code "could not handle the yelp dataset due to its incomplete handling of quoted strings
in parallel loads" (stehle-2020-parparaw §5.2). SSE 4.2 string instructions are slow on later
CPUs and absent on ARM and wasm. 2013 hardware. Overflow handling of integer fields is not
described.

**Takeaways for Everygraph.**
1. Our reader already follows the "fast mode" design and makes it correct by contract: records
   cannot span lines (crates/everygraph-ingest/src/text/mod.rs:31-37). Keep that contract.
2. Chunk size rule (0.25–1 × L3 per thread) gives 0.5–2 MiB on the 7950X (64 MB L3 in two
   32 MB CCDs, 32 threads; our arithmetic, a 2013 rule of thumb) versus our 4 MiB. Cheapest test: interleaved A/B of 1, 2,
   4 MiB chunks at 16 threads on orkut text (exploratory).
3. The cycle split (37% delimiter search vs ~25% typed conversion) supports doing the delimiter
   scan with SIMD before tuning numbers; for edge lists, with two integer fields per short line,
   the ratio is unmeasured. Measure our split with `perf` before choosing.
4. Do not copy `pcmpistri`; use byte-compare masks (portable to NEON and wasm simd128).

**Safe claims and do-not-claim.** Safe: "Instant Loading parsed and deserialised TPC-H CSV at
over 1.6 GB/s on a 4-core i7-3770 with 8 threads from ramfs (Fig. 9)". Do not claim it handles
quoted newlines in parallel, or that 1.6 GB/s includes storage and indexing.

**Citation leads.** Dziedzic et al. 2016 data-loading analysis (medium). Leis et al., ART (ICDE
2013; low). Alagiannis et al., NoDB (low). Kemper & Neumann, HyPer (low).

**Decision proposed.** monitor — historical baseline; its fast-mode boundary rule is what we
already use under a line-only contract.
