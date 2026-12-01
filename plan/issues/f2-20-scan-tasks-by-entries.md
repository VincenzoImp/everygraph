---
title: Full-scan tasks are cut by entries, so one hub list does not set the run's length
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M
---
**Goal.** No full-scan task holds much more than its share of the entries.

**Context.** {{#m1-17-chunked-hub-records}} (PR #528): on twitter-sym the largest PageRank task holds 194.5 M entries against 150 M per thread at 16 threads, so one task sets the end of each pass. GBBS and Ligra split work by edges, and split one long list across tasks when it exceeds the grain (edge-balanced hub splitting, REPORT § 6.4 primitive 3).

**Design.** Cut scan tasks by entries from the index (counts only, no constant from one graph); split a list longer than the grain across tasks with a deterministic combine, so the bits do not change (D14).

**Acceptance criteria**
- [ ] The largest task's entries are within a small factor of the per-thread share on twitter-sym, sk-2005 and Friendster.
- [ ] Same result hashes at 1, 4 and 16 threads; interleaved A/B on social, web and road graphs recorded.

**Depends on** {{#f0-05-frontier-primitive}}
