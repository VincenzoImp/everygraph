---
title: Pyodide wheels on PyPI
milestone: 0.x · Interfaces
labels: type:infra, area:wasm, P2, risk:low, size:S, later
---
**Goal.** `import everygraph` works in Pyodide (JupyterLite, browser notebooks), installed from PyPI.

**Context**
- PEP 783 (Accepted, read in full) lets PyPI host Emscripten (Pyodide) wheels: one wheel per Pyodide platform version, single-threaded, no stable ABI (r12 § 2.9, T5).
- rustworkx already publishes one from free GitHub runners (`pypi-wheels-2026`); CI must stay on free runners (owner's rule).
- The browser tier's limits apply: 4 GiB linear memory; on wasm32 the per-node array keeps 1 GiB segments ({{#f1-03-node-array}}); a failed memory growth becomes `InsufficientBudget` ({{#m9-01-browser-tier}}).

**Design**
- Production practice: rustworkx's and Polars' Pyodide builds with maturin for `wasm32-unknown-emscripten`.
- One CI job builds the wheel for the current Pyodide platform and runs the test suite's pure-API part in Pyodide under Node.
- The memory-mapped file paths have an in-memory fallback in Pyodide; the planner sees the wasm32 limits.

**Acceptance criteria**
- [ ] CI builds the Pyodide wheel on a free runner and runs story 10 of `docs/api-sketch.md` in Pyodide (r12 E3).
- [ ] Result hashes equal the native build's on the oracle graphs (test).
- [ ] A graph above the wasm32 limit is refused with `InsufficientBudget`, not a crash (test).

**Depends on** {{#m6-02-wheels}}, {{#m9-01-browser-tier}}
