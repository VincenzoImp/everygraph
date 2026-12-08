---
title: G close: the track judged anew by the steps of CLAUDE.md § 10, and its report
milestone: G · Graphalytics
labels: type:infra, area:foundations, P1, risk:low, size:L, later
---
**Goal.** Track G ends as every milestone does: this issue is done as the steps of `CLAUDE.md` § 10, and holds besides only the work that G's close alone owns (the boxes after the first). G does not gate 0.1, so its close does not either. G runs beside F3–F5 ({{#g-00-epic}}); its largest risks are graph500-30's ingest and the scratch disk ({{#g-01-datasets-ingest}}), CDLP's pass per iteration, and like-for-like rows from other platforms.

**Acceptance criteria**
- [ ] The steps of `CLAUDE.md` § 10, each with its evidence in `docs/reports/G.md`; the report also gives each exit criterion of {{#g-00-epic}}, each SLA breach with its cause and issue, and the disk each dataset needed (input, scratch and `.eg`)
- [ ] The dogfood pass of step 9 runs the Graphalytics driver of {{#m8-11-graphalytics-eligibility}} on the S and M datasets from a clean checkout, following its documentation
- [ ] The official runs of step 11: the full table of {{#m8-11-graphalytics-eligibility}} on this host, idle, with the commands the G issues handed back, and the same-host reference platform where it runs; the results carry "These are not LDBC Benchmark Results"

**Depends on** {{#g-01-datasets-ingest}}, {{#g-02-traversal-past-ram}}, {{#g-03-lcc-past-ram}}, {{#m8-11-graphalytics-eligibility}}
