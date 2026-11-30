---
title: Result model: typed columns over a domain, the run's facts, a version per operation
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** Every operation returns one result type: named, typed columns over a declared domain, with the facts of its run attached. The registry declares its schema before the run. The `.eg` results section, the CLI and Python read the same type.

**Context**
- Today a result is a per-node column of U32, F64 or F32 (`crates/everygraph-kernels/src/run.rs` l. 279–307, moved to the engine by {{#f0-04-engine-crate}}). One stored column per result; one `VERSION` for every operation (l. 120–122). It cannot hold scalars, pair tables, hierarchies or top-k (r11 synthesis § 3.1 fact 9).
- A result read back from the file loses `iterations` and `converged` (#248, merged here).
- r11 A3 (REPORT § 6.10): domains are nodes, pairs or edges, levels, and one row; ids in results are graph-order or external ids, never the ids of a derived artifact; one stored key per result with the column names in it; derived helpers (ranking, top-k, maximum) once on the shared type, as NetworKit's `Algorithm` base gives them (`networkit-2026-algorithm-base`).
- Polars and DuckDB compute a function's output schema from its parameters before it runs (Polars' field function, DuckDB's bind; r11 § 3.3 A3).
- Public ids are u64-capable; inside, node ids stay u32 until {{#m9-07-u64-ids-server-scale}} (REPORT § 6.10). The `.eg` freeze ({{#m2-36-format-freeze}}) says whether 1.x readers meet u64 result ids.

**Design.**
- A result: a domain, a list of named typed columns (u32, u64, i64, f32, f64, bool, and node ids), and run facts (iterations, converged, the plan, adaptations, the measured rates of {{#f1-06-measured-rates}}).
- The schema is a function of the operation and its parameters, declared by the registry entry ({{#f1-01-engine-registry}}), known before the run.
- A version per operation, in its entry; it enters the stored key.
- Stored results: one key per result with the column names; run facts stored beside the key under a prefix no key parameter can take, so matching ignores them (#248's design). Results name their inputs (R8 of the `.eg` text decisions, `docs/spec/eg-container.md` § 6 as amended with the review).
- Node-id columns are exported in graph order or as external ids, u64-capable.
- Ranking and top-k are written once, on the type.
- Every operation of the registry returns this type. Python's `Table` and the CLI's table, JSON and TSV output are built from it.

**Acceptance criteria**
- [ ] One result type in the engine; no operation returns a bare column
- [ ] For every entry, the schema computed before the run equals the schema of the result (a test over the registry)
- [ ] `pagerank` computed, then read back from the file, gives equal `meta` except `cached`, including `iterations` and `converged` (#248's test)
- [ ] A record with a fact under the prefix matches the same key as one without; a key parameter under the prefix is refused
- [ ] Each operation's version is in its entry and in the stored key; changing one operation's version leaves the stored results of the others valid (a test)
- [ ] The results section round-trips every column type and domain; `verify --deep` checks it; the container fuzz target covers it
- [ ] Tier-2 review (on-disk format)

**Design reference.** `docs/api-sketch.md` § 2.2 (ids in and out), § 2.8 (what is kept), § 3.4 (`Table`), § 5.3 (what a result looks like on the command line); `design/preview/api.md`. A new field visible to users (a domain name, a fact) is recorded in `design/DECISIONS.md`.

**Depends on** {{#f1-01-engine-registry}}
