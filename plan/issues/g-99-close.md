---
title: G close: dogfood, simplification pass, official runs, report
milestone: G · Graphalytics
labels: type:infra, area:foundations, P1, risk:low, size:M, later
---
**Goal.** Track G ends as every milestone does (`docs/WORKER.md` § 3, CLAUDE.md § 10): a user's view of the Graphalytics runs, a smaller code base, official numbers and a report. G does not gate 0.1, so its close does not either.

**Context.** G runs beside F3–F5 ({{#g-00-epic}}). Its largest risks are graph500-30's ingest and the scratch disk ({{#g-01-datasets-ingest}}), CDLP's pass per iteration, and like-for-like rows from other platforms. Until this issue, G had no close.

**Design.**
- **Dogfood pass.** An agent that did not write the driver runs the Graphalytics driver of {{#m8-11-graphalytics-eligibility}} on the S and M datasets from a clean checkout, following its documentation; every wrong result, wrong message or awkward step becomes an issue.
- **Cleanup and simplification pass** (REPORT § 6.13): the driver and every module G touched (the Graphalytics reader, the traversal and LCC paths past RAM): can each be smaller, with fewer types or variants, without losing a needed feature? `cargo machete`, unused public items, duplicated helpers; one pull request.
- **Official runs.** The coordinator runs the full table of {{#m8-11-graphalytics-eligibility}} on this host once, idle, with the commands the G issues handed back, and the same-host reference platform where it runs.
- **Report** `docs/reports/G.md`: each exit criterion of {{#g-00-epic}} with its evidence and result file; each SLA breach with its cause and issue; the disk each dataset needed (input, scratch and `.eg`); what slipped; source and test lines of the driver.

**Acceptance criteria**
- [ ] Every G issue is closed with evidence beside each ticked box, or its leftover is in a named open issue.
- [ ] The dogfood issues are filed and the simplification pull request is merged, or the report says why nothing could be smaller.
- [ ] `docs/reports/G.md` exists, every number names its result file, and the results carry "These are not LDBC Benchmark Results".

**Depends on** {{#g-01-datasets-ingest}}, {{#g-02-traversal-past-ram}}, {{#g-03-lcc-past-ram}}, {{#m8-11-graphalytics-eligibility}}
