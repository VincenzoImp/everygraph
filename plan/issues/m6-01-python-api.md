---
title: Python API after 0.1: paths, time windows, results kept for the session
milestone: 0.2 · Queries and the live map
labels: type:feature, area:python, P1, risk:low, size:M, later
---
**Goal.** The parts of the approved Python API that 0.1 does not ship: shortest paths and batches of path pairs, time windows, and results kept for the session when they cannot be kept in the file.

**Context**
- This issue was the whole Python API. PR #229 built the first slice (`crates/everygraph-py`: `eg.read`, `eg.open`, `Graph`, Arrow-backed tables, exceptions, progress events) and PR #305 put every whole-graph call through the planner, with `explain()`, `dry_run` and results kept in the graph file. Each description lists its evidence.
- The review split the rest (plan-diff in git `02ef002c`, § 1, M6):
  - the 0.1 surface, derived from the registry, with cancellation from another thread and "did you mean": {{#f5-01-python-core}};
  - point queries, k-hop and views in Python: the registry entries of {{#f2-07-expose-kernels}};
  - communities and their levels: {{#m6-10-communities-python}};
  - the map in the browser (`g.map().show()`): {{#f4-04-map-entry-points}}; the notebook widget: {{#m5-10-jupyter-widget}}.
- What is left here needs 0.2 features: shortest paths ({{#m7-02-shortest-paths}}), time windows ({{#m7-05-temporal}}), and the batch of path pairs named by {{#m6-09-api-gaps}}.

**Design**
- Each operation is a registry entry; the Python method comes from the registry (no code per operation in `everygraph-py`).
- `g.path(a, b, ...)` returns a `Path` object as `docs/api-sketch.md` § 3.7 specifies (`found`, `hops`, `truncated`, `meta`, `nodes()`, `edges()`, `alternatives()`, `on_map()`, and its text form), not an Arrow table; the batch form over pairs returns an Arrow table with external ids; a result cut short carries `truncated` (`docs/ux-contract.md` M-10, M-11). `avoid=` takes `Nodes`, and the command line's `query path … --avoid-hubs N` (§ 5.2, story 3) excludes the N nodes of highest degree (2026-12-06).
- `g.window(start, end)` returns a `View` with the two clocks of r9 R5 (batch time and event time) named in its repr.
- Results that cannot be kept in the file (a view's result, a read-only file; `docs/api-sketch.md` § 2.8) are kept for the session in the process ledger as a reclaimable holder and give the `read-only` warning.

**Acceptance criteria**
- [ ] `path`, the batch of pairs and `window` exist as registry-derived methods; their results equal the CLI's on the same file (hash test).
- [ ] The steps of the ten user stories that use these calls run as written in the 0.2 tutorials ({{#m7-10-tutorials}}).
- [ ] A session-kept result is reused within the session, counted in the ledger, and dropped first under budget pressure (test).
- [ ] `Path` has the members and the text form of `docs/api-sketch.md` § 3.7, `found` is `False` with no error when nothing is within the constraints, and `query path --avoid-hubs N` gives the same path as `avoid=` the N highest-degree nodes (tests) (2026-12-06)

**Depends on** {{#f5-01-python-core}}, {{#m7-02-shortest-paths}}, {{#m7-05-temporal}}, {{#m8-08-release}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/api.md`, `design/preview/style/notebook.html`, `docs/api-sketch.md` § 3, § 7.
