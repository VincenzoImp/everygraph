---
title: F5 close: the milestone judged anew by the steps of CLAUDE.md § 10, and its report
milestone: F5 · Packages and v0.1 launch
labels: type:infra, area:foundations, P0, risk:low, size:L, later
---
**Goal.** F5 ends as every milestone does: this issue is done as the steps of `CLAUDE.md` § 10, and holds besides only the work that F5's close alone owns (the boxes after the first). 0.1 leaves with no unused or duplicated code (REPORT § 9.1).

**Acceptance criteria**
- [ ] The steps of `CLAUDE.md` § 10, each with its evidence in `docs/reports/F5.md`; the report also gives each exit criterion of the epic
- [ ] The dogfood pass of step 9 installs the release-candidate wheel in a clean environment on this host and on one runner per platform, and runs the 0.1 stories and the quickstart
- [ ] The last simplification finds no unused or duplicated code: `cargo machete` and the unused-public-item check report nothing (an exit criterion of 0.1)
- [ ] The official window of step 11: the commands of {{#m8-03-public-benchmarks}} and {{#f5-04-v01-acceptance}} that need official numbers

**Depends on** {{#f5-04-v01-acceptance}}, {{#m8-03-public-benchmarks}}, {{#m8-02-docs-site}}, {{#m6-02-wheels}}, {{#f5-02-api-stability}}, {{#m6-03-arrow-interop}}
