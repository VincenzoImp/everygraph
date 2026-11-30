---
title: 0.2 close: dogfood, cleanup and simplification pass, official window, report
milestone: 0.2 · Queries and the live map
labels: type:infra, area:foundations, P1, risk:low, size:M
---
**Goal.** Close 0.2 as every milestone closes (CLAUDE.md § 6, § 10).

**Context**
- REPORT § 6.13: a simplification pass at the end of every milestone asks of each module whether it can be smaller, with fewer types or variants, without losing a needed feature.

**Design**
- Dogfood: an agent runs the ten user stories through the CLI, Python and the widget on real datasets and files each problem as an issue.
- Cleanup: `cargo machete`, dead-code lints, unused public items, duplicated helpers, leftover branches; `cargo-mutants` on the crates changed in 0.2.
- Simplification pass: one agent, one pull request.
- Official window for the numbers 0.2 publishes; the report `docs/reports/0.2.md` with each exit criterion, its result file, source and test lines per crate.

**Acceptance criteria**
- [ ] Every dogfood finding is an issue.
- [ ] `cargo machete` and the unused-public-item check report nothing; no surviving mutant left unexplained.
- [ ] The simplification pull request is merged, or the report says why nothing could be smaller.
- [ ] `docs/reports/0.2.md` exists and every number names its result file.

**Depends on** {{#m7-10-tutorials}}, {{#m5-10-jupyter-widget}}, {{#m5-08-live-mode}}, {{#m7-02-shortest-paths}}, {{#m7-03-ooc-queries}}, {{#m8-08-release}}
