---
title: F5 close: dogfood, cleanup and simplification pass, official window, report
milestone: F5 · Packages and v0.1 launch
labels: type:infra, area:foundations, P0, risk:low, size:M
---
**Goal.** Close F5 as every milestone closes (CLAUDE.md § 6, § 10), and leave 0.1 with no unused or duplicated code.

**Context**
- REPORT § 6.13: a simplification pass runs at the end of every milestone and asks of each module whether it can be smaller, with fewer types or variants, without losing a needed feature. The 0.1 exit asks that F0 is closed and that the last pass found no unused or duplicated code (REPORT § 9.1).
- The dogfood pass uses the product as a user would, through the CLI and Python, on real datasets and the stories of `docs/api-sketch.md`.

**Design**
- Dogfood: an agent installs the release-candidate wheel in a clean environment on this host and on one runner per OS, runs the 0.1 stories and the quickstart, and files each problem as an issue.
- Cleanup: `cargo machete`, dead-code lints, a check for unused public items (rustdoc JSON or `cargo public-api` against uses), duplicated helpers, leftover branches and scratch; `cargo-mutants` on the crates changed in F5.
- Simplification pass: one agent, one pull request, module by module.
- Official window: the commands of {{#m8-03-public-benchmarks}} and {{#f5-04-v01-acceptance}} that need official numbers, run once on an idle machine (CLAUDE.md § 6, Measurements).
- Report: `docs/reports/F5.md` with each exit criterion of the epic, its result file, what slipped, decisions changed, source and test lines per crate.

**Acceptance criteria**
- [ ] Every dogfood finding is an issue (listed in the report).
- [ ] `cargo machete` and the unused-public-item check report nothing; no surviving mutant is left unexplained.
- [ ] The simplification pull request is merged, or the report says why nothing could be smaller.
- [ ] `docs/reports/F5.md` exists and every number in it names its result file.

**Depends on** {{#f5-04-v01-acceptance}}, {{#m8-03-public-benchmarks}}, {{#m8-02-docs-site}}, {{#m6-02-wheels}}, {{#f5-02-api-stability}}, {{#m6-03-arrow-interop}}
