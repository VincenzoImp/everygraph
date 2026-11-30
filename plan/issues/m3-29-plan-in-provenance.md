---
title: The plan, its adaptations and the measured figures in each result's provenance
milestone: F1 · Foundations
labels: type:feature, area:engine, P1, risk:medium, size:S
---
**Goal.** Every stored result records how it was computed: the plan, every adaptation at a pass boundary, and what the run measured. A reader can explain any result from the file alone.

**Context**
- `docs/ux-contract.md` P-9 promises the actual figures next to the estimates in every result's provenance. `Writer::add_result` keeps only the parameters of the result's key and refuses anything else (`crates/everygraph-format/src/container/result.rs`).
- Planner v2 ({{#f1-07-planner-v2}}) shows no predicted seconds. It decides feasibility from exact bytes and adapts at pass boundaries from rates measured during the run (REPORT § 6.8). The provenance must hold those rates and switches, so a result shows why its later passes ran as they did.
- The result model ({{#f1-02-result-model}}) defines typed results and the run facts attached to them.

**Design.** As Spark records adaptive re-plans in its query plan and Neo4j GDS returns its memory estimate with each run: one provenance field for what is not in the result's key, written by the executor.

**Scope**
- [ ] A provenance field for facts outside the key: regime, read mode, resident share, threads, holders with their reserved bytes, the memory estimate and the actual peak (`Budget::peak`), counted and actual passes, bytes read, the rates measured in the first pass, each adaptation (pass, what changed, why), wall time and CPU time. Specified in `docs/spec/eg-container.md` § 6, with the reader and `verify` updated in the same pull request.
- [ ] The executor writes it from the plan and what it measured.
- [ ] `everygraph info`, the result document and `explain` after a run show it.

**Acceptance criteria**
- [ ] A result written by a run carries the fields above, and `verify --deep` accepts the file.
- [ ] A run that adapted at a pass boundary records the adaptation; a test forces one.
- [ ] The relative error of the memory estimate (P-9) is computed from the fields; `null` where the actual is 0. No field holds a predicted time.

**Depends on** {{#f1-02-result-model}}, {{#f1-07-planner-v2}}
