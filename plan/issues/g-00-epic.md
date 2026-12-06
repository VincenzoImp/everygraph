---
title: G epic: LDBC Graphalytics, every algorithm on every dataset
milestone: G · Graphalytics
labels: type:epic, area:bench, P1, later
---
Tracking issue for track G (`docs/research/review-2026-12/REPORT.md` § 9.2).

**Goal.** Everygraph is a valid Graphalytics entry on one machine: all six algorithms (BFS, PageRank, WCC, CDLP, LCC, SSSP) on every dataset of the official set, up to graph500-30, under the official rules, validated, with SLA failures reported.

**Where.** Starts when its dependencies close (the product ingest {{#f2-06-ingest-product}}, the segment lift {{#f1-03-node-array}}, CDLP {{#m4-09-label-propagation}}, LCC {{#m3-08-triangles}}); runs beside F3–F5; does not gate 0.1. Most of its code is F1–F2 work; this track adds what only the largest datasets need, and the runs.

**Issues**
- Prerequisites in other milestones: the segment lift for 2^30 nodes ({{#f1-03-node-array}}); the index and `.events` in segments ({{#m2-32-large-sections}}); in-list streams ({{#f2-02-directed-streams}}); frontier kernels out of core ({{#f2-15-frontier-out-of-core}}); LCC ({{#m3-08-triangles}}); CDLP ({{#m4-09-label-propagation}}).
- {{#g-01-datasets-ingest}}: every official dataset in the registry and built under a budget, graph500-30 included.
- {{#g-02-traversal-past-ram}}: BFS and SSSP runs on the datasets that do not fit.
- {{#g-03-lcc-past-ram}}: LCC when the data does not fit.
- {{#m8-11-graphalytics-eligibility}}: the driver, the run rules, validation, the runs and the full disclosure.
- {{#g-99-close}}: dogfood, simplification pass, official runs, report.

**Exit criteria.** No numeric bars.
- [ ] Every algorithm validated on every dataset of the official set by the Graphalytics rules; each run that breaches the SLA reported with its time and reason.
- [ ] {{#g-99-close}} done.
- [ ] Results published with the protocol of {{#m8-03-public-benchmarks}}, with the sentence "These are not LDBC Benchmark Results", beside a same-machine reference platform where it runs.

**Risks.** graph500-30's ingest (17 B edges) and the scratch disk; CDLP's per-iteration pass; like-for-like rows from other platforms.
