---
id: arrow-pycapsule-2026
title: "The Arrow PyCapsule Interface, and the libraries built on it (pyo3-arrow/arro3, narwhals)"
authors: Apache Arrow developers; Kyle Barron (arro3, pyo3-arrow); narwhals developers
year: 2026
venue: specification (Arrow documentation) and software
fulltext: https://arrow.apache.org/docs/format/CDataInterface/PyCapsuleInterface.html
code: arro3 @ d10965717f358fe7b034be54447c8cb604d4092d (Apache-2.0 OR MIT; pyo3-arrow/README.md, pyo3-arrow/src/ffi/to_python/utils.rs:67-95, pyo3-arrow/src/array_reader.rs:154-166); narwhals @ 9b7dad9284d5ac855e9e56d0a1f5d9d16b67fd0e (MIT; src/narwhals/functions.py:442-470); Everygraph crates/everygraph-py/python/everygraph/_table.py:92-106
read: full
read_parts: [the specification's full reStructuredText source (apache/arrow main, docs/source/format/CDataInterface/PyCapsuleInterface.rst, local /home/tux/graphlab/scratch/r12/dl2/), read 2026-11-30; the code lines listed]
retrieved: 2026-11-30
area: r12-interfaces
record: none (specification and software)
cites: []
cited_by: []
---
**Problem and contract.** A Python-level protocol for handing Arrow data between
libraries through the Arrow C data and C stream interfaces, with no dependency on
pyarrow. Basis of ADR 0019.

**How it works.** Producers implement `__arrow_c_schema__`, `__arrow_c_array__`,
`__arrow_c_stream__` (and device variants), returning PyCapsules named
`arrow_schema`, `arrow_array`, `arrow_array_stream`. `requested_schema` is best effort
for choosing among representations of the same data; an incompatible request (other
fields) "should raise". Capsules carry a destructor that calls `release` if the data was
not moved; each capsule "can only be consumed once". No general no-copy rule for CPU
data. Ecosystem: `pyo3-arrow` is a crate that converts PyO3 arguments and results through
the protocol, and casts when a consumer requests another schema (utils.rs:67-95);
narwhals builds a dataframe of any backend from any object with `__arrow_c_stream__`
(`nw.from_arrow(obj, backend="polars")`, functions.py:442-470).

**Results, with their conditions.** None measured here; the lab's zero-copy result is in
ADR 0019 (FINDINGS § F2).

**Limits.** Fetch-tool summary of the page; the page lists no implementers.

**Takeaways for Everygraph.**
- Everygraph's `Table.__arrow_c_stream__` ignores `requested_schema`
  (_table.py:105-106). That is allowed, but a request with incompatible fields should
  raise, and honouring cheap requests (for example `string_view` instead of `utf8` for
  the identifier column, which Polars stores as views) can avoid a conversion in the
  consumer. Where: m6-03. Cost: small. Test: Polars and DuckDB import with and without the
  request; buffer-address test for numeric columns stays.
- For the import direction (`eg.read(table)`, #83/#95) `pyo3-arrow` already implements
  capsule import with ownership handling; using it instead of hand-written FFI reduces
  `unsafe`-adjacent code in a product crate. Cost: one dependency on the same arrow
  version. Alternative: keep the hand-written export (40 lines, measured) and write
  import by hand too. Decide in m6-03 by lines of code and audit burden.
- narwhals turns "any Arrow stream" into any dataframe library; Everygraph tables are
  usable there without extra code, which the docs can say (pandas, Polars, DuckDB,
  PyArrow, Modin, cuDF via one protocol).

**Safe claims and do-not-claim.** Safe: "the Arrow PyCapsule interface lets libraries
exchange Arrow data without depending on pyarrow". Do not claim every consumer imports
without a copy: strings may be converted.

**Citation leads.** Arrow C stream interface; nanoarrow; DuckDB's and Polars' capsule
importers; the dataframe interchange protocol (superseded in practice).

**Decision proposed.** adopt (honour or reject `requested_schema`; consider pyo3-arrow
for import).
