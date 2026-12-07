---
title: Text and CSV edge-list reader
milestone: M2 · Format and ingest
labels: type:feature, area:ingest, P0, risk:low, size:M, lab-evidence
---
**Why.** Text is still the most common input. The lab parser reaches 0.72 GB/s per thread and 7–10 GB/s at 32 threads from the page cache, with no SIMD and no overflow checks.

**Scope**
- [x] Parallel chunked parsing over `ByteSource` with page-aligned chunks and newline resynchronization
- [x] Delimiter and header detection; comment lines; quoted fields; configurable column selection (source, target, optional weight, timestamp, type, extra columns)
- [x] Typed fields: integer ids with overflow rejection (the prototype silently wraps), hex ids, string ids, floats, timestamps (epoch and ISO 8601)
- [x] Compressed streams: zstd (parallel frames when available), gzip with a clear note that inflate is the bottleneck (0.3–0.6 GB/s, 10–20× slower than parsing) and a suggestion to convert
- [x] Error policy: strict by default with line numbers; optional skip-and-count
- [x] Two-pass capability (the source is re-readable) for bounded-memory builds and the browser
- [x] The malformed-input corpus carries an index of the `file:line` of every bad row, against which the messages of `docs/ux-contract.md` M-6 are checked
- [x] Edge-type column: reading a column beyond source, target, weight and time needs a public option, which has no name yet and needs a preview before it is built (`docs/spec/graph-semantics.md` § 2.6, § 9 item 8). Not built here; moved to {{#m2-06-parquet-reader}}, which carries the same box — moved to {{#f2-43-parquet-arrow-rest}} (audit of 2026-12-07)

**Acceptance**
- ≥ 5 GB/s parse rate at 16 threads on plain text from page cache on the lab machine. Met in the official run of 2026-11-25 (`bench/results/text-reader/20261125T205427Z-21498df39590.jsonl`, `bench/specs/text-reader.toml`, idle, medians of three): lj 7.31 GB/s, orkut 8.22 GB/s at 16 threads
- Malformed-input corpus handled without panics; every rejected line is counted and reported
- Identical output for plain, zstd and gzip variants of the same file

**Pointers.** `79446ebc88b2:lab/b1-core/crates/glab-core/src/ingest.rs`.
