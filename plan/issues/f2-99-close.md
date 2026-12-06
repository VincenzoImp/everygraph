---
title: F2 close: dogfood, simplification pass, official window, report
milestone: F2 · Engine on every machine
labels: type:infra, area:foundations, P0, risk:low, size:M
---
**Goal.** F2 ends as every milestone does (`docs/WORKER.md` § 3, CLAUDE.md § 10): a user's view of the product, a smaller code base, official numbers, and a report.

**Scope**
- [ ] **Dogfood pass.** An agent that did not write the code uses the command line and Python on real datasets of the validation matrix, under memory limits, following the user stories of `docs/api-sketch.md` as far as the product goes. Every wrong result, wrong message or awkward step becomes an issue file.
- [ ] **Cleanup and simplification pass** (REPORT § 6.13). For each module F2 touched: can it be smaller, with fewer types or variants, without losing a needed feature? No unused dependency (`cargo machete`), no unused public item, no duplicated helper; the `cargo mutants` audit, with tests that no mutant can fail rewritten or removed. One pull request.
- [ ] **Official window** (`docs/WORKER.md` § 2): the like-for-like comparisons of {{#m3-12-perf-tracking}} for every 0.1 kernel, in RAM and streamed, on a graph of each family (the commands are in the header of `bench/specs/references.toml`: validation, the timed cases of every graph, Friendster, `-march=native` against generic, the capacity curve on Friendster, and the order check consecutive against interleaved); the per-kernel comparison in `docs/FINDINGS.md`, beside its result file regenerated from them (`lab/m3-12-reference-runs/tables.py --best`); the runs of {{#f2-01-read-mode-residency}}, {{#f2-05-kernel-gaps}}, {{#f2-06-ingest-product}} and {{#m7-08-query-performance}} that need an official number. The coordinator runs the commands one at a time.
- [ ] **Report** `docs/reports/F2.md`: each exit criterion of {{#f2-00-epic}} with its evidence and result file; the guarantees per matrix cell; regret and steps; each gap to the best known implementation with its cause and issue; what slipped; decisions changed; source and test lines per crate.
- [ ] `docs/STATE.md` and `docs/ROADMAP.md` say what the report found.

**Acceptance criteria**
- [ ] The dogfood issues are filed, the cleanup pull request is merged, and the report is in `docs/reports/`.

**Depends on** {{#f2-01-read-mode-residency}}, {{#f2-02-directed-streams}}, {{#f2-03-streamed-kcore}}, {{#f2-04-bfs-parents}}, {{#f2-05-kernel-gaps}}, {{#f2-06-ingest-product}}, {{#f2-07-expose-kernels}}, {{#f2-11-pass-counts}}, {{#f2-12-dictionary-untracked-heap}}, {{#f1-13-ledger-reclaim}}, {{#f2-14-planner-adaptation}}, {{#f2-15-frontier-out-of-core}}, {{#f2-16-result-hints}}, {{#f2-98-pre-release}}, {{#m6-02-wheels}}, {{#m3-08-triangles}}, {{#m4-09-label-propagation}}, {{#m2-29-fault-injection-io}}, {{#m2-30-fuzz-ci}}, {{#m3-10-no-oom-ci}}, {{#m3-11-determinism-ci}}, {{#m3-12-perf-tracking}}, {{#m3-16-metamorphic-oracle}}, {{#m3-30-thrashing-refusal}}, {{#m3-32-kernel-memory-bounds}}, {{#f2-26-architecture-review}}, {{#f2-41-dictionary-leftovers}}, {{#f2-38-verify-hash-buffers-reserved}}, {{#f2-44-progress-and-stop-checks}}, {{#f2-18-matrix-extensions}}, {{#f2-42-planner-evidence}}
