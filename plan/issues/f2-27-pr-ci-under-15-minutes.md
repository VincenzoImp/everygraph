---
title: Pull-request CI under 15 minutes, with no run that only waits
milestone: F1 · Foundations
labels: type:infra, area:foundations, P1, risk:low, size:M
---
**Goal.** A pull request gets its required verdict in under 15 minutes (CLAUDE.md § 6), and advisory jobs do not queue required ones.

**Context.** The first work of F1: it touches no product file, and every pull request after it pays less (F0 retrospective, finding 4: PR CI took 17–27 minutes in the bodies of #600–#602). The sweep of 2026-12-01 (PR #571) measured the last 60 runs: PR CI median 16.8 min, 22 of 28 green runs over 15; pushes to `main` median 24.6 min. The critical path is lint (1) → build (~9.6, of which `nextest archive` 7.9: every workspace crate recompiles each run) → test (~4.5). The longest tests: `kernels_give_the_same_bits_everywhere` (142 s), `untracked_heap_does_not_grow_with_the_graph` (85 s), `ratio_intervals_cover_the_true_ratio` (66 s), `leiden_gives_the_same_bits_everywhere` (63 s). Advisory jobs (fuzz campaign, mutants) cost about 80 runner-minutes per PR and queue under the 20-job cap (worst queue 10.5 min). The validation matrix costs about 110 runner-minutes a run; 19 of 31 runs were cancelled.

**Design.** Production CI practice first (rust-lang/rust, tokio: a compiler cache in CI, test groups, path filters for expensive advisory jobs).
- A compiler cache for the build job (sccache with the GitHub Actions cache backend), measured against today's `rust-cache`.
- The long tests split or put in a nextest test group that runs beside the others.
- The fuzz campaign runs only when the format or ingest crates change; mutants only on the crates a PR touches.
- The matrix does not start for a push that a newer push will cancel.
- uv 0.11 → 0.13, checked first on the oracle job; cargo-deny also sees the dev-dependencies of the CLI and the engine (their licences are unchecked today).

**Acceptance criteria** (the run of CI for Markdown test inputs moved to {{#f1-27-pr-runs-what-it-can-break}}; the issue opened by a failed nightly run moved to {{#f1-26-scheduled-failures-seen}})
- [x] The paired-round gate has no case that flags unrelated pull requests: `web-google/wcc/t4` was flagged 1.030× slower on PRs #590 and #592, whose changes do not touch it, while a 30-pair local A/B shows no change; find why (runner noise for that case, too few rounds) and fix it.
- [x] Median PR CI under 15 minutes over 20 runs after the change, worst case stated; the table of PR #571 re-measured. — obsolete: pull requests get no hosted run (PR #665); test speed is {{#m3-34-test-compile-weight}}'s (audit of 2026-12-07)
- [x] No required job waits in the queue behind an advisory job of the same PR. — obsolete: pull requests get no hosted run (PR #665) (audit of 2026-12-07)
- [x] cargo-deny reports on every dependency, dev-dependencies included.
