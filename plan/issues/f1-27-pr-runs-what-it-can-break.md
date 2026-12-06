---
title: A merge runs every check its change can break, and no required test depends on timing
milestone: F1 · Foundations
labels: type:infra, area:foundations, P1, risk:low, size:S
---
**Goal.** A merge that passes `tools/merge.sh` does not turn `dev` red: the local gate and the hosted run on `dev` run every check the change can break, and the required set holds no test that depends on timing.

**Context**
- During F0, `main` was red in 16 of 57 push runs, mostly because pull requests ran a subset of the jobs chosen by hand-listed paths (F0 retrospective, finding 3). That selection is gone: a pull request now enters `dev` only through `tools/merge.sh`, which runs `tools/gate.sh full` on the merge result (with `--oracle` when the batch changes a file under `crates/`, PR #708), and the hosted CI runs every job on each push to `dev` (CLAUDE.md § 2 and § 4; CONTRIBUTING.md "CI", rule 5).
- Two gaps are left. `ci.yml` ignores every `**.md` change on a push (`paths-ignore`), so a change of only the CLI's golden transcripts (`crates/everygraph-cli/tests/golden/*.md`) starts no hosted run: PR #599 got none. This criterion came from {{#f2-27-pr-ci-under-15-minutes}}.
- Timing-dependent tests failed on `main` or under load: `the_rate_limiter_reads_every_byte_once_at_the_rate_it_is_given` (#600) and the stopped-read tests; {{#f1-21-stopped-read-leaves-nothing}} (PR #636) made them deterministic. This issue finds any other. Not done when #588 closed (review of PR #637, SHOULD 5; PR #644 ran only the ledger test 50 of 50): `everygraph-memtest::no_oom untracked_heap_does_not_grow_with_the_graph`, the test that first failed under load, run 50 times under full load.

**Design.** A test whose verdict depends on timing leaves the required set: it is fixed to be deterministic, or it moves to a nextest group that runs nightly and reports through {{#f1-26-scheduled-failures-seen}}, with an open issue (CONTRIBUTING.md "CI", rule 8). The `paths-ignore` of `ci.yml` keeps ignoring documents, but not Markdown files that tests read.

**Acceptance criteria**
- [x] A push to `dev` that changes only test inputs written as Markdown (the CLI's `tests/golden/*.md`) runs the CI workflow (moved from {{#f2-27-pr-ci-under-15-minutes}}).
- [x] No timing-dependent test is in the required set or in `tools/gate.sh full`: a search of the tests for wall-clock margins and sleeps, each one made deterministic or quarantined with its issue.
- [x] Gates on one host do not oversubscribe it: `tools/gate.sh full` takes a host-wide lock for its test steps (nextest, the oracle), or bounds their threads, so that three gates at once queue instead of driving the load average to 150 (seen 2026-12-06: the merge gate and two workers' gates at once, each nextest on every core)
- [x] `tools/merge.sh` does not run the full gate again on a tree that a full gate already found green with the flags it needs (`tools/green_tree.sh`, PR #716)

**Depends on** {{#f2-27-pr-ci-under-15-minutes}}
