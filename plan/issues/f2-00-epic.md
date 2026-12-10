---
title: F2 epic: engine on every machine
milestone: F2 · Engine on every machine
labels: type:epic, area:engine, P0
---
Tracking issue for milestone F2 (`docs/research/review-2026-12/REPORT.md` § 9.1, item 2).

**Goal.** Every 0.1 kernel runs inside any feasible budget, on any machine, with the same bits, and uses the budget smoothly. Out of core, the engine reads in the read mode the plan chooses for each run (direct or buffered, {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}), runs frontier kernels by active-list reads chosen per level by bytes ({{#f2-15-frontier-out-of-core}}), and with direct reads fills the leftover budget with resident data unless the rates measured during the run show it gains nothing ({{#f2-14-planner-adaptation}}). Every kernel that exists reaches the command line and Python. Each kernel has a recorded like-for-like comparison with the best known implementation. F2 ends with an unfrozen pre-release of the engine, the command line and Python ({{#f2-98-pre-release}}).

**Starts when** F1 closes ({{#f1-12-close}}); F1's registry, sealed source, per-node array and planner v2 are built ({{#f1-01-engine-registry}}, {{#f1-03-node-array}}, {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}).

**Issues.** The order of the work, lane by lane, is `docs/ROADMAP.md`, "F2's lanes"; this list groups the issues by what they deliver.
- First, the correctness findings of the F1 close (`correctness`, listed first by `plan/next.py`): {{#f2-13-small-untracked-slopes}} (the streamed window's memory), {{#f2-48-reports-say-what-ran}} (a build as a cell, the system in each record), {{#f2-49-refusal-words}} (the figures a refusal prints). The memory work goes in the order of ADR 0035: {{#f2-48-reports-say-what-ran}}, then {{#f2-57-reserve-counts-what-the-plan-holds}} (the reserve counts what a plan holds, for a run and a build, and a run under a tight limit checks it), then {{#f2-13-small-untracked-slopes}}; {{#f2-58-default-budget-holds}} beside them; {{#f2-21-cgroup-monitor}} after {{#f2-44-progress-and-stop-checks}}
- Reads and residency (one owner of the compressed stream at a time): {{#f2-11-pass-counts}}, {{#f1-13-ledger-reclaim}}, {{#f2-01-read-mode-residency}}, {{#f2-14-planner-adaptation}}, {{#f2-02-directed-streams}}, {{#m7-11-stream-list-part}}, {{#f2-31-read-advice}}
- Frontier kernels out of core: {{#f2-15-frontier-out-of-core}}, {{#f2-03-streamed-kcore}}, {{#f2-40-frontier-per-level-cost}}
- Kernels: {{#m4-09-label-propagation}}, {{#f2-05-kernel-gaps}}, {{#f2-54-connectivity-gaps}}
- Exposure: {{#f2-30-representations-by-declaration}}, {{#f2-39-one-declaration-per-operation}}, {{#f2-07-expose-kernels}}, {{#f2-56-queries-and-views-exposed}}, {{#f2-44-progress-and-stop-checks}} (progress and stops in every phase), {{#f2-53-dogfood-friction}}
- Memory guarantee: {{#f2-57-reserve-counts-what-the-plan-holds}}, {{#m3-10-no-oom-ci}}, {{#f2-21-cgroup-monitor}}, {{#m3-32-kernel-memory-bounds}}, {{#f2-51-bounds-audited}}, {{#m3-30-thrashing-refusal}}, {{#f2-36-written-pages-leftovers}}, {{#f2-35-node-array-one-allocation}}
- Identical results and correct results: {{#m3-11-determinism-ci}}, {{#f2-17-relations-at-scale}}
- Measurement: {{#f2-58-default-budget-holds}}, {{#f2-42-planner-evidence}}, {{#f2-50-representation-measurements}}, {{#f2-18-matrix-extensions}}, {{#f2-45-bvgraph-import}} (the LAW web graphs for the matrix), {{#m7-08-query-performance}}
- Ingest: {{#f2-41-dictionary-leftovers}}, {{#f2-52-ingest-buffers-reserved}}, {{#m2-06-parquet-reader}}, {{#f2-06-ingest-product}} (P0: the `.eg` freeze waits for its measurement); beside them {{#f2-47-identifier-sketch-per-bin}}, {{#f2-43-parquet-arrow-rest}}, {{#f2-55-property-columns-round-trip}}, {{#f2-37-signed-ids-leftovers}}, {{#m2-14-verify}}, {{#f1-30-ids-mutation-audit}} (after the ingest code settles)
- Packages and the pre-release: {{#m6-02-wheels}}, {{#f2-98-pre-release}}
- Process and design: {{#f2-46-process-register-and-status}}, {{#f2-26-architecture-review}}
- Hygiene: {{#f2-09-unsafe-review}}
- Merged on 2026-12-08, each file says where its scope went: {{#f2-10-exactsum-cost}}, {{#f2-16-result-hints}}, {{#f2-19-prefix-decode-pieces}}, {{#f2-23-dictionary-read-errors}}, {{#f2-34-f0-close-leftovers}}, {{#f2-38-verify-hash-buffers-reserved}}; and F1's leftovers {{#f1-25-cli-python-shared-pieces}}, {{#f1-33-nightly-no-oom-green}}, {{#f1-36-planner-v2-leftovers}}, {{#f1-37-explain-preview-gaps}}, {{#f1-39-ingest-holds-what-it-plans}}
- Close: {{#f2-99-close}}

**Exit criteria.** No numeric bars (REPORT § 8.2).
- [ ] The guarantees hold for every 0.1 kernel in every cell of the validation subset ({{#f1-09-validation-matrix}}), on this host restricted and on the GitHub-hosted Linux, macOS and Windows runners: no OOM; every refusal names a smallest budget, and that budget then runs; the same bits on every machine, budget and thread count; memory estimates monotone in the budget.
- [ ] Every 0.1 kernel runs on a graph of more than 2^27 nodes inside a budget.
- [ ] Every 0.1 kernel has an official like-for-like comparison with the best known implementation ({{#m3-12-perf-tracking}}). Each gap is recorded with its cause and an issue.
- [ ] The regret of the planner's choices and the steps across budgets are recorded on the matrix; each large regret or step has an issue.
- [ ] The certificates catch the wrong outputs of the review's r7 E3, and the paired-round gate runs on benchmark changes.
- [ ] BFS, SSSP and k-core run out of core on a road graph whose data part does not fit, with the in-memory bits ({{#f2-15-frontier-out-of-core}}).
- [ ] The pre-release is published, formats and names marked as not frozen ({{#f2-98-pre-release}}).
- [ ] {{#f2-99-close}}: the steps of `CLAUDE.md` § 10 and the report.
