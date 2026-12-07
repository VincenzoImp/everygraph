---
title: Python methods derived from the registry through one generic binding, with generated stubs
milestone: F1 · Foundations
labels: type:feature, area:python, P0, risk:medium, size:M
---
**Goal.** Every operation of the registry is a `Graph` method in Python, with the registry's name, parameters, defaults and doc line, and no Python or binding code per operation. Adding an operation to the registry adds its Python method.

**Context**
- Each operation is written by hand in `crates/everygraph-py/src/{graph,kernels}.rs` and the Python package. 11 algorithms exist; 5 reach Python (REPORT § 1 item 4; r11 synthesis § 3.1 facts 2 and 3).
- GDAL derives one generic binding from arguments declared once (r11 § 3.2 table); DataFusion and DuckDB register an operation in a few lines (r12 T9, r11 T6).
- The registry and its listing are {{#f1-01-engine-registry}}'s; the result type, from which Python's `Table` is built, is {{#f1-02-result-model}}'s. The CLI is derived the same way by {{#f1-08-cli-planner}}; the two run side by side, and the one that lands second adds the CLI-against-Python check below.
- The result type ({{#f1-02-result-model}}) holds columns of node ids, `u32`, `u64`, `i64`, `f32`, `f64` and `bool`, nullable or not, over five domains, with the facts of the kernel and of the executor (`RunFacts`). The binding today lends `u32` columns with their nulls, node ids, and the other numeric columns without nulls, and adds the kernel's facts to `meta` by name; a `bool` column and a nullable column of another type are refused, and the executor's facts are not in `meta` (the CLI's `meta.run` has them). The generated binding lends every column type and domain, and adds `meta["run"]`.
- What stays for the Python 0.1 core ({{#f5-01-python-core}}): `eg.config`, cancellation, "did you mean", the `eg.Graph(...)` message, the `plan` and `result` events of `eg.read`.

**Design.**
- One generic native entry, `Graph._run(name, params, budget)`, over the registry: it plans through the engine, runs, and returns a `Table` built from the result type.
- At import, the package reads the registry listing and generates each `Graph` method: its signature, defaults and docstring. Public names and parameter spellings are those of `docs/api-sketch.md` § 3.2 and § 6.
- The type stubs (`.pyi`) are generated from the same listing at build time and checked in.
- Today's hand-written methods (`pagerank`, `bfs`, `components`, `kcore`, `degrees`) are replaced by generated ones with the same names, parameters and results.

**Acceptance criteria**
- [x] `g.communities()` runs Leiden from its registry entry ({{#f3-01-leiden-registry}}, PR #562), with the entry's parameters and facts, and no code for it in `crates/everygraph-py`.
- [x] A test lists the registry's operations and finds each as a `Graph` method with the registry's parameters and defaults
- [x] `crates/everygraph-py` has no code per operation: a test greps the crate for the registry's operation names outside generated files
- [x] A toy operation registered in a test appears as a Python method with no Python code (a test)
- [x] CI regenerates the stubs and fails when they differ from the checked-in `.pyi`
- [x] For each operation, the generated method gives the same result bits as today's hand-written one on the oracle graphs, and, once {{#f1-08-cli-planner}} has landed, the same as the CLI on the same file and parameters
- [x] An interleaved A/B of today's method against the generated one, PageRank on orkut: the binding's overhead with its interval in the pull request (exploratory)

**Design reference.** `docs/api-sketch.md` § 3.2 (`Graph` methods), § 3.4 (`Table`), § 6 (every public name); `design/preview/api.md`. Names, parameters and printed forms do not change.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-18-registry-shape}}
