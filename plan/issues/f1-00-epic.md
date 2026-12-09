---
title: F1 epic: foundations
milestone: F1 · Foundations
labels: type:epic, area:engine, P0
---
Tracking issue for milestone F1.

**Goal.** The foundations of REPORT § 6 (`docs/research/review-2026-12/REPORT.md`) exist in product code: the operation registry in an engine crate, the result model, one per-node array type that runs above 2^27 nodes, a compressed source with read modes, graph statistics in the file, planner v2 (feasibility from declared bytes, the obvious choice, the default budget; ADR 0031), one memory ledger per process, the CLI through the planner, the audit's defects fixed, every `.eg` byte decision taken (the freeze act is {{#m2-36-format-freeze}}, in F5), and the validation-matrix harness. The guarantees of REPORT § 8.2 hold on the matrix subset.

**No numeric targets.** F1 is accepted on guarantees and on recorded comparisons, never on a fixed ratio, size or time (REPORT § 8.2, the owner's decision).

**Order of work.** F1 starts where F0 has reshaped the code it builds on (each issue's Depends line). F0 and F1 overlap where files do not.
- First, CI and test evidence: {{#f2-27-pr-ci-under-15-minutes}} (the first F1 work), {{#f1-26-scheduled-failures-seen}}, {{#f1-27-pr-runs-what-it-can-break}}, {{#f1-28-reservations-against-counting-allocator}}, {{#f1-29-verifier-and-resume-checks-tested}}, {{#f1-31-gate-graphs-cached}}, {{#f1-32-releases-after-frees}}, {{#f1-33-nightly-no-oom-green}}, {{#f1-37-explain-preview-gaps}}, {{#f1-38-size-rounding}}
- Engine: {{#f1-01-engine-registry}}, {{#f1-18-registry-shape}}, {{#f1-02-result-model}}, {{#m2-19-allocator-policy}}, {{#f1-19-ingest-untracked-memory}}
- Scale and sources: {{#f1-03-node-array}}, {{#f1-04-source-seal}}
- Planner: {{#f1-05-graph-stats}} (ready now), {{#f1-06-measured-rates}}, {{#f1-07-planner-v2}} (open: {{#f1-34-explain}}, {{#f1-35-ingest-planner}}, {{#f1-36-planner-v2-leftovers}}), {{#f2-29-tight-registry-bounds}} (kernel state of fixed capacity, in parallel)
- Interfaces from the registry, side by side: {{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}}
- Ingest: {{#f0-07-ingest-ids}} (P0, time-boxed; {{#m2-33-signed-integer-ids}} waits for it), {{#f1-30-ids-mutation-audit}}
- Format decisions: {{#f1-15-eg-identity-and-results}}, {{#m1-17-chunked-hub-records}}, {{#m2-33-signed-integer-ids}}
- Validation: {{#m1-10-graph-families}}, {{#f1-09-validation-matrix}}
- Repairs and records: {{#f1-10-defects}}, {{#f1-11-plan-hygiene}}, {{#m2-18-portability-lint-shared}}, {{#m3-34-test-compile-weight}}
- Close: {{#f1-12-close}}

**Exit criteria**
- [x] PageRank and Leiden run through registry entries, Leiden as `experimental` and exempt from the memory-bound check until {{#f3-01-leiden-registry}}; the CLI and Python, derived from the registry, list both, with no code written for either outside its kernel module and its entry ({{#f1-01-engine-registry}}, {{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}}) — met: PRs #539, #562, #545, #568, #654, #743, #785 (`docs/reports/F1.md`, "Exit criteria")
- [x] An operation runs on a graph of more than 2^27 nodes: a matrix cell above 2^27 nodes passes ({{#f1-03-node-array}}) — met on 2026-12-01 by PR #551 (subset `scale`, 2^29 nodes); re-run at each close by {{#f2-18-matrix-extensions}}
- [x] On the matrix subset named in {{#f1-09-validation-matrix}}, in every cell: no OOM, and each refusal names a smallest budget that then runs; the same bits for deterministic operations across budgets, thread counts, read modes and machine shapes; memory estimates monotone in the budget, and a view never above its parent; the operating system's peak of the process recorded beside the ledger's on Linux, macOS and Windows — met: `bench/results/matrix/20261208T150338Z-validation-close-linux-x86_64.jsonl.xz`, 1,062 cell rows, 0 broken; the `runner` subset green (run 48143337834)
- [x] Regret against the best measured plan, steps across budgets and the gap to the best known implementation are recorded per cell; each large regret or step is an open issue with its cause — moved: ADR 0030, amended by PR #829, puts regret, steps and the gap per cell in the `timing` subset of the measurement window, which {{#f2-99-close}} holds
- [x] Every `.eg` byte decision of {{#m2-36-format-freeze}}'s list is taken and written into `docs/spec/` ({{#f1-15-eg-identity-and-results}}, {{#f1-05-graph-stats}}, {{#f1-02-result-model}}, {{#m1-17-chunked-hub-records}}, {{#m2-33-signed-integer-ids}}) — met: PRs #516, #540, #550, #528, #630
- [x] Every audit defect assigned to F1 is fixed with a test ({{#f1-10-defects}}, {{#f1-03-node-array}}, {{#f1-08-cli-planner}}) — met: PRs #555, #789, #551 and the CLI's
- [x] {{#f1-12-close}} closed: the matrix run for this exit, dogfood, cleanup, report `docs/reports/F1.md` — PR #826 (the report), PR #867 (the work area)
