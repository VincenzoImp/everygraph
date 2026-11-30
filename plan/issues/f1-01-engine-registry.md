---
title: Operation registry: one declaration per operation, dispatch and planning from it, every operation ported
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** Each operation is declared once, beside its kernel: name, version, parameters, result schema, capability sheet, counted work and run. The engine collects the declarations, dispatches through them, and the planner reads them. Every operation wired today is ported. Adding an operation touches its kernel module, its entry and one line of a list. The interfaces derived from the registry are separate issues: the CLI ({{#f1-08-cli-planner}}) and Python ({{#f1-14-python-from-registry}}).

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
- **The kind of each holder's bound** (ADR 0032): `exact` (PageRank's state), `upper` (a bound the run stays under: WCC was estimated at 12.54 GiB and used 8.53 at 2^29 nodes, r8 E1, `docs/research/review-2026-12/r8-scale/experiments/e1.md`), or `spillable` (a smallest working size; more if the budget allows, the rest to scratch: Leiden's quotient aggregation, SCC's pairs). Neo4j GDS returns a range for the same reason; DuckDB and Velox spill.
- **Derived representations are entries** (ADR 0032): the in-lists, the undirected projection and the raw tier get builder entries with counted work and a bound kind; the oriented lists of triangle counting ({{#m3-08-triangles}}) and the flat index ({{#m7-08-query-performance}}) add theirs when they land. An operation's capability sheet names the representations it needs, and the planner adds their builders to the plan. A built representation is kept for later calls while it fits, as LAGraph's cached properties and Neo4j GDS's projections are.
- **Run:** execute on the plan's sources.
- **A listing for the interfaces:** one function returns every entry with its parameters, defaults, doc lines and result schema. {{#f1-08-cli-planner}} derives the CLI from it and {{#f1-14-python-from-registry}} the Python methods. Public names stay those of `docs/api-sketch.md`.
- **Ported:** every operation wired today (PageRank, BFS and its hop and parent forms, weak and strong components, k-core, degrees), through the engine's dispatch, as Python's planned path and the CLI's run use them today. Leiden's run path is ported as the design test of REPORT § 7, with stability tier `experimental` and exempt from the memory-bound check: it has no counted work yet ({{#m4-19-leiden-thread-budget}}); {{#f3-01-leiden-registry}} gives it its counted work, parameters and community tables and lifts the exemption. {{#f2-07-expose-kernels}} adds SSSP, eigenvector, multi-source BFS, k-hop, point queries and views.
- What not to build (r11 § 3.3): a stable C ABI, third-party plugins, stateful algorithm objects, a semiring layer. One contract with several strategies only when a second strategy exists (r11 A8).

**Acceptance criteria**
- [ ] No `Operation` enum: `rg 'Operation::' crates` finds no dispatch arm; `cost.rs` holds no per-operation arm. The CLI and Python call the engine by operation name; their own per-operation code goes in {{#f1-08-cli-planner}} and {{#f1-14-python-from-registry}}
- [ ] Adding an operation in a test crate takes its kernel, its entry and one list line; a test registers a toy operation, the engine dispatches and plans it, and the listing shows it
- [ ] PageRank and Leiden run through their entries with no per-operation code in the engine outside their entries. Lines outside each kernel module are counted in the pull request (a record, not a limit)
- [ ] For every entry, automatically: the determinism grid runs it on every source and thread count; for every entry except those marked exempt (Leiden until {{#f3-01-leiden-registry}}), the memory bound holds against `Budget::peak` on the oracle corpus and the estimate is monotone in the budget (r7 E4a, `docs/research/review-2026-12/r7-trust/experiments/e4a.md`). The exemption is a field of the entry, and a test fails if a `stable` entry has it
- [ ] Every holder of every entry declares its bound kind; an `upper` bound is never below `Budget::peak` on the oracle corpus, and an `exact` one equals it within the page rounding (a test over the registry)
- [ ] An operation that needs in-lists or the undirected projection on a file without them plans the builder's entry, `explain` shows it, and a second call reuses what was built (a test)
- [ ] Results of the ported operations are bit-identical to before, except the version fields
- [ ] Tier-2 review, and a second review by Fable at medium effort (risk:high, CLAUDE.md § 6)

**Design reference.** `docs/api-sketch.md` § 3.2 (`Graph` methods), § 6 (every public name): the entries carry these names and parameters unchanged. Nothing a user sees changes in this issue.

**Depends on** {{#f0-04-engine-crate}}, {{#f0-03-planner-time-model}}
