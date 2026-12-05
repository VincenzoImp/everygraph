---
title: Showcase map 2: the OpenAlex citation graph
milestone: 0.2 · Queries and the live map
labels: type:feature, area:launch, P1, risk:medium, size:L, later
---
**Goal.** A map of science at full scale on open data: a billion-edge citation graph, directed, with years, built on one machine under a budget.

**Context**
- OpenAlex has about 250 M works and about 2 B citations (estimate from its documentation), under CC0. No free tool renders it as a map; scientometrics lacks an open tool at that scale.
- Citation graphs are a family of the validation matrix (DAG-like, directed; REPORT § 8.1); this showcase is its largest real case.
- 0.2 adds the time slider and overlays ({{#m5-13-attribute-overlays}}), which this map uses for publication years.

**Design**
- A script: the OpenAlex snapshot (work ids, referenced works, year, field) → a directed `.eg` with the year as a time column → communities on the symmetrized graph → map with region labels from fields, colour by field, time slider by year.
- Every phase under one budget smaller than the in-memory need, stated in the write-up.
- Static hosting of a multi-GB map with range requests; the bandwidth cost estimated from the hosting price list (labelled estimate).

**Acceptance criteria**
- [ ] The script rebuilds the map; the build log shows the budget and each phase's peak under it.
- [ ] The published map searches by DOI and title (scripted check).
- [ ] A write-up with method, limits and how to reproduce.

**Depends on** {{#m8-04-showcase-wikipedia}}, {{#m4-04-ooc-leiden}}, {{#m5-13-attribute-overlays}}, {{#m8-08-release}}
