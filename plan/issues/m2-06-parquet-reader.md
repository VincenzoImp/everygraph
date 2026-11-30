---
title: Parquet and Arrow readers for edges and node tables
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:medium, size:M
---
**Why.** Parquet is how large tabular data actually arrives (DuckDB, Spark and data-lake exports), it avoids the gzip bottleneck, and dictionary-encoded id columns can make id mapping cheaper. Not tested in the lab.

**Scope**
- [ ] Read edge tables through `arrow-rs`/`parquet` with row-group parallelism and column projection
- [ ] Accept Arrow record batches directly (the Python path: Polars/pandas/DuckDB hand over batches zero-copy)
- [ ] Node tables: an optional table of node ids with property columns, including isolates
- [ ] Use dictionary pages to map each distinct key once ({{#m2-07-id-mapping}})
- [ ] Multi-file datasets (globs, hive-style directories)
- [ ] Keep `arrow`/`parquet` out of `everygraph-core`; check their wasm32 story for the browser tier and record it
- [ ] Hostile input and declared sizes (`docs/research/README.md` T6; `docs/research/sota-testing.md` challenge 10; r7 T6, `docs/research/review-2026-12/r7-trust/synthesis.md`): a Parquet page header declares its uncompressed size, and a reader that allocates from it before the bytes are read is MemLock's "allocation without checking" class. No allocation from a size the file declares before the bytes that justify it are read and counted against the budget; stream past a cap. A fuzz target for the wrapper ({{#m2-30-fuzz-ci}}) before relying on `arrow-rs`. `arrow-rs` has no fuzz targets and open hostile-input bugs (issues #10921, #12495; r7 § 4.1, T6), so the wrapper bounds by itself: footer length ≤ file length and ≤ a cap; every chunk range inside the file; page sizes and row counts checked against the budget before decoding; a work bound; `catch_unwind` turned into an input error; a validation pass over offsets, lengths and dictionary indices before any value is used
- [ ] Edge-type column: reading a column beyond source, target, weight and time needs a public option, which has no name yet and needs a preview before it is built (`docs/spec/graph-semantics.md` § 2.6, § 9 item 8)

**Acceptance**
- Friendster as Parquet (integer ids) → `.eg`, compared like for like with the same graph from plain text and with DuckDB reading the same Parquet file (exploratory, interleaved); a gap is recorded with its cause
- Round-trip of all supported column types into property columns: columns round-trip from Parquet input to Arrow output with identical values, identical up to `docs/spec/eg-container.md` § 1 (canonical NaN, no −0.0) (moved from {{#m2-10-property-columns}})
- A file whose page headers declare sizes far above its length is refused with `InvalidInput`, with the counting allocator showing no allocation of the declared size

**Depends on** {{#m2-08-csr-build}}, {{#m2-10-property-columns}}, {{#f0-07-ingest-ids}}
