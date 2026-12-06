---
title: Python 0.1 core: configuration, did-you-mean, the plan, and the rest of the 0.1 surface
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:python, P0, risk:medium, size:M, later
---
**Goal.** The Python surface of 0.1 around the methods that {{#f1-14-python-from-registry}} derives from the registry. A user configures nothing: `eg.read(...)`, `g.pagerank()`, `g.explain()`; `eg.config(memory=...)` only if they want another budget.

**Context**
- Built today in `crates/everygraph-py` (PR #229, PR #305): `eg.read` of text edge lists, `eg.open`, `Graph` with `pagerank`, `bfs`, `components`, `kcore`, `degrees`, `top`; Arrow-backed `Table`s; the exception classes; progress events; every whole-graph call through the planner; `explain()`, `dry_run`, `eg.Plan`; results kept in the graph file and served from it.
- The `Graph` methods, their stubs and the generic binding come from the registry ({{#f1-14-python-from-registry}}). This issue adds what the registry does not derive.
- Gaps the review found (the defect D-25, `to_arrow()` without `pyarrow`, is fixed in {{#f1-10-defects}}):
  - No cancellation from another thread: Python can stop a call only through a progress function that raises (r12 T10). DuckDB has `con.interrupt()`. The contract has no token for it: a stop is one of the closed stop reasons (`interrupt`, `terminate`, `exception`; `docs/ux-contract.md` § 5.4), the error list is complete for 0.1 (§ 6.1), and a stopped run keeps its finished phases (R-1). So 0.1 adds no `eg.Cancel` (decided 2026-12-06, plan coverage audit).
  - `eg.Graph("x.eg")` fails with a `TypeError` about internal keyword arguments (`Graph.__init__` in `crates/everygraph-py/python/everygraph/_graph.py`). Users try a constructor first (r12 § 2.1, `ellis-2007-factory`).
  - Agents and people guess names from other libraries and give up early (r12 T14, `orlanski-2026-librarydesign`): an unknown name needs a "did you mean".
- The budget: planner v2 ({{#f1-07-planner-v2}}, ADR 0031) sets the default as the smaller of a share of the memory the process may use and the memory available at run start, minus a reserve (on Windows, at most the commit charge available). One ledger serves the whole process ({{#m2-19-allocator-policy}}): every graph object and every concurrent call reserve from it. Promise 2 bounds the engine's memory, not the Python session's own objects. No probe, no seconds.

**Design**
- Production practice: Polars has one process-wide budget (`pl.Config.set_memory_budget`); DuckDB has `SET memory_limit` and `con.interrupt()`.
- `eg.config(memory=..., threads=..., temp_dir=...)` sets process-wide defaults; `memory` is the budget of the process's one ledger, shared by every graph and call. A per-call `memory=` limits that call inside it (`docs/api-sketch.md` § 2.4). A call refused because other calls hold the memory says how much they hold. No process-wide allocator option is set by the module ({{#m2-19-allocator-policy}}).
- `g.explain(op, **params)` returns and prints the plan of planner v2: holders and bytes, the regime, the read mode, the resident share, counted bytes and passes. After a run it adds the measured rates. It never shows predicted seconds.
- Stopping follows the contract: `Ctrl-C` (C-6) and an exception raised by a progress function or a handler the program installed (reason `exception`) are the ways to stop a call; the engine's `Cancel` of `docs/api-sketch.md` § 4 is set by them ({{#f5-06-rust-embedding-api}}), and the checks are {{#f2-44-progress-and-stop-checks}}'s.
- `eg.Graph("x.eg")` raises a `TypeError` whose message gives `eg.open("x.eg")` and `eg.read("x.csv")`. The approved API does not change.
- An unknown method, parameter or column name raises with the closest names from the registry (`difflib`), for example `g.page_rank` → "did you mean `pagerank`?".
- The `plan` and `result` events of `eg.read` once the ingest plans ({{#m2-13-preflight-resume}}).
- `g.communities()` comes from the registry like every operation; its result object is {{#m6-10-communities-python}}. `g.map()` and `.show()` are {{#f4-04-map-entry-points}}.

**Acceptance criteria**
- [ ] The selection API of `docs/api-sketch.md` § 3.8 (`m.select(...)`, `m.region()`, `m.interval()`, `m.match()`, `m.where()`, `m.saved()`, `Selection`, `Clause`) exists, so that the 0.1 viewer's "copy as code" ({{#m5-06-viewer-ux}}) gives code that runs (test: the code copied from each preview state runs against a test map).
- [ ] For each 0.1 operation, the Python result and the CLI result on the same file and parameters have the same hash (test over the oracle graphs).
- [ ] `eg.config(memory=...)` sets the process budget for later calls on every graph; a per-call `memory=` limits that call inside it; with neither, `explain()` shows the planner's default. A test under `systemd-run --user --scope -p MemoryMax=…` finds the default derived from the cgroup limit.
- [ ] Two graphs opened in one process and two calls from two threads share one budget: their reservations together never exceed it (a test reads the ledger).
- [ ] A refusal raises `InsufficientBudget` with the smallest budget; a call with that budget runs (test).
- [ ] No `eg.Cancel` or `eg.Cancelled`: a stop from another thread, if wanted, is a change of the contract (a stop reason, its words, its schema) that goes through a preview and a `design/DECISIONS.md` row before {{#f5-02-api-stability}} freezes the names (2026-12-06).
- [ ] The rest of the 0.1 Python surface of `docs/api-sketch.md` § 3 (2026-12-06): `Table.write(path)` (§ 3.4: `.parquet`, `.csv`, `.tsv`, `.arrow`, planned when long, an existing file as § 2.7 says); `g.info()`, `g.columns` and `g.edges()` (§ 3.2); `eg.read(..., dry_run=True)` returning the plan; `g.save(path)` for any graph or view, planned like any operation; `Selection.nodes()` and `Selection.save(name)` on a selection made with `m.select(...)`; `ResourceBusy` raised when another process holds the file, naming it (§ 2.9). Each with a test.
- [ ] Tests for the `eg.Graph(...)` message and three "did you mean" cases (method, parameter, column).
- [ ] `explain()` output validates against the plan schema of `docs/ux-contract.md` and has no field in seconds.
- [ ] `eg.config` adds `Origin::Config`, its `(eg.config)` label on the `budget` line (ux-contract § 3.4) and `config` in the `origin` enum (§ 3.6), which PR #743 removed until `eg.config` exists

**Depends on** {{#f1-14-python-from-registry}}, {{#f1-07-planner-v2}}, {{#m2-13-preflight-resume}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The approved shape of the API and of everything it prints is `design/preview/api.md`; in a notebook, `design/preview/style/notebook.html`; the specification is `docs/api-sketch.md` and `docs/ux-contract.md`. Names come from the registry ({{#f1-14-python-from-registry}}), so a renamed operation changes in one place.
