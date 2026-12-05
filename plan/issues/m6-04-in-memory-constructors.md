---
title: Build graphs from in-memory data
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:python, P1, risk:low, size:S, later
---
**Goal.** A user who has arrays or a DataFrame gets a `Graph` without writing a file first.

**Context**
- Many users start from NumPy arrays, a SciPy sparse matrix or a DataFrame, not a file.
- The ingest builds a `.eg` file from a stream of edges; the planner decides whether a holder fits the budget ({{#f1-07-planner-v2}}).

**Design**
- Production practice: igraph and NetworKit build from NumPy and SciPy; Polars and DuckDB accept any Arrow object.
- `eg.from_edges(src, dst, ...)` for NumPy arrays and Arrow columns; a DataFrame or any Arrow table through `eg.read(table, source=..., target=...)` ({{#m6-03-arrow-interop}}; `eg.from_dataframe` is folded into it, `docs/api-sketch.md` § 7); `eg.from_scipy(matrix)`.
- One path, the ingest's: the input is streamed into the build. The planner's obvious choice decides where the graph lives: in memory (anonymous backing) if it fits the budget, else a temporary `.eg` in the scratch directory (`temp_dir`, `docs/api-sketch.md` § 2.4), removed when the graph object is released unless `g.save("x.eg")` keeps it. `explain()` says which.

**Acceptance criteria**
- [ ] Oracle test: graphs built from arrays, SciPy and Arrow give the same results (hash) as the same edges read from a file.
- [ ] Test: with a budget below the in-memory need, the graph is built on disk in `temp_dir`, the peak stays within the budget, and the file is gone after the object is released.
- [ ] `g.save()` of an in-memory graph writes a file that `verify --deep` accepts.
- [ ] An interleaved A/B against igraph's and NetworKit's constructors from the same NumPy arrays, same thread count, is recorded in the PR (exploratory).

**Depends on** {{#m6-03-arrow-interop}}, {{#f1-07-planner-v2}}
