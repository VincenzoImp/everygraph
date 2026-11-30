---
id: arrow-2026-format
title: Apache Arrow columnar format, C data interface, IPC and the experimental sparse tensor (CSR)
authors: Apache Arrow project
year: 2026
venue: specification (arrow.apache.org/docs/format; github.com/apache/arrow/format)
record: none (specification)
fulltext: https://arrow.apache.org/docs/format/Columnar.html ; https://arrow.apache.org/docs/format/CDataInterface.html ; https://github.com/apache/arrow/blob/main/format/SparseTensor.fbs
local: none (web pages; SparseTensor.fbs read through the GitHub API at commit 926885f1b1ede73badd24c2e6f63c9429441e99a, 2026-09-10)
read: secondary
read_parts: [format/SparseTensor.fbs lines 26-110; Columnar.html list and large-list layouts, buffer alignment; CDataInterface.html buffer and release rules; IPC body compression; earlier docs read in sota-ingest-query.md § 2.4 and C4]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** A language-independent in-memory layout for columns, shared
between processes and libraries without copying (C data interface, PyCapsule), and an IPC
file format that can be memory-mapped.

**How it works (the parts that matter for a CSR).**
- There is no "graph" or "CSR" array type in the columnar format. A CSR is expressed in
  three ways: (a) two plain arrays, `indptr` and `indices` (what Icebug and m6-03 use);
  (b) a `LargeList<UInt32>`: its offsets buffer is `int64` (n + 1 values) and its child
  values are the targets, so one Arrow array is a CSR; `List` has `int32` offsets and caps
  the entries at 2^31 − 1; (c) the IPC `SparseTensor` with `SparseMatrixIndexCSX`
  (`indptrBuffer`, `indicesBuffer`, typed integers), marked "EXPERIMENTAL" in
  `SparseTensor.fbs:26` and not used by the graph tools read in this review.
- Buffers should be aligned to 8 bytes and 64 is recommended; the C data interface lets the
  producer own the memory until it calls `release`.
- IPC can compress each body buffer with LZ4 frame or zstd. A compressed IPC file must be
  decoded; only an uncompressed IPC file maps zero-copy.

**Results, with their conditions.** A specification; no performance numbers.

**Limits.** `List` offsets are signed 32-bit; `LargeList` is needed past 2^31 entries.
Nullable arrays carry a validity bitmap that a CSR consumer must check is absent (or all
valid). Chunked arrays (several buffers) are common in pyarrow and Polars output.

**Takeaways for Everygraph** (what zero-copy needs, against our `Csr<'a>` source,
`crates/everygraph-kernels/src/edge_map/source.rs:258-290`, which borrows `&[u64]` offsets
and `&[u32]` targets):
- True zero-copy: one chunk; `uint32` targets (or `int32` targets, reinterpreted after the
  range check proves them non-negative and below n); `int64`/`uint64` offsets (reinterpreted
  after the monotonicity check, which also proves them non-negative); no nulls; buffers at
  least 4-byte aligned for `u32` and 8-byte for `u64`, checked, not assumed.
- A narrowing or widening copy otherwise: `uint64` targets (Icebug, GraphAr, PyG/DGL
  `int64`), `int32` offsets (`List`, SciPy with `int32` `indptr`), several chunks.
- A decode otherwise: compressed IPC, Parquet, any encoded format.
- Every route needs our checks in one parallel pass: offsets, ranges, and, for
  `graph-semantics.md`'s pairs, strictly increasing lists; symmetry for undirected input.
- `LargeList<UInt32>` is the natural single-array export of our raw tier (m6-03): it is
  exactly our `(u64 offsets, u32 targets)` up to the sign of the offsets.

**Safe claims and do-not-claim.** Citable: Arrow has no graph or CSR array type;
a CSR maps to two plain arrays, to `LargeList<UInt32>` (int64 offsets), or to the IPC
`SparseTensor` CSX, which `SparseTensor.fbs:26` marks experimental. `List` offsets are int32,
so they cap a list array at 2^31 − 1 entries. Only an uncompressed IPC file maps zero-copy.
Do not claim: that Arrow "supports CSR" as a stable type, or any speed figure (the spec has
none).

**Citation leads.** Lance and Vortex (queue, bundle I) for encoded columnar
layouts; nanoarrow and the PyCapsule interface docs for the import path. No scholarly record.

**Decision proposed.** adopt (as the m6-03 import/export rules above); reject the
experimental `SparseTensor` CSR (no consumer).
