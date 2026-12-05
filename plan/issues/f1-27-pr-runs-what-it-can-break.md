---
title: A pull request runs every job its change can break
milestone: F1 · Foundations
labels: type:infra, area:foundations, P1, risk:low, size:M
---
**Goal.** A pull request that passes CI does not turn `main` red. The jobs a pull request runs follow from what its change can reach, not from a list of paths kept by hand, and the required set holds no test that depends on timing.

**Context**
- `main` was red in 16 of 57 push runs during F0: 11 runs in a row on 2026-12-01 06:02–09:05 UTC (#524 to #545, ten merges onto a red `main`; the first fix, #542, was itself red), then Miri after #548, macOS after #594, #596 and #597, and #600, a timing test that no issue named (F0 retrospective, finding 3).
- The cause is structural. `.github/scripts/ci_changes.py` switches conditional jobs on from hand-listed path prefixes (CONTRIBUTING.md "CI", the table of jobs per change), while a push to `main` runs everything. A change in a crate that a listed crate builds on, or a platform job limited to five crates on a pull request, passes on the pull request and fails on `main`.
- `ci.yml` ignores every `*.md` change. PR #599 changed only the CLI's golden transcripts (`crates/everygraph-cli/tests/golden/*.md`) and got no `ci-ok` at all. This issue takes that criterion from {{#f2-27-pr-ci-under-15-minutes}} (its first criterion).
- Timing-dependent tests that failed on `main` or under load: `the_rate_limiter_reads_every_byte_once_at_the_rate_it_is_given` (#600) and the stopped-read tests; {{#f1-21-stopped-read-leaves-nothing}} (PR #636) made them deterministic. This issue finds any other. Not done when #588 closed (review of PR #637, SHOULD 5; PR #644 ran only the ledger test 50 of 50): `everygraph-memtest::no_oom untracked_heap_does_not_grow_with_the_graph`, the test that first failed under load, run 50 times under full load.

**Design.** Production practice first: read how large Rust workspaces choose CI jobs from a change, and cite it in the pull request.
- `ci_changes.py` reads `cargo metadata` and maps each changed file to its crate, then to every crate that depends on it (the reverse dependency closure). Each conditional job states the crates it tests; it runs when the closure meets them. The platforms job runs on the crates of the closure, not on a fixed five.
- Paths that are not crates (tools, scripts, test data, oracle inputs) keep an explicit list, checked by a test that every tracked file maps to a job or to "no job".
- A test whose verdict depends on timing leaves the required set: it is fixed to be deterministic, or it moves to a nextest group that runs nightly and reports through {{#f1-26-scheduled-failures-seen}}, with an open issue (CONTRIBUTING.md "CI", rule 8).

PR #622 ({{#f2-27-pr-ci-under-15-minutes}}) added path lists for the `gate` and `mutants` jobs to `ci_changes.py`; this issue folds them into the dependency closure.

**Acceptance criteria**
- [ ] `ci_changes.py` picks jobs from the crate dependency closure; a test feeds it a change in each workspace crate and checks that every job whose crates are in the closure runs.
- [ ] A pull request that changes only test inputs written as Markdown (the CLI's `tests/golden/*.md`) runs the CI workflow (moved from {{#f2-27-pr-ci-under-15-minutes}}).
- [ ] No timing-dependent test is in the required set: a search of the tests for wall-clock margins and sleeps, each one made deterministic or quarantined with its issue.
- [ ] Replayed on the pull requests that turned `main` red in F0 (#524 to #545, #548, #594, #596, #597, #600): the new selection runs the job that failed on `main`, or the reason it could not is stated.
- [ ] CONTRIBUTING.md "CI" describes the selection; its table of paths per job is replaced by the rule.

**Depends on** {{#f2-27-pr-ci-under-15-minutes}}
