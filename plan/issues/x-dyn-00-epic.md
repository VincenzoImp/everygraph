---
title: 0.x epic: graphs that grow
milestone: 0.x · Dynamic
labels: type:epic, area:format, P1, later
---
Tracking issue for the later thread "Dynamic".

**Goal.** A graph file grows by appends; merges and compaction never change a result or the file's identity; stored results are carried forward or maintained where that is exact, and recomputed otherwise (REPORT § 9.4; r9).

**Issues, in order of work**
1. {{#m9-11-compaction-invariant}}: results independent of merging, and the identity chain (R1), designed and tested before any segment code.
2. {{#m9-04-temporal-segments}}: segments, manifest, levelled merge, layered dictionary, multi-run source.
3. {{#x-dyn-01-result-maintenance}}: carry-forward checks (R2), Z-set aggregates, continuation of monotone results, the capability field.

Research beside it: {{#rs-05-incremental-leiden}} (incremental Leiden and stable map updates).

**Exit criteria** (no numeric targets)
- [ ] A file built by any sequence of appends and merges gives the same result bits as the same batches merged once, at every thread count.
- [ ] Every stored result after an append is either carried forward by an exact check, maintained exactly, or recomputed; `explain` says which.
- [ ] Retractions stay reserved (r9 R6), not built.

**Depends on** 0.1 ({{#m8-08-release}}).
