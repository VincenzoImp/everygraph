---
title: Arrow batches, node tables and typed columns reach the build from Parquet and Python
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:medium, size:M
---
**Goal.** Tabular input arrives in the forms production tools write: Arrow record batches from Python, node tables, typed property columns, dictionary-encoded keys, multi-file datasets, and the page codecs their writers use. Split out of {{#m2-06-parquet-reader}} on 2026-12-06; that issue keeps the build's Parquet path and the gap to DuckDB.

**Context.** The bounded Parquet reader (`everygraph_ingest::parquet`, PR #643) reads edge tables with row groups in parallel and column projection. The type and extra columns are read as bytes, other column types are refused, and LZ4 (`LZ4_RAW`) and Brotli pages are refused. Polars, pandas and DuckDB hand over Arrow batches with no copy.

**Acceptance criteria**
- [ ] Arrow record batches are accepted directly (the Python path)
- [ ] Node tables: an optional table of node ids with property columns, including isolates
- [ ] Dictionary pages map each distinct key once ({{#m2-07-id-mapping}})
- [ ] Multi-file datasets (globs, hive-style directories)
- [ ] Typed property columns: every supported column type round-trips from Parquet input to Arrow output with identical values, identical up to `docs/spec/eg-container.md` § 1 (canonical NaN, no −0.0) (moved from {{#m2-10-property-columns}})
- [ ] Edge-type column: reading a column beyond source, target, weight and time needs a public option, which has no name yet and needs a preview before it is built (`docs/spec/graph-semantics.md` § 2.6, § 9 item 8)
- [ ] LZ4 (`LZ4_RAW`) and Brotli pages are read, if a production writer's default needs them (DuckDB, Spark, pyarrow and Polars default to Snappy or zstd); otherwise the refusal stays and its reason is recorded
- [ ] Cold edge columns: the build stores every undeclared edge column once, in the `edges` scope, in input order; the out-adjacency and the in-adjacency carry the edge id as a per-event column (`docs/spec/eg-columns.md` § 6, ADR 0028); a test reads a cold value from either direction (from m2-10 and m2-11)

**Depends on** {{#m2-06-parquet-reader}}, {{#m2-10-property-columns}}
