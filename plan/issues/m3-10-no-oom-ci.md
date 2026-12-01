---
title: No-OOM guarantee tested on the product's sources, with a repeatable search
milestone: F2 · Engine on every machine
labels: type:infra, area:engine, P0, risk:medium, size:M, lab-evidence
---
**Goal.** The no-OOM promise is tested as the product runs: every operation through the planner, on the sources the product uses, with a search whose outcome is the same for the same commit and seed, and with every finding recorded as an issue.

**Context**
- **Built** (PR #251): `crates/everygraph-memtest`. A matrix of operation × graph × budget × regime in process under a counting allocator and in a `systemd-run` scope; the slope test of untracked heap against n; a hill-climbing search over generator parameters; per-phase maxima; the budget-boundary search against the declared minimum; failing the k-th reservation. Job `no-oom` in `ci.yml`, nightly on a GitHub-hosted runner.
- Its "Streamed" runs the product's compressed stream, read from the graph file by positional reads, since {{#f0-01-sources}}. Its "mapped" runs plan while the command line does not (`crates/everygraph-memtest/src/ops.rs`; audit D-09).
- The nightly search failed on 2026-11-27 and 11-28 and passed on 11-29, all at commit 3ca779a7, with a fixed seed: the check is not repeatable. Its findings had no issue (audit D-02, note 5). They are now {{#f2-12-dictionary-untracked-heap}} and {{#f2-13-small-untracked-slopes}}.
- Estimates of memory must be monotone in the budget; checking it needs no timing (review r7 T3; `docs/research/review-2026-12/r7-trust/experiments/e4a.md`: monotone over 48,384 steps).
- REPORT § 8.2: every refusal names a smallest budget, and that budget then runs.

**Design.** Keep the built suite; change what it runs and how it reports. Production practice: SQLite and DuckDB run their memory-limit tests through the public entry points, not internal objects.
- Operations come from the registry ({{#f1-01-engine-registry}}) and run through planner v2 and the executor, on the product sources (compressed mapped, streamed buffered, streamed direct, with a resident share; raw; view).
- The search is repeatable: its randomness comes only from the seed; wall time and thread interleaving do not steer it; a nightly finding is written as a recipe in `everygraph_memtest::graphs` and opens an issue.
- Scopes run at `MemoryMax = budget` with no slack, once the reserve rule of {{#m2-19-allocator-policy}} is in. That is the Linux guarantee of promise 2 (ADR 0031).
- On the macOS and Windows runners no limit can be enforced: the same operations run and the suite records the process's peak (resident on macOS, commit charge on Windows) beside the ledger's; a peak above the budget by more than the reserve opens an issue.
- Several graphs and concurrent calls in one process share the one ledger of {{#m2-19-allocator-policy}}: one case of the suite runs two operations at once in one process under one budget.

**Acceptance criteria**
- [ ] Every registry operation runs in the suite through the planner on every source it supports, including the streamed direct source, the resident share of {{#f2-01-read-mode-residency}} and the active-list reads of {{#f2-15-frontier-out-of-core}}.
- [ ] The same commit and seed give the same search outcome on two runs (a test runs the CI search twice).
- [ ] Each nightly finding is replayed by CI from its recipe at three sizes.
- [ ] For each operation and graph of the corpus, the smallest budget named by a refusal runs to completion (a test).
- [ ] Memory estimates are monotone in the budget for every operation, on the corpus and on the statistics of the matrix graphs (an estimate-only test, no timing).
- [ ] The cgroup monitor of {{#f2-21-cgroup-monitor}} runs in every scope; the tracer's Leiden case that thrashed under 16 GiB is a case of the matrix.
- [ ] The macOS and Windows jobs record process peaks beside ledger peaks for every operation; two concurrent operations in one process stay within one budget (Linux, under `MemoryMax`).
- [ ] Tier-2 real graphs run in the nightly matrix (fetched by the job, or a datasets cache).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-07-planner-v2}}, {{#m2-19-allocator-policy}}, {{#f2-21-cgroup-monitor}}, {{#f2-01-read-mode-residency}}
