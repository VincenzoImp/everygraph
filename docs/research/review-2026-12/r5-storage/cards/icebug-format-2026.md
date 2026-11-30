---
id: icebug-format-2026
title: Icebug format — icebug-disk (Parquet CSR) and icebug-memory (Arrow CSR), with converters
authors: Ladybug Memory
year: 2026
venue: software and format description (GitHub)
record: none (software)
fulltext: https://github.com/Ladybug-Memory/icebug-format
local: /home/tux/graphlab/scratch/competitors/icebug-format; README copy in /home/tux/graphlab/sota-2026-11-26/papers/ingest-query/icebug/format-README.md
code: https://github.com/Ladybug-Memory/icebug-format @ be7ca65f5e12e84a0036fc5451f65fcb5599ed4d, 2026-08-22 (MIT)
read: code
read_parts: [README.md (format v1), icebug_format/_convert_datafusion.py:1-250 and 290-450, icebug_format/_convert_pyarrow.py:130-160 and 300-310, icebug_format/convert_parquet.py:210-220, icebug_format/cli.py:40-50, tests/test_memory.py]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** An interchange layout for property graphs as CSR, so that a
graph database (LadybugDB, the only reader today) can mount a graph without importing it.
Two forms: icebug-disk (Parquet files) and icebug-memory (Arrow tables). Both are directed;
an undirected graph is stored as two directed edges.

**How it works.** For each relationship table: `indices_<name>.parquet` with one row per
edge (column `target`, then edge properties), sorted by source; `indptr_<name>.parquet`
with N + 1 row pointers (column `ptr`); `nodes_<name>.parquet` with the node table;
`schema.cypher` to mount it (README "Output structure"). Each Parquet file carries
`icebug_disk_version` in its footer metadata. Writer choices (code):
- `target` and `ptr` are `uint64` (`_convert_pyarrow.py:139`, `tests/test_memory.py:39-50`).
- Compression is zstd (`cli.py:48`, `convert_parquet.py:213`); `target` and node keys are
  written with PLAIN encoding because "a dictionary of N distinct values costs roughly 2x
  the plain data" (`_convert_datafusion.py:180-186`); other columns keep dictionary
  encoding.
- Row groups of about 1 Mi rows (`_convert_datafusion.py:44-47`, `:205-209`).
- Node ids are dense positions after sorting the node table by primary key, or the input
  row order with `input_sorted` (`_convert_datafusion.py:292-307`, `:338-339`).
- Three converter back ends: pure pyarrow in RAM, DuckDB with external sort, DataFusion
  with spilling sorts under a memory limit (README table).

**Results, with their conditions.** The repository has benchmark scripts (`bench/`) but no
result tables were read. No sizes or rates are claimed in the README.

**Limits.** Edges are sorted by (source, target) but not deduplicated in the code read
(no `DISTINCT` or `unique` on the edge path); duplicates and self-loops pass through.
`uint64` targets with PLAIN encoding leave all compression to zstd on 1 MiB pages. Our
count (below) shows what that costs.

**Size of the icebug-disk `target` column, counted here** (sizes only, so machine load does
not matter; script `parquet_count.py` and `zcount.sh` in
`/home/tux/graphlab/scratch/r5-storage-work/`, input id order, the lab CSRs; each 1 MiB page
of PLAIN `u64` compressed alone with the zstd CLI): see the synthesis § "Interop sizes",
which lists roadnet-ca, web-google and lj against codec 0.

**Takeaways for Everygraph.**
- *Export (m6-05):* writing icebug-disk is two Parquet columns and a Cypher schema. It is
  the cheapest route by which LadybugDB can query a graph we built (S13, ADR 0021). It is
  pure Rust with the `parquet` crate if zstd comes from a pure-Rust encoder or is left off.
  Cost: 8 B per entry before compression. Test: export lj, mount it in LadybugDB, run a
  2-hop count, compare with ours.
- *Import:* reading icebug-disk is a Parquet decode (zstd + PLAIN `u64` → `u32`), never
  zero-copy. It is an ingest from an already sorted CSR: no sort, no id map; the encoder is
  the remaining cost.
- *Not a storage format for us:* 64 bits per entry plain, page-granular random access.

**Safe claims and do-not-claim.** Citable from the code (commit be7ca65): icebug-disk
stores `target` and `ptr` as uint64 Parquet columns, PLAIN-encoded and zstd-compressed, in
row groups of about 1 Mi rows; the edge path does not deduplicate. Do not claim: any
format-level size or speed from the project (none claimed); our own size counts are in the
synthesis and must be cited there.

**Citation leads.** The `bench/` scripts of the repository (no result
tables read); LadybugDB (carded as ladybug-2026).

**Decision proposed.** experiment (export to icebug-disk as the bridge to LadybugDB, inside
m6-05 or m9-03); reject as an internal format.
