---
title: F2 epic: engine on every machine
milestone: F2 · Engine on every machine
labels: type:epic, area:engine, P0
---
Tracking issue for milestone F2 (`docs/research/review-2026-12/REPORT.md` § 9.1, item 2).

**Goal.** Every 0.1 kernel runs inside any feasible budget, on any machine, with the same bits, and uses the budget smoothly. Out of core, the engine reads in the read mode the plan chooses for each run (direct or buffered, {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}), runs frontier kernels by active-list reads chosen per level by bytes ({{#f2-15-frontier-out-of-core}}), and with direct reads fills the leftover budget with resident data unless the rates measured during the run show it gains nothing ({{#f2-14-planner-adaptation}}). Every kernel that exists reaches the command line and Python. Each kernel has a recorded like-for-like comparison with the best known implementation. F2 ends with an unfrozen pre-release of the engine, the command line and Python ({{#f2-98-pre-release}}).

**Starts when** F1 has the registry, the sealed source with read modes, the per-node array and planner v2 ({{#f1-01-engine-registry}}, {{#f1-03-node-array}}, {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}). Issues with no F1 dependency may start earlier where their files do not overlap F0 or F1 work: the oracle's certificates ({{#m3-16-metamorphic-oracle}}) are in the first ready set.

**Issues**
- Reads and residency, in this order (one owner of the compressed stream at a time): {{#f2-16-result-hints}}, {{#f2-11-pass-counts}}, {{#f1-13-ledger-reclaim}}, {{#f2-01-read-mode-residency}}, {{#f2-14-planner-adaptation}}, {{#f2-02-directed-streams}}, {{#m7-11-stream-list-part}}
- Frontier kernels out of core: {{#f2-04-bfs-parents}}, {{#f2-40-frontier-per-level-cost}}, {{#f2-15-frontier-out-of-core}}, {{#f2-03-streamed-kcore}}
- Kernels: {{#m3-08-triangles}}, {{#m4-09-label-propagation}}, {{#f2-05-kernel-gaps}}
- Exposure: {{#f2-07-expose-kernels}}, {{#f2-39-one-declaration-per-operation}}, {{#f2-44-progress-and-stop-checks}} (progress and stops in every phase)
- Memory guarantee: {{#m3-10-no-oom-ci}}, {{#f2-21-cgroup-monitor}}, {{#f2-12-dictionary-untracked-heap}}, {{#f2-13-small-untracked-slopes}}, {{#m3-28-ingest-first-pass}}, {{#m3-32-kernel-memory-bounds}}, {{#m3-30-thrashing-refusal}}
- Identical results and correct results: {{#m3-11-determinism-ci}}, {{#m3-16-metamorphic-oracle}}, {{#f2-10-exactsum-cost}}
- Measurement: {{#m3-12-perf-tracking}}, {{#m3-33-harness-iteration-level}}, {{#m7-08-query-performance}}, {{#f2-18-matrix-extensions}}, {{#f2-42-planner-evidence}}, {{#f2-45-bvgraph-import}} (the LAW web graphs for the matrix)
- Ingest: {{#f2-41-dictionary-leftovers}}, {{#f2-06-ingest-product}} (P0: the `.eg` freeze waits for its measurement)
- Packages and the pre-release: {{#m6-02-wheels}}, {{#f2-98-pre-release}}
- Process: {{#f2-46-process-register-and-status}}
- Hygiene: {{#f2-08-supply-chain}}, {{#f2-09-unsafe-review}}, {{#m3-21-flaky-heap-test}}, {{#m2-29-fault-injection-io}}, {{#m2-30-fuzz-ci}}, {{#f2-35-node-array-one-allocation}}
- Close: {{#f2-99-close}}

**Exit criteria.** No numeric bars (REPORT § 8.2).
- [ ] The guarantees hold for every 0.1 kernel in every cell of the validation subset ({{#f1-09-validation-matrix}}), on this host restricted and on the GitHub-hosted Linux, macOS and Windows runners: no OOM; every refusal names a smallest budget, and that budget then runs; the same bits on every machine, budget and thread count; memory estimates monotone in the budget.
- [ ] Every 0.1 kernel runs on a graph of more than 2^27 nodes inside a budget.
- [ ] Every 0.1 kernel has an official like-for-like comparison with the best known implementation ({{#m3-12-perf-tracking}}). Each gap is recorded with its cause and an issue.
- [ ] The regret of the planner's choices and the steps across budgets are recorded on the matrix; each large regret or step has an issue.
- [ ] The certificates catch the wrong outputs of the review's r7 E3, and the paired-round gate runs on benchmark changes.
- [ ] BFS, SSSP and k-core run out of core on a road graph whose data part does not fit, with the in-memory bits ({{#f2-15-frontier-out-of-core}}).
- [ ] The pre-release is published, formats and names marked as not frozen ({{#f2-98-pre-release}}).
- [ ] {{#f2-99-close}}: dogfood pass, cleanup and simplification pass, official window, report.
