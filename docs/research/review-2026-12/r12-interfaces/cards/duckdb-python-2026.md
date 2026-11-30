---
id: duckdb-python-2026
title: "DuckDB Python client: interruption, progress in terminals and notebooks, configuration, errors (code)"
authors: DuckDB developers
year: 2026
venue: software (duckdb 2.0.1)
code: https://github.com/duckdb/duckdb-python @ 83f37e97e1b1f514759e954f463347af35988878 (MIT)
read: code
read_parts: [src/pyconnection.cpp:218-245, 700-711, 1213-1216, 1549-1575; src/engine/result.cpp:50-80, 190-210; src/jupyter/jupyter_progress_bar_display.cpp:1-20; _duckdb-stubs/__init__.pyi:160-175, 317-326, 520-600]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** How DuckDB's Python client runs long queries from Python:
interruption, progress, configuration and errors. r11 owns DuckDB's memory and extension
architecture (`duckdb-2026-tempmem`, `duckdb-2026-extensions`).

**How it works.**
- **Driving and interruption.** The Python thread drives execution itself:
  `ExecuteTask()` in a loop with the GIL released, and between tasks a check that takes
  the GIL and calls `PyErr_CheckSignals()`, throwing "Query interrupted"
  (result.cpp:50-66, 190-206; pyconnection.cpp:705-710). Fetching rows uses the same
  check. `con.interrupt()` cancels from another thread (pyconnection.cpp:1213).
  `query_progress()` polls the percentage.
- **Progress.** On import it detects IPython with an `IPKernelApp` config (Jupyter) or an
  interactive shell (pyconnection.cpp:218-242). In Jupyter it renders an ipywidgets
  `FloatProgress` bar; when ipywidgets is missing it disables the bar and records the
  reason ("required package 'ipywidgets' is missing…") (1549-1572). Interactive sessions
  get the progress bar on by default; scripts do not.
- **Configuration.** Memory, threads and temporary directory are settings of the
  connection (`duckdb.connect(config={"memory_limit": …})` or `SET`), not per-call
  arguments.
- **Errors.** The PEP 249 (DB-API) hierarchy: `Error` → `DatabaseError` →
  `ProgrammingError`, `OperationalError`, `DataError`, … with DuckDB classes beneath
  (`OutOfMemoryException(OperationalError)`, `InterruptException(DatabaseError)`,
  `InvalidInputException(ProgrammingError)`) (stubs 160-175, 524-597).

**Results, with their conditions.** None measured.

**Limits.** Read at the client repository; the core's scheduler not read here.

**Takeaways for Everygraph.**
- DuckDB uses the same interruption design as api-sketch § 2.9 (no handler; check
  Python's signals at task boundaries with the GIL taken briefly). A mature precedent;
  keep it. Interrupt from another thread (`con.interrupt()`) has no Everygraph
  equivalent: a notebook's "interrupt kernel" works, but a GUI or server thread can stop a
  call only indirectly, through a `progress` function that raises when a flag is set
  (api-sketch § 2.9), and only at progress events. A `Cancel` handle already exists in the Rust API (§ 4); exposing it in
  Python (`run = eg.Run(); g.pagerank(run=run); run.cancel()`, or a `cancel=` event)
  is small. Where: m6-01. Test: cancel from a second thread within one C-4 interval.
- Progress that adapts to the environment (terminal, Jupyter widget, script) and says why
  it is off is what ux-contract § 2.2 and § 7 specify; DuckDB's "dependency missing"
  reason string is a good pattern for the notebook card when the widget front end is not
  available.
- Session-level settings vs per-call `memory=`: Everygraph's per-call budget with
  inherited defaults is more precise; no change.

**Safe claims and do-not-claim.** Safe: "DuckDB's Python client checks Python signals
between execution tasks". Do not claim its progress percentages are accurate; not
assessed.

**Citation leads.** DuckDB progress bar implementation in the core; PEP 249.

**Decision proposed.** experiment (Python-side cancellation handle); adopt the rest as
confirmation.
