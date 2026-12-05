---
title: Parquet and Arrow readers for edges and node tables
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:M
---
**Why.** Parquet is how large tabular data actually arrives (DuckDB, Spark and data-lake exports), it avoids the gzip bottleneck, and dictionary-encoded id columns can make id mapping cheaper. Not tested in the lab.

**Scope**
- [ ] Read edge tables through `arrow-rs`/`parquet` with row-group parallelism and column projection
- [ ] Accept Arrow record batches directly (the Python path: Polars/pandas/DuckDB hand over batches zero-copy)
- [ ] Node tables: an optional table of node ids with property columns, including isolates
- [ ] Use dictionary pages to map each distinct key once ({{#m2-07-id-mapping}})
- [ ] Multi-file datasets (globs, hive-style directories)
- [x] Keep `arrow`/`parquet` out of `everygraph-core`; check their wasm32 story for the browser tier and record it. `everygraph-ingest` with `parquet` (no feature: no codec, no Arrow) and `snap` builds for `wasm32-unknown-unknown` (`cargo build -p everygraph-ingest --target wasm32-unknown-unknown`, the CI `wasm` job); no C is involved, because zstd pages go through `ruzstd`, not `parquet`'s `zstd` feature (which links the C library)
- [x] Hostile input and declared sizes (`docs/research/README.md` T6; `docs/research/sota-testing.md` challenge 10; r7 T6, `docs/research/review-2026-12/r7-trust/synthesis.md`): a Parquet page header declares its uncompressed size, and a reader that allocates from it before the bytes are read is MemLock's "allocation without checking" class. No allocation from a size the file declares before the bytes that justify it are read and counted against the budget; stream past a cap. A fuzz target for the wrapper ({{#m2-30-fuzz-ci}}) before relying on `arrow-rs`. `arrow-rs` has no fuzz targets and open hostile-input bugs (issues #10921, #12495; r7 § 4.1, T6), so the wrapper bounds by itself: footer length ≤ file length and ≤ a cap; every chunk range inside the file; page sizes and row counts checked against the budget before decoding; a work bound; `catch_unwind` turned into an input error; a validation pass over offsets, lengths and dictionary indices before any value is used
- [ ] Edge-type column: reading a column beyond source, target, weight and time needs a public option, which has no name yet and needs a preview before it is built (`docs/spec/graph-semantics.md` § 2.6, § 9 item 8)

**Acceptance**
- Friendster as Parquet (integer ids) → `.eg`, compared like for like with the same graph from plain text and with DuckDB reading the same Parquet file (exploratory, interleaved); a gap is recorded with its cause
- Round-trip of all supported column types into property columns: columns round-trip from Parquet input to Arrow output with identical values, identical up to `docs/spec/eg-container.md` § 1 (canonical NaN, no −0.0) (moved from {{#m2-10-property-columns}})
- A file whose page headers declare sizes far above its length is refused with `InvalidInput`, with the counting allocator showing no allocation of the declared size

**Depends on** {{#m2-08-csr-build}}, {{#m2-10-property-columns}}, {{#f0-07-ingest-ids}}

**Left after the first slice (the reader, `everygraph_ingest::parquet`).** The first pull request built the bounded reader: the footer and page headers parsed by the module itself, every declared size checked against the file, the codec and the budget before anything is allocated, row groups in parallel within the budget, column projection, `parquet`'s value decoders behind `catch_unwind`, the fuzz target `parquet`, fault injection over every read. Its work is at most 32,768 values or copied bytes per byte of a page, and a refusal by the budget names a budget that reads the file. What is left:
- [ ] The build reads Parquet: `build::keys`/`build::lists` and `native::Job` take a `text::TextReader` today. Make their input a trait over blocks of `text::Batch` rows (blocks = row groups for Parquet, with `ParquetReader::row_group_memory` as a block's memory), then the command line and `eg.read` open `.parquet`. This touches the build's row pass and the job (sequenced after {{#f1-21-stopped-read-leaves-nothing}} and {{#f1-28-reservations-against-counting-allocator}}). Then the Friendster acceptance and the DuckDB comparison
- [ ] Arrow record batches directly (the Python path)
- [ ] Node tables
- [ ] Dictionary pages to map each distinct key once ({{#m2-07-id-mapping}})
- [ ] Multi-file datasets
- [ ] Typed property columns: the type and extra columns are read as bytes, and other column types are refused; the round-trip acceptance needs them typed ({{#m2-10-property-columns}})
- [ ] The reader's gap to DuckDB: on LiveJournal as Parquet (34.7 M rows, two `INT64` columns, written by DuckDB, zstd and Snappy), the reader took 2.5–4× DuckDB's time to decode both columns (DuckDB `SELECT count(*), sum(src), sum(dst)`), and about as long as pyarrow's `read_table` (exploratory, interleaved, 8 threads, load average 55–60; first pull request of this issue). The three gave the same sums. Likely causes, to measure: the conversion row by row through `Cell` after `parquet`'s record reader, steps cut at every page end of every column, and each page header parsed three times (the walk at open, the page cursor, the page stream), the last two read again from the source. Profile and close it before the build reads Parquet at scale
- [ ] Row groups read in parallel are admitted on `ParquetReader::row_group_memory`, which bounds plain strings but not strings from a dictionary or in `DELTA_BYTE_ARRAY`: a row group that then needs more is read again alone. If the build shows such rereads, bound a dictionary's strings at open (its longest value, from its page)
- [ ] LZ4 (`LZ4_RAW`) and Brotli pages are refused; add them if a production writer's default needs them (DuckDB, Spark, pyarrow and Polars default to Snappy or zstd)

Review of PR #643, not fixed by its follow-up: each page header is parsed three times (part of the gap to DuckDB above).
