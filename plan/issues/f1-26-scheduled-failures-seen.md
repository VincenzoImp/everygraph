---
title: A failed scheduled run opens an issue, and a killed run writes a record
milestone: F1 · Foundations
labels: type:infra, area:foundations, P0, risk:low, size:M
---
**Goal.** No failure of a scheduled or hand-started run waits for a reader. Every scheduled job opens or updates a GitHub issue when it fails, and a run that the runner or the kernel kills still leaves a record that the summary counts.

**Context**
- The nightly no-OOM job (`ci.yml`, "no-OOM, nightly sizes") was red on `main` from 2026-12-01 (run 46754306072) and again on 12-03 and 12-04, caused by PR #546. Nothing told anyone: the fix sat on a local branch, and two pull requests merged over the red job. A nightly run was already red on 11-26..28, so red read as normal (F0 retrospective, finding 1; `docs/reports/F0.md`).
- The sweep of PR #591 found a real fuzz failure that nobody had read.
- Today a run the kernel kills writes no record, so the nightly summary undercounts failures (found in PR #570).
- `determinism.yml` already does this for its own run: a `report` job opens an issue, or comments on the open one, when a scheduled run fails. The other scheduled jobs do not.
- The nightly `corpus` job of `fuzz.yml` pushes a new branch `fuzz-corpus-RUN` every night with 4,400–6,000 new files (`git diff --shortstat origin/main...origin/fuzz-corpus-47510629917`: 4,563 files). The new corpus is shrunk with `cmin` on its own, not against the committed corpus, so most entries add no coverage. The repository setting refuses the pull request, so the branches pile up unmerged.
- This issue takes two criteria from other issues: the killed-run record from {{#f2-21-cgroup-monitor}} (its first criterion) and the issue on a failed nightly from {{#f2-27-pr-ci-under-15-minutes}} (its third criterion), widened to every scheduled job.

**Design.** One reusable step (a composite action or a small script under `.github/scripts/`) that every scheduled workflow calls in a last job with `if: failure()`. It finds the open issue titled after the workflow and job, and comments on it, or opens one, with the run link, the commit and the failing input when there is one (a fuzz crash, a no-OOM record, a matrix cell). `determinism.yml`'s `report` job moves to it. The parent of a run in the no-OOM suite and the matrix writes the killed run's record from the child's exit status and the cgroup's `memory.events`.

**Acceptance criteria**
- [x] Every scheduled or nightly job opens or updates one GitHub issue when it fails: the nightly `ci.yml` run (the no-OOM job included), `fuzz.yml` (with the failing input), `mutants.yml` when it runs on a schedule, `matrix.yml`, `determinism.yml`. A test run on a branch with a job made to fail shows the issue opened, and a second failure commented on it.
- [x] A run the kernel or the runner kills still writes a record (the parent writes it from the child's exit status and the cgroup's `memory.events`), and the nightly summary counts it as a failure (moved from {{#f2-21-cgroup-monitor}}).
- [x] A failed nightly fuzz or matrix run opens (or updates) a GitHub issue with its failing input (moved from {{#f2-27-pr-ci-under-15-minutes}}).
- [x] The nightly fuzz `corpus` job keeps only entries that add coverage over the committed corpus (`cmin` over the committed and the new entries, then it commits the difference), updates one standing branch and pull request instead of one branch per night, and deletes its branch when nothing is new.
- [x] A job that is red for a known, tracked cause is red only for a new break: the matrix report keeps a list of known broken cells, each with its issue, and fails only on a cell outside it (moved from {{#f2-28-macos-small-budgets}}: on PR #616 the runner matrix was red on 19 macOS cells of PageRank and WCC at small budgets, the same cause on every run since 2026-12-01).
- [x] CONTRIBUTING.md "CI" says which jobs report and where.

**Depends on** nothing.
