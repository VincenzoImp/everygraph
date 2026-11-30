---
title: Operation registry: one declaration per operation, every interface derived from it
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** Each operation is declared once, beside its kernel: name, version, parameters, result schema, capability sheet, counted work and run. The engine collects the declarations. The planner, the CLI, Python, help, completions and a machine-readable usage description read them. Adding an operation touches its kernel module, its entry and one line of a list.

**Context**
- One operation is named in 8 files; `Operation::` appears 15× in `run.rs`, 16× in `cost.rs`, 11× in `document.rs`, 15× in `cli/src/run.rs` (r11 synthesis § 3.1 fact 2). The wiring tail (100–200 lines per operation) was often never paid: SSSP, eigenvector, multi-source BFS, Leiden, k-hop and views have no CLI or Python form (fact 3; audit `issues.md` § 3 item 1).
- Memory per operation is restated by hand in `planner/cost.rs` l. 157–300, a source of drift (r11 § 3.2 reading 3).
- One `VERSION` constant covers every result (`run.rs` l. 120–122; fact 9).
- How production systems wire an operation (r11 § 3.2 table, code read): DataFusion 3 lines (per-crate `functions()` lists collected above), DuckDB 19 (a generated table), GDAL 1 (`Register<…>()`; command-line parsing, help, `--json-usage` and one generic binding derived from arguments declared once). Neo4j GDS requires a memory estimate per algorithm and refuses before the run.
- After {{#f0-04-engine-crate}}, dispatch and the planner sit in `everygraph-engine`, above kernels and community.

**Design.** REPORT § 6.3 and § 7; r11 A1. An entry is a value of one type, beside its kernel, listed by its crate's `operations()`; the engine collects the lists (no link-time registration: it keeps wasm simple).
- **Identity:** name; a version per operation (replaces the single `VERSION`).
- **Parameters:** name, type, default, doc line, and whether it enters the stored result's key.
- **Result schema:** today's column model; {{#f1-02-result-model}} replaces it with typed columns over a domain.
- **Capability sheet:** required graph properties and derived representations (in-lists, undirected projection, weights, raw copy), as LAGraph's cached properties (`docs/research/review-2026-12/r2-kernels/primitives.md` § 1); supported regimes; order-free passes; bounded memory; exact or approximate; deterministic; kernel class (ADR 0014); stability tier (`experimental` or `stable`, promoted by the gates of CLAUDE.md § 6).
- **Counted work:** state bytes per node and per entry for each holder, passes or a bound on them, access pattern per pass, bytes touched per entry. Formulas over the graph's counts (today's `planner::Graph` fields; the statistics of {{#f1-05-graph-stats}} when they exist), never machine constants. This replaces the per-operation arms of `cost.rs`. Convergence kernels give a maximum; the run reports the real count.
- **Run:** execute on the plan's sources.
- **Derived from the entries:** CLI subcommands and options, `--help`, shell completions, a JSON usage description (GDAL's `--json-usage`), and the Python methods through one generic binding with generated signatures and a `.pyi` stub. Public names stay those of `docs/api-sketch.md`.
- **Ported:** every operation wired today (PageRank, BFS and its hop and parent forms, weak and strong components, k-core, degrees) and Leiden, as the design test of REPORT § 7. {{#f3-01-leiden-registry}} completes Leiden (quality functions, the community tables). {{#f2-07-expose-kernels}} adds SSSP, eigenvector, multi-source BFS, k-hop, point queries and views.
- What not to build (r11 § 3.3): a stable C ABI, third-party plugins, stateful algorithm objects, a semiring layer. One contract with several strategies only when a second strategy exists (r11 A8).

**Acceptance criteria**
- [ ] No `Operation` enum: `rg 'Operation::' crates` finds no dispatch arm; `cost.rs` holds no per-operation arm
- [ ] Adding an operation in a test crate takes its kernel, its entry and one list line; a test registers a toy operation and the CLI, Python and JSON usage show it
- [ ] PageRank and Leiden: the CLI and Python list and run both with no per-operation code outside their modules and entries. Lines outside each kernel module are counted in the pull request (a record, not a limit)
- [ ] For every entry, automatically: the memory bound holds against `Budget::peak` on the oracle corpus; the determinism grid runs it on every source and thread count; the estimate is monotone in the budget (r7 E4a, `docs/research/review-2026-12/r7-trust/experiments/e4a.md`)
- [ ] `everygraph --json-usage` (or the name `docs/api-sketch.md` § 5 fixes) prints every operation with its parameters; `docs/api-sketch.md` § 6 is checked against it by `docs/tools/check_api_sketch.py`
- [ ] Results of the ported operations are bit-identical to before, except the version fields
- [ ] Tier-2 review, and a second review by Fable at medium effort (risk:high, CLAUDE.md § 6)

**Design reference.** `docs/api-sketch.md` § 3.2 (`Graph` methods), § 5.1–5.2 (commands and options), § 6 (every public name); `design/preview/cli.md` and `design/preview/api.md`; `design/DECISIONS.md`. Names and option spellings stay as approved; the generated help follows `docs/ux-contract.md` § 2. A new user-visible element (the JSON usage command) is recorded in `design/DECISIONS.md`.

**Depends on** {{#f0-04-engine-crate}}, {{#f0-03-planner-time-model}}
