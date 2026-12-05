---
title: Arrow interoperability in and out, and the structure as Arrow CSR
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:python, P0, risk:low, size:M, lab-evidence, later
---
**Goal.** Results flow into Polars, pandas, pyarrow and DuckDB without a copy; Arrow tables from those tools are accepted as input; a graph lends its structure as Arrow CSR, inside the budget.

**Context**
- Results are already lent as Arrow C streams (`crates/everygraph-py/src/table.rs`; DESIGN D19). Lab: a hand-written PyCapsule export of about 40 lines on arrow-rs `ffi` was read without a copy by pyarrow, Polars and pandas.
- `__arrow_c_stream__` ignores `requested_schema`. The protocol allows that, but an incompatible request should raise; honouring `string_view` could save Polars a conversion of the identifier column (r12 § 2.3, T15). `pyo3-arrow` implements capsule import and export for PyO3 crates.
- The identifier column is the one column we cannot hand over without decoding (r12 § 2.3).
- Arrow CSR (decided 2026-11-26, `docs/research/sota-review-2026-11.md` S13): `indptr` (`uint64`, n + 1) and `indices`. Zero copy only from `uint32` targets of the raw tier. LadybugDB and Icebug need `uint64` indices (r6 T1), so the bridge copies about 29 GB for Friendster (arithmetic: 3.6 B entries × 8 B). That copy is a holder in the ledger, refused when it does not fit.
- Results reached through an external engine on these arrays are outside D14.

**Design**
- Production practice: the Arrow PyCapsule interface (`__arrow_c_array__`, `__arrow_c_stream__`), used by Polars, DuckDB, pyarrow and narwhals.
- Export: result tables and property columns implement both capsule methods. `requested_schema` is honoured for the casts we can do without a copy or with a counted copy (`string_view` for identifiers); any other request raises `InvalidInput` naming the field.
- Import: any object with the capsule interface is accepted as an edge or node table (`eg.read(table, source=..., target=...)`), streamed by batches into the ingest, never through Python objects.
- `g.to_arrow_csr(indices="uint32"|"uint64")`: zero copy where the stored layout allows it; otherwise the planner's raw tier, materialized as a holder. The plan and the refusal show its bytes.
- Exported buffers keep the underlying mapping alive.
- Recipes in the docs: join a result with the user's labels in Polars; a DuckDB query over result tables.

**Acceptance criteria**
- [ ] Zero-copy tests for pyarrow, Polars and pandas (ArrowDtype) assert buffer-address equality on numeric columns.
- [ ] Tests: a compatible `requested_schema` is honoured; an incompatible one raises with the field's name.
- [ ] A Polars → Everygraph → Polars round trip of an edge table larger than one batch: the Python process's peak (cgroup) stays within the table's Arrow bytes plus the planned holders (test with the ledger's report).
- [ ] `to_arrow_csr` with `uint64` on a compressed graph appears in `explain()` with its bytes; with a budget below them it raises `InsufficientBudget` with the smallest budget (test).
- [ ] A dropped graph object does not free buffers still held by an exported array (test under ASan or Miri where the harness allows).

**Depends on** {{#f5-01-python-core}}, {{#m2-06-parquet-reader}}

**Design reference.** `docs/api-sketch.md` § 7 (no direct column indexing in 0.1; the Polars recipe) and DESIGN D19.
