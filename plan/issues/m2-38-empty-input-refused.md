---
title: An input file with no bytes is refused, as the API sketch says
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:ingest, P1, risk:low, size:S, later
---
**Why.** `docs/api-sketch.md` § 2.13 says an input file with no bytes is `InvalidInput`: "there is no header and no row to read". `everygraph ingest` accepts it instead: an empty `eu.tsv` gave exit status 0, `0 rows`, and a 45 KB `.eg` with 0 nodes, which `verify --deep` passes (found in {{#m1-10-graph-families}}, when a conversion failed before it wrote its header). A pipeline whose first step fails then ingests nothing and reports success.

**Scope**
- [ ] `everygraph ingest` and `eg.read` refuse an input of 0 bytes (after decompression) with the error of `docs/ux-contract.md` § 6.1 and write nothing
- [ ] A header and no rows still gives an empty graph, as § 2.13 says
- [ ] Tests for both cases, through the command line and Python
