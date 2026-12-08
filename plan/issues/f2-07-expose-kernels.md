---
title: Every existing kernel, point query and view reaches the command line and Python through the registry
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:low, size:M
---
**Goal.** Every algorithm that exists in the kernels and query crates is callable from the command line and Python, with plans, budgets and refusals, by one registry entry each.

**Context**
- Registry entries exist for bfs, components (and `--strong`, `scc/entry.rs`), degrees, kcore, pagerank, triangles and leiden. Not wired: SSSP (`crates/everygraph-kernels/src/sssp.rs`), eigenvector centrality (`pagerank.rs`), multi-source BFS and k-hop (`traversal.rs`).
- Point queries (`crates/everygraph-query`, PR #307) and views (`ViewSpec`, `edge_map::View`, PR #315) are library only (audit rows of m7-01 and m7-04). The command-line and Python view syntax is in `docs/api-sketch.md` § 3.3 (`g.filter`, `g.window`, `g.subgraph`, `&`, `--edges`, `--nodes`, `InvalidExpression`).
- After {{#f1-01-engine-registry}}, an operation is one registry entry; the command-line options, help, completions and JSON usage ({{#f1-08-cli-planner}}) and the Python method ({{#f1-14-python-from-registry}}) are derived from it (REPORT § 6.3, § 7). This issue writes the entries and adds only what the registry does not derive: the view syntax of the command line and Python, and point queries on a view.
- `everygraph-query` depends on `everygraph-engine` today, for one function: `Filtered::hold` asks the planner for the form of a view (`planner::view_form`, {{#f0-04-engine-crate}}). Registry entries for point queries and views need the engine above the query crate, so the planner chooses the form and passes it to `Filtered` (ADR 0010), and the query crate stops depending on the engine.

**Design.** One registry entry per operation, beside its kernel, as DataFusion and DuckDB register functions. The entry gives parameters, result schema ({{#f1-02-result-model}}), capability sheet and counted work. No per-operation code in the command line or Python.

**Scope**
- [ ] Registry entries: SSSP (distances; parents come with 0.2's shortest paths), eigenvector centrality, multi-source BFS, k-hop.
- [ ] Point queries as operations: `degrees`, `neighbors`, `has_edge`, `common_neighbors`, `edges_between`, `khop`, and their batch forms, with `limit` and `timeout`.
- [ ] Views from the command line and Python, with counts on first access; every kernel and point query accepts a view; event offsets and columns read from a graph file.
- [ ] Edge properties read from a graph file: the engine fills the lanes' weights of a call that reads `Rep::Property` with the edge column its parameter names; until then the planner refuses such a call ({{#f1-18-registry-shape}}). This covers every weighted operation of 0.1, not only SSSP: `pagerank` and `communities` with `weight`, and the `weighted` column of `degrees` (D-17, `docs/api-sketch.md` § 2.4).
- [ ] Point queries on a view tested (no test runs them on one today).
- [ ] Before SSSP and multi-source BFS get public names: their names, parameters and printed forms are previewed (`design/preview/`) and recorded in `design/DECISIONS.md`. Until then they are not registered under public names (`docs/api-sketch.md` § 7: `bfs` (hops) only, until a name is previewed).
- [ ] Results cut short (`docs/api-sketch.md` § 2.5, `docs/ux-contract.md` § 6.2, M-10 to M-12): a traversal or point query stopped at its `limit` or `timeout` sets `.truncated` and `meta["truncated"]`, puts `"truncated"` in its `--json` document and in the Arrow schema metadata, prints the `! cut short:` warning and the footer, and in Python raises `eg.TruncatedWarning` attributed to the calling line; exit status 0.
- [ ] Node sets and identifiers (`docs/api-sketch.md` § 2.2): every parameter that takes `Nodes` accepts one identifier, a sequence, a NumPy or Arrow array, any table with a `node` column, a `Community` or a `Selection`; a call about many nodes returns a row of nulls for each unknown identifier and counts them in `meta["unknown"]`, and a call about one node raises `UnknownNode`.
- [ ] `--personalize FILE` on the command line (a set of nodes from a file, `docs/api-sketch.md` § 5.2), the same set as Python's `personalize=` (moved from {{#f1-08-cli-planner}}, 2026-12-06).
- [ ] `g.subgraph(nodes)` → a `View`, for any node set: ids, a community `c[i]`, a k-hop ball `g.khop(…)`, a map selection (`docs/api-sketch.md` § 3.3). The planner materializes it when it is small; it keeps properties and original ids (`docs/api-sketch.md` § 7: a `View`, not a small `Graph`) (moved from {{#m7-09-subgraph-bridge}}, 2026-12-06: the sketch puts it in 0.1)
- [ ] Point queries admit through `Plan::admit`: `admit` in `crates/everygraph-query/src/graph.rs` is a second claim arithmetic beside the engine's, and goes (found in the plan sweep of 2026-12-06, from {{#f1-08-cli-planner}}).

**Acceptance criteria**
- [ ] D-17: on a graph with a weight column, `run pagerank` uses it, `--no-weight` ignores it, and `run degrees` reports the `weighted` column (CLI tests) (moved from {{#f1-08-cli-planner}}, 2026-12-06)
- [ ] A weight column with negative, NaN or infinite values where an operation needs weights is refused before any work with `InvalidInput`, exit status 3, and the text of `docs/ux-contract.md` § 6.1: `Cannot use COLUMN as a weight: it has negative values.` (or `NaN values`, `infinite values`), decided from the column statistics (from {{#m3-04-pagerank}}, closed without it; moved from {{#f1-08-cli-planner}}, 2026-12-06)
- [ ] The `degrees` entry declares `weight` (with D-17), so, with the row selection of {{#f1-08-cli-planner}}, Python's `degrees` override in `_graph.py` goes (moved from {{#f1-08-cli-planner}}, 2026-12-06)
- [ ] `everygraph run --help` and Python `help()` list every operation above from the registry, with no per-operation code outside the kernel modules.
- [ ] Each operation's result equals the library call on the oracle corpus, through the command line and Python.
- [ ] Each runs under a budget with a plan, and below its smallest budget refuses with that budget (no-OOM suite, {{#m3-10-no-oom-ci}}).
- [ ] Every registry operation is a matrix operation: `bench/matrix.toml` runs only pagerank, wcc, kcore and degrees, while the exit of F2 and REPORT § 8.2 need every 0.1 operation in every cell. BFS, SSSP, strong components, triangles and LCC, CDLP and Leiden are added; from now on, each pull request that exposes an operation adds its matrix operation (plan coverage audit; moved from {{#f2-18-matrix-extensions}}, 2026-12-06).
- [ ] A deterministic operation on a view gives the same bits as a mask and materialized, from the command line and Python.
- [ ] Multiplicity from the `.events` section against a per-pair multiplicity column: an interleaved A/B of weighted PageRank with `weight=True` and no weight column, on one temporal graph with repeated pairs. The result decides whether the build stores a per-pair multiplicity column before the `.eg` format freezes ({{#m2-36-format-freeze}}), and `docs/spec/eg-columns.md` § 6 states the answer (moved from {{#m3-04-pagerank}})
- [ ] Operations read a weight column (Story 2: `weight="value"`, then `pagerank()`), the same on both surfaces (dogfood of the F1 close)

**Design reference.** `docs/api-sketch.md` § 2 (results, § 2.12 tie rules), § 3.3 (views), § 7 (names); `docs/ux-contract.md` § 3 (plans and refusals); `design/preview/style/terminal.html` and `notebook.html` (the plan card); `design/DECISIONS.md`.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}}, {{#f1-18-registry-shape}}, {{#f2-39-one-declaration-per-operation}}
