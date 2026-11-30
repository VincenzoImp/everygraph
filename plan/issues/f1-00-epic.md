---
title: F1 epic: foundations
milestone: F1 · Foundations
labels: type:epic, area:engine, P0
---
Tracking issue for milestone F1.

**Goal.** The foundations of REPORT § 6 (`docs/research/review-2026-12/REPORT.md`) exist in product code: the operation registry in an engine crate, the result model, one per-node array type that runs above 2^27 nodes, a compressed source with read modes, graph statistics in the file, planner v2 (exact memory, the obvious choice, adaptation from rates measured during the run), the CLI through the planner, the audit's defects fixed, the `.eg` format frozen, and the validation-matrix harness. The guarantees of REPORT § 8.2 hold on the matrix subset.

**No numeric targets.** F1 is accepted on guarantees and on recorded comparisons, never on a fixed ratio, size or time (REPORT § 8.2, the owner's decision).

**Order of work.** F1 starts where F0 has reshaped the code it builds on (each issue's Depends line). F0 and F1 overlap where files do not.
- Engine: {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-13-ledger-reclaim}}, {{#m2-19-allocator-policy}}
- Scale and sources: {{#f1-03-node-array}}, {{#f1-04-source-seal}}
- Planner: {{#f1-05-graph-stats}}, {{#f1-06-measured-rates}}, {{#f1-07-planner-v2}}
- Interfaces from the registry: {{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}}
- Format: {{#m1-17-chunked-hub-records}}, {{#m2-33-signed-integer-ids}}, {{#m2-36-format-freeze}}
- Validation: {{#m1-10-graph-families}}, {{#f1-09-validation-matrix}}
- Repairs and records: {{#f1-10-defects}}, {{#f1-11-plan-hygiene}}, {{#m2-18-portability-lint-shared}}, {{#m3-34-test-compile-weight}}
- Close: {{#f1-12-close}}

**Exit criteria**
- [ ] PageRank and Leiden run through registry entries, Leiden as `experimental` and exempt from the memory-bound check until {{#f3-01-leiden-registry}}; the CLI and Python, derived from the registry, list both, with no code written for either outside its kernel module and its entry ({{#f1-01-engine-registry}}, {{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}})
- [ ] An operation runs on a graph of more than 2^27 nodes: a matrix cell above 2^27 nodes passes ({{#f1-03-node-array}})
- [ ] On the matrix subset named in {{#f1-09-validation-matrix}}, in every cell: no OOM, and each refusal names a smallest budget that then runs; the same bits for deterministic operations across budgets, thread counts, read modes and machine shapes; memory estimates monotone in the budget, and a view never above its parent
- [ ] Regret against the best measured plan, steps across budgets and the gap to the best known implementation are recorded per cell; each large regret or step is an open issue with its cause
- [ ] The `.eg` format is frozen with its corpus in CI ({{#m2-36-format-freeze}})
- [ ] Every audit defect assigned to F1 is fixed with a test ({{#f1-10-defects}}, {{#f1-03-node-array}}, {{#f1-08-cli-planner}})
- [ ] {{#f1-12-close}} closed: the matrix run for this exit, dogfood, cleanup, report `docs/reports/F1.md`
