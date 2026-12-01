---
title: The drift the sweeps keep finding is caught at merge time
milestone: F0 · Rework to the new design
labels: type:infra, area:foundations, P1, risk:low, size:S
---
**Goal.** The three kinds of drift that every sweep finds fail a check on the pull request that causes them, instead of waiting for the next sweep.

**Context.** The sweeps of 2026-12-01 (#523, #544) found the same drift each time:
- closed issues cited in source code: `TODO(#N)` tags and user-facing messages ("#169 lifts this limit") keep naming an issue after it closes, because `docs/tools/check_adrs.py` checks documents but not source code;
- line numbers in issue bodies ("l." and a number after a file name) go stale after every refactor;
- the CI tables in CONTRIBUTING.md miss new workflow files.

**Design.** Extend the existing checks, as production repositories do with link checkers and doc linters in CI: `check_adrs.py` (or a sibling tool in the docs workflow) also scans `crates/`, `tools/` and `bench/` for `TODO(#N)`, `#N` in string literals and `issues/N` links, and fails when N is closed and no open issue is named; a check fails when an open issue body under `plan/issues/` cites a line number in a source file (cite the item instead); a check compares the workflow files under `.github/workflows/` with the rows of CONTRIBUTING.md's CI tables.

**Acceptance criteria**
- [ ] Each of the three checks fails on a planted example and passes on main (tests or a demo in the PR).
- [ ] The docs workflow runs them on every pull request.

**Depends on** {{#f0-09-lab}}
