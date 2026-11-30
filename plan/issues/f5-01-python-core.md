---
title: Python 0.1 core, derived from the operation registry
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:python, P0, risk:medium, size:L
---
**Goal.** The Python surface of 0.1. Every operation of the registry is a `Graph` method with the same name, parameters and result as on the command line. A user configures nothing: `eg.read(...)`, `g.pagerank()`, `g.explain()`; `eg.config(memory=...)` only if they want another budget.

**Context**
- Built today in `crates/everygraph-py` (PR #229, PR #305): `eg.read` of text edge lists, `eg.open`, `Graph` with `pagerank`, `bfs`, `components`, `kcore`, `degrees`, `top`; Arrow-backed `Table`s; the exception classes; progress events; every whole-graph call through the planner; `explain()`, `dry_run`, `eg.Plan`; results kept in the graph file and served from it.
- Each operation is written by hand in `py/src/{graph,kernels}.rs` and the Python package. 11 algorithms exist; 5 reach Python (REPORT § 1 item 4, r11 § 3.1). The registry of {{#f1-01-engine-registry}} removes this wiring.
- Gaps the review found (the defect D-25, `to_arrow()` without `pyarrow`, is fixed in {{#f1-10-defects}}):
  - No cancellation from another thread: Python can stop a call only through a progress function that raises (r12 T10). DuckDB has `con.interrupt()`.
  - `eg.Graph("x.eg")` fails with a `TypeError` about internal keyword arguments (`crates/everygraph-py/python/everygraph/_graph.py:287-294`). Users try a constructor first (r12 § 2.1, `ellis-2007-factory`).
  - Agents and people guess names from other libraries and give up early (r12 T14, `orlanski-2026-librarydesign`): an unknown name needs a "did you mean".
- The budget: planner v2 ({{#f1-07-planner-v2}}, REPORT § 6.8) sets the default as a safe share of the memory the process may use (the cgroup limit, or RAM). No probe, no seconds.

**Design**
- Production practice: GDAL derives its CLI, bindings and JSON usage from one algorithm registry; DataFusion and DuckDB register an operation in a few lines (r12 T9, r11 T6). Polars has one process-wide budget (`pl.Config.set_memory_budget`); DuckDB has `SET memory_limit` and `con.interrupt()`.
- One generic native entry (`Graph._run(name, params, budget, cancel)`) over the registry. The Python methods, their signatures and docstrings are generated from the registry listing when the module loads. The type stubs (`.pyi`) are generated from the same listing at build time and checked in.
- `eg.config(memory=..., threads=..., temp_dir=...)` sets process-wide defaults. A per-call `memory=` still overrides it (`docs/api-sketch.md` § 2.4).
- `g.explain(op, **params)` returns and prints the plan of planner v2: holders and bytes, the regime, the read mode, the resident share, counted bytes and passes. After a run it adds the measured rates. It never shows predicted seconds.
- Cancellation: `eg.Cancel()` is a token. A call takes `cancel=token`; `token.cancel()` from any thread stops the call at its next check (`docs/ux-contract.md` C-4) and raises `eg.Cancelled`. Nothing partial is stored. `Ctrl-C` keeps its current path (C-6).
- `eg.Graph("x.eg")` raises a `TypeError` whose message gives `eg.open("x.eg")` and `eg.read("x.csv")`. The approved API does not change.
- An unknown method, parameter or column name raises with the closest names from the registry (`difflib`), for example `g.page_rank` → "did you mean `pagerank`?".
- The `plan` and `result` events of `eg.read` once the ingest plans ({{#m2-13-preflight-resume}}).
- `g.communities()` comes from the registry like every operation; its result object is {{#m6-10-communities-python}}. `g.map()` and `.show()` are {{#m8-12-cli-rest}}.

**Acceptance criteria**
- [ ] A test lists the registry's operations and finds each as a `Graph` method with the registry's parameters and defaults. `crates/everygraph-py` has no code per operation (a test greps the crate for the registry's operation names outside generated files).
- [ ] CI regenerates the stubs and fails when they differ from the checked-in `.pyi`.
- [ ] For each 0.1 operation, the Python result and the CLI result on the same file and parameters have the same hash (test over the oracle graphs).
- [ ] `eg.config(memory=...)` sets the budget of later calls; a per-call `memory=` overrides it; with neither, `explain()` shows the planner's default. A test under `systemd-run --user --scope -p MemoryMax=…` finds the default derived from the cgroup limit.
- [ ] A refusal raises `InsufficientBudget` with the smallest budget; a call with that budget runs (test).
- [ ] Cancellation test: a thread runs `pagerank` on a graph large enough to take several checks; the main thread cancels; the call raises `eg.Cancelled` within the work bound of C-4; the graph file has no new result.
- [ ] Tests for the `eg.Graph(...)` message and three "did you mean" cases (method, parameter, column).
- [ ] `explain()` output validates against the plan schema of `docs/ux-contract.md` and has no field in seconds.
- [ ] An interleaved A/B of the same operation from Python and from the CLI on the same file records the binding's overhead in the PR (exploratory, CLAUDE.md § 3).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-07-planner-v2}}, {{#m2-13-preflight-resume}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The approved shape of the API and of everything it prints is `design/preview/api.md`; in a notebook, `design/preview/style/notebook.html`; the specification is `docs/api-sketch.md` and `docs/ux-contract.md`. Names come from the registry, so a renamed operation changes in one place.
