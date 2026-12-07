---
title: F1 close: dogfood, simplification pass, mutation audit, report
milestone: F1 · Foundations
labels: type:infra, area:foundations, P0, risk:low, size:L
---
**Goal.** F1 ends as every milestone does (`docs/WORKER.md` § 3, CLAUDE.md § 10): the validation-matrix run that F1's exit criteria name, a dogfood pass, a cleanup and simplification pass, a mutation audit of the code F1 changed, the official window if a number is published, and the report.

**Context**
- REPORT § 9.1: each milestone ends with the dogfood pass, a cleanup and simplification pass (§ 6.13), the official window and the report.
- F1 changes what users see: the CLI through the planner, `explain` without seconds, the registry-derived interfaces, the result model. The dogfood pass checks them from the outside.
- The milestone-close issues of M2 and M3 (#200, #255) are merged into the F0 and F1 closes.

**Design**
- **Matrix run for the exit:** the validation subset of {{#f1-09-validation-matrix}}, on this host restricted and on the free GitHub runners, on the commit that closes F1. Its result files are the evidence of the exit criteria of {{#f1-00-epic}} (guarantees per cell; regret, steps and gaps recorded). Each failed guarantee is fixed before the close; each large regret or step is an open issue.
- **Dogfood:** an agent uses the CLI and Python as a user would, on real datasets of the validation subset and the stories of `docs/api-sketch.md` that F1 makes possible (Stories 2 and 8 at least), and files each problem as an issue.
- **Cleanup and simplification:** `cargo machete`; public items with no caller; duplicated helpers; for each module F1 added or changed, one line: can it be smaller, with fewer types or variants? Each "yes" fixed here or filed.
- **Mutation audit** of the engine, host, cli and py crates and of the registry entries (`entry.rs` of each operation), in the way {{#f0-10-tests}} audits core, io, format and ingest, with format's real gaps as {{#f1-29-verifier-and-resume-checks-tested}} leaves them: each surviving mutant killed or explained, tests that no mutant makes fail rewritten or removed, tests moved to where `docs/WORKER.md` § 3 says. The kernels, `cost.rs` and `ids/` are audited after F2 rewrites them ({{#m3-32-kernel-memory-bounds}}, {{#f2-39-one-declaration-per-operation}}, {{#f1-30-ids-mutation-audit}}).
- **Official window:** only for numbers that go where `docs/WORKER.md` § 1 requires an official run. F1's exit is on guarantees and in-job ratios, so the window may be empty; the report says so.
- **Report** `docs/reports/F1.md`: each exit criterion of {{#f1-00-epic}} with its evidence; what slipped and why; decisions changed; source and test lines per crate.

**Acceptance criteria**
- [ ] A retrospective by Fable at high effort over F1 (design, code and process: what was built badly or could be done better); each finding fixed or filed as an issue.
- [ ] **A reorganization of the whole project, after every other F1 issue and before the report:** crate boundaries, modules, files and functions laid out for the code as it is now (the hot large files of the process directive split, duplicated helpers merged; names of crates, modules, functions and tests made clear, a test's name saying the property it checks; imports and visibility as narrow as the code needs), pure moves first in their own commits. The product does not change: the golden transcripts and the oracle results stay byte-identical, and the mutation score of each crate does not fall. The plan of the pass comes from the Fable retrospective (first box) and is done as lane pull requests
- [ ] **Fewer tests, stronger ones:** each crate's tests reviewed; tests that check the same thing merged into a table or a property test; tests that no mutant makes fail rewritten or removed. Line coverage (`cargo llvm-cov`) and the mutation kill rate are not lower after than before; test lines, test count and `tools/gate.sh full` time per crate are recorded before and after in the report
- [ ] **Every kernel against a reference on random graphs:** a property test or a fuzz target per registry operation compares its result with a plain reference on random small graphs of every shape the registry accepts (directed and undirected, weighted, self-loops, multi-edges, isolated nodes, one node, no edge); today only some kernels have one (degrees, scc, triangles, the metamorphic relations)
- [ ] **A review of the process, from F1's evidence:** CI and CD (which job runs where and when, its time and what it found in F1; jobs that never found anything merged or dropped), the merge, pull request and review rules (the one-lane experiment of 2026-12-07: time to merge, rounds, must-fixes and tokens against the small pull requests before it), the model and effort per task (what Fable found that Opus missed, and the cost), and the rule files (`CLAUDE.md`, `docs/WORKER.md`, `.claude/agents/`, `CONTRIBUTING.md`, the process directive): each rule that did not pay is removed, each repeated slowdown gets its cause removed, and the files are reorganized so that each rule is in one place
- [ ] The matrix result files under `bench/results/matrix/`, cited by the report for each exit criterion
- [ ] The dogfood issues filed, linked from the report
- [ ] `cargo machete` and the unused-public-item check report nothing for product crates
- [ ] The `missed.txt` of each audited crate, each mutant killed or explained
- [ ] Every issue of F1 closed with its evidence, or its leftover in a named open issue
- [ ] `docs/reports/F1.md` merged
- [ ] A full mutant run of `everygraph-format` completes (`gh workflow run mutants.yml -f package=everygraph-format`), its `missed.txt` in the pull request: each survivor that lowers a reservation killed by a test, each other killed or explained; the run's time recorded against the mutants job's limit (left by #610 and #611: every full run so far was cancelled)
- [ ] The nine survivors of the full mutant run of format that lower a reservation by a small constant (the group term of `pass_bytes`, two `STATS_HEAP_BYTES` variants; PR #773's `missed.txt`) are killed by a test at the bound's edge
- [ ] The hosted full mutant run finishes: 16 shards, a memory limit per test, results uploaded even when a shard fails (PR #773: about 45 s a mutant on a hosted runner, 3,568 mutants in format)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-03-node-array}}, {{#f1-04-source-seal}}, {{#f1-05-graph-stats}}, {{#f1-06-measured-rates}}, {{#f1-07-planner-v2}}, {{#f1-34-explain}}, {{#f1-35-ingest-planner}}, {{#f1-39-ingest-holds-what-it-plans}}, {{#f1-36-planner-v2-leftovers}}, {{#f1-08-cli-planner}}, {{#f1-09-validation-matrix}}, {{#f1-10-defects}}, {{#f1-11-plan-hygiene}}, {{#m1-10-graph-families}}, {{#m1-17-chunked-hub-records}}, {{#m2-18-portability-lint-shared}}, {{#m2-33-signed-integer-ids}}, {{#m2-19-allocator-policy}}, {{#m3-34-test-compile-weight}}, {{#f1-14-python-from-registry}}, {{#f1-15-eg-identity-and-results}}, {{#f2-29-tight-registry-bounds}}, {{#f1-26-scheduled-failures-seen}}, {{#f1-29-verifier-and-resume-checks-tested}}, {{#f1-33-nightly-no-oom-green}}, {{#f1-25-cli-python-shared-pieces}}, {{#f1-37-explain-preview-gaps}}, {{#f1-38-size-rounding}}, {{#f1-27-pr-runs-what-it-can-break}}, {{#f2-28-macos-small-budgets}}
