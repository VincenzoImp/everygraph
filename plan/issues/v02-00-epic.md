---
title: 0.2 epic: queries and the live map
milestone: 0.2 · Queries and the live map
labels: type:epic, area:query, P1, later
---
Tracking issue for milestone 0.2.

**Goal.** After 0.1: questions about single nodes and paths, the map as a live working surface (live mode, overlays, time slider, the notebook widget), time windows, SQL over results, and every user story runnable from a notebook (`docs/research/review-2026-12/REPORT.md` § 9.3).

**Issues, in order of work**
- Queries: {{#m7-02-shortest-paths}}, {{#m7-03-ooc-queries}}, {{#m7-04-views}} (`save()` and views that skip work), {{#m7-05-temporal}}, {{#m6-01-python-api}} (paths, windows, session results), {{#v02-01-cli-events}}
- The live map: {{#m5-08-live-mode}}, {{#m5-13-attribute-overlays}}, {{#m5-10-jupyter-widget}}, {{#v02-02-notes-session-history}}, {{#v02-06-viewer-webkit-integrated-gpu}}
- Interop: {{#m7-06-duckdb-arrow}}, {{#m7-09-subgraph-bridge}}
- Communities: {{#m4-08-community-tools}}
- Stories and showcases: {{#m7-10-tutorials}}, {{#m8-05-showcase-openalex}}, {{#m8-06-showcase-blockchain}}
- Users: {{#m8-09-feedback-loop}}
- Close: {{#v02-03-close}}

**Exit criteria** (no numeric targets)
- [ ] Each of the ten user stories of `docs/api-sketch.md` runs from a notebook in CI ({{#m7-10-tutorials}}).
- [ ] ADR 0004's query-level test (the measurement level stated, REPORT § 5.1 r5 E1) is run on the validation matrix and its result recorded.
- [ ] Live mode's response times are recorded per latency class of r4 § 3 (hover and brush from pre-aggregates, a new view, a recomputation shown progressively); each gap is a finding with an issue.
- [ ] The selection model passed its desk test before the widget was built (r4 X7, {{#f4-02-selection-model}}).
- [ ] The guarantees of REPORT § 8.2 hold for every new operation on the matrix subset.
- [ ] {{#v02-03-close}} done.

- {{#v02-04-linked-distribution-views}}: a distribution of a measure per selection with a brush that adds an interval clause, and a ranked list linked both ways to the map.

**Depends on** 0.1 ({{#m8-08-release}}).
