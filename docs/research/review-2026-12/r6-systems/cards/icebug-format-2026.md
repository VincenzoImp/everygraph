---
id: icebug-format-2026
title: icebug-format (icebug-disk and icebug-memory)
authors: Ladybug-Memory
year: 2026
venue: software and format description
code: https://github.com/Ladybug-Memory/icebug-format @ be7ca65f5e12e84a0036fc5451f65fcb5599ed4d (2026-08-22, MIT)
read: code
read_parts: [README.md (full), bench/benchmark_ldbc.py:1-40, file list; LadybugDB docs/icebug-disk.md (full)]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: []
cited_by: [ladybugdb-2026, icebug-2026]
---
**Problem and contract.** A graph interchange format: CSR as plain Parquet files
(icebug-disk) or Arrow tables (icebug-memory). Always directed; reverse edges are added
on request, all or nothing per conversion (README "Caveats"). Each Parquet file has
`icebug_disk_version = v1` in its metadata.

**How it works.** Per node table `nodes_<name>.parquet`; per rel table
`indices_<name>.parquet` (column `target` plus edge properties, sorted by source) and
`indptr_<name>.parquet` (N + 1 row pointers); a `schema.cypher` that mounts the files in
LadybugDB. Three converters: pyarrow in memory (fastest, RSS grows with edges), DuckDB
with external sort under `--memory-limit`, DataFusion streaming (lowest RSS, README).

**Results.** A benchmark script measures conversion RSS and time on LDBC graphs
(bench/benchmark_ldbc.py); no results are committed.

**Limits.** Plain Parquet: no codec choice for adjacency beyond Parquet's own encodings,
no random access within a row group, no checksums of our kind. "ladybugdb is the only
known implementation today" (README).

**Takeaways for Everygraph.**
1. An `export --format icebug-disk` is cheap (Parquet through arrow-rs, already an
   optional dependency) and makes our graphs mountable in LadybugDB and loadable in
   Icebug and Polars. Where: m6-03 or m6-05. Cost: about one day (estimate). Test: mount
   the export of lj in LadybugDB 0.23.1 and compare 1-hop answers with ours.
2. Not a computing format for us: Parquet decoding per scan, no budgeted access path.

**Safe claims and do-not-claim.** Safe: "icebug-disk is CSR as plain Parquet files (README)". Do not claim: that it is a standard beyond LadybugDB (its README says LadybugDB is the only implementation).

**Citation leads.** Apache GraphAr (r5 owns it); the blog post on graph archiving with GraphAr linked from the README.

**Decision proposed.** adopt as an export target (small); reject as a storage format.
