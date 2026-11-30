---
id: polars-2026-pyapi
title: "Polars Python API: lazy and eager frames, interruption, memory budget configuration, errors, stability marking (code)"
authors: Polars developers
year: 2026
venue: software (polars 2.2.0)
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT)
read: code
read_parts: [crates/polars-error/src/abort.rs:1-160; crates/polars-python/src/utils.rs:75-150; crates/polars-python/src/exceptions.rs:1-30; crates/polars-config/src/lib.rs:79-110, 850-890; py-polars/src/polars/config.py:935-990; py-polars/src/polars/lazyframe/frame.py:805-830, 2056-2100; py-polars/src/polars/exceptions.py:1-60; py-polars/src/polars/_utils/unstable.py:30-60]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** How the most successful Rust-and-PyO3 data library answers the
same interface questions as Everygraph. r11 owns its out-of-core engine
(`polars-2026-ooc`) and plugins (`polars-2026-plugins`); this card is about the API.

**How it works.**
- **Lazy and eager.** `LazyFrame` builds a plan; `collect(engine="auto" | "in-memory" |
  "streaming" | …)` runs it (frame.py:2056-2100). `str(lf)` prints the naive plan and
  `repr(lf)` only the class and address: displaying never runs the query
  (frame.py:808-817). `explain()` returns the plan text.
- **Interruption.** Polars installs its own SIGINT handler (`signal_hook`) that sets a
  bit in a global atomic only while a "catcher" is active; kernels call the cheap
  `try_raise_polars_abort()` and unwind by a tagged panic, caught at the API boundary
  and turned into `KeyboardInterrupt` (abort.rs:5-160). Every long call goes through
  `enter_polars`, which releases the GIL and catches aborts (utils.rs:82-147). The same
  mechanism aborts a query whose spill exceeds the disk budget, reported as
  `ComputeError` naming `POLARS_OOC_DISK_BUDGET_MB` (utils.rs:144).
- **Memory budget.** Process-wide, not per call: `pl.Config.set_memory_budget(mb)`
  (marked unstable) or `POLARS_OOC_MEMORY_BUDGET_MB`; effective budget is the smaller of
  that and 0.8 × total memory; above it the streaming engine spills (config.py:965-990;
  polars-config lib.rs:82-95). Disk budget default 64 GB. A context manager
  (`with pl.Config(memory_budget=…)`) scopes it.
- **Errors.** One base `PolarsError(Exception)` with about 13 subclasses created in Rust
  (`ColumnNotFoundError`, `ComputeError`, `SchemaError`, …); they do not also derive from
  `ValueError` or `LookupError` (exceptions.rs:7-20).
- **Stability marking.** `@unstable()` marks functions; a warning `UnstableWarning` is
  issued only when `POLARS_WARN_UNSTABLE=1` (unstable.py:36-60).
- **Packaging.** `polars` is a pure-Python shim over `polars-runtime-32/64/compat`
  abi3 wheels of 45-52 MB (PyPI JSON, 2026-11-30; `pypi-wheels-2026`).

**Results, with their conditions.** None measured.

**Limits.** Read at a development commit.

**Takeaways for Everygraph.**
- Two valid interruption designs: Polars' own SIGINT flag (no GIL needed at checks) and
  DuckDB's and igraph's `PyErr_CheckSignals` under the GIL at chunk boundaries
  (`duckdb-python-2026`, `antonov-2023-igraph`). Everygraph chose the second (api-sketch
  § 2.9: no handler installed). Polars shows the first works at scale and costs one atomic
  load per check; it would remove the GIL round trip of rule C-4. Not urgent: C-4 checks
  are coarse. Monitor; revisit if the check shows up in profiles.
- Smooth degradation: Polars spills above the budget instead of refusing. Everygraph
  refuses before work when per-node state does not fit. Evidence for r1 and r11 on the
  owner's "use the budget smoothly" concern; on the API side, Polars exposes one
  process-wide budget plus a scoped context, while Everygraph has per-call `memory=`
  with defaults from `eg.open` and the environment. Everygraph's is finer; consider
  adding a scoped default (`with eg.config(memory="8GB"):`) only if dogfooding asks.
- "Display never computes" is shared by Polars' LazyFrame and api-sketch § 2.6.
- A runtime stability marker is a cheap way to ship ‡ names before the 0.1 freeze: an
  `eg.UnstableWarning`, silent by default. Where: api-sketch § 2.10. Cost: one decorator.
- Everygraph's exceptions mix in built-in bases (`ValueError`, `LookupError`,
  `FileExistsError`); Polars does not. Everygraph's choice lets generic `except
  ValueError` code work and should stay.

**Safe claims and do-not-claim.** Safe: "Polars sets its memory budget per process and
spills above it". Do not claim Polars has per-call memory limits.

**Citation leads.** pyo3-polars; the Polars streaming engine design notes; r11 cards.

**Decision proposed.** adopt (an unstable-name marker); monitor the rest.
