---
title: Result model: typed columns over a domain, the run's facts stored once, a version per operation
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** Every operation returns one result type: named, typed columns over a declared domain, with the facts of its run attached. The registry declares its schema before the run. The run's facts (the plan, every adaptation, what the run measured) are stored once, beside the result's key, so a reader can explain any result from the file alone. The `.eg` results section, the CLI and Python read the same type.

**Context**
- Today a result is a per-node column of U32, F64 or F32 (`crates/everygraph-engine/src/run.rs`). One stored column per result; one `VERSION` for every operation (l. 120–122). It cannot hold scalars, pair tables, hierarchies or top-k (r11 synthesis § 3.1 fact 9).
- A result read back from the file loses `iterations` and `converged` (#248, merged here).
- `docs/ux-contract.md` P-9 promises the actual figures next to the estimates in every result's provenance. `Writer::add_result` keeps only the parameters of the result's key and refuses anything else (`crates/everygraph-format/src/container/result.rs`). #295 (the plan in provenance) is merged here, so the run's facts have one type and one place.
- r11 A3 (REPORT § 6.10): domains are nodes, pairs or edges, levels, and one row. Four dense domains miss results that cover only some nodes or hold several rows per node: k-hop and BFS from a source, top-k, paths, per-community tables. ADR 0033 adds a fifth domain, node-keyed rows and groups; ids in results are graph-order or external ids, never the ids of a derived artifact; one stored key per result with the column names in it; derived helpers (ranking, top-k, maximum) once on the shared type, as NetworKit's `Algorithm` base gives them (`networkit-2026-algorithm-base`).
- Polars and DuckDB compute a function's output schema from its parameters before it runs (Polars' field function, DuckDB's bind; r11 § 3.3 A3). Spark records adaptive re-plans in its final plan; Neo4j GDS returns its memory estimate with each run.
- Public ids are u64-capable; inside, node ids stay u32 until {{#m9-07-u64-ids-server-scale}} (REPORT § 6.10). The `.eg` freeze ({{#m2-36-format-freeze}}) says whether 1.x readers meet u64 result ids.

**Design.**
- A result: a domain (nodes, pairs, levels, node-keyed rows and groups, one row; ADR 0033), a list of named typed columns (u32, u64, i64, f32, f64, bool, and node ids), and run facts. Node-keyed rows carry a node-id column and, for groups, a group key; a value absent from a row follows the null rule of {{#f1-15-eg-identity-and-results}}.
- The schema is a function of the operation and its parameters, declared by the registry entry ({{#f1-01-engine-registry}}), known before the run.
- A version per operation, in its entry; it enters the stored key.
- **Run facts**, one record per result, written by the executor: iterations and converged; regime, read mode, resident share, threads; holders with their reserved bytes; the memory estimate and the actual peak (`Budget::peak`); counted and actual passes; bytes read; the rates measured during the run ({{#f1-06-measured-rates}}); each adaptation at a pass boundary (pass, what changed, why; {{#f1-07-planner-v2}} emits them); wall time and CPU time. A fact not measured is absent, never 0. No field holds a predicted time. This issue defines the record and stores it; the issues named fill their fields.
- Stored results: in the form {{#f1-15-eg-identity-and-results}} decided, `docs/spec/eg-container.md` § 6, "The stored form of a result": each column a property column (kinds 7–9) under the result's name, the descriptor (`schema.domain`, `schema.column.<name>`) in the key, and the null rule; every result moves to it and the EGRES form (kind 10) goes; one key per result with the column names; the run facts stored beside the key under a prefix no key parameter can take, so matching ignores them (#248's design). Results name their inputs, column digests included (`eg-container.md` § 6, "Lineage"; the container checks them since {{#f1-15-eg-identity-and-results}}). All are specified in `docs/spec/eg-container.md` § 6, with the reader and `verify` updated in the same pull request.
- Node-id columns are exported in graph order or as external ids, u64-capable.
- Ranking and top-k are written once, on the type.
- Every operation of the registry returns this type. Python's `Table`, the CLI's table, JSON and TSV output, `everygraph info`, the result document and `explain` after a run are built from it.

**Acceptance criteria**
- [ ] The output model covers what the catalog needs (Fable review of PR #539): scalars, u64 and bool columns, edge-shaped results and non-node tables; run facts are declared by the entry (no hard-coded `iterations`/`converged`, no by-name summaries in `cli/src/run.rs`); each column has a doc line.
- [ ] One result type in the engine; no operation returns a bare column
- [ ] For every entry, the schema computed before the run equals the schema of the result (a test over the registry)
- [ ] `pagerank` computed, then read back from the file, gives equal `meta` except `cached`, including `iterations` and `converged` (#248's test)
- [ ] A record with a fact under the prefix matches the same key as one without; a key parameter under the prefix is refused
- [ ] A result written by a run carries the run facts above; `verify --deep` accepts the file; `everygraph info` and the result document show them (tests)
- [ ] The relative error of the memory estimate (P-9) is computed from the stored facts; `null` where the actual is 0
- [ ] Each operation's version is in its entry and in the stored key; changing one operation's version leaves the stored results of the others valid (a test)
- [ ] The results section round-trips every column type, domain (the node-keyed rows and groups of a k-hop and a per-community table included) and fact; the container fuzz target covers it
- [ ] Tier-2 review (on-disk format)

**Design reference.** `docs/api-sketch.md` § 2.2 (ids in and out), § 2.8 (what is kept), § 3.4 (`Table`), § 5.3 (what a result looks like on the command line); `docs/ux-contract.md` P-9 and § 4.7 (the file document); `design/preview/api.md`. A new field visible to users (a domain name, a fact) is recorded in `design/DECISIONS.md`.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-15-eg-identity-and-results}}
