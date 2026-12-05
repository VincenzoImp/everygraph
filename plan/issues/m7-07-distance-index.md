---
title: Distance index for out-of-core path queries
milestone: Research
labels: type:experiment, area:query, P2, risk:high, size:L, later
---
**Goal.** Decide whether a compact distance index makes out-of-core shortest paths interactive within a memory budget. May end "not worth it" (REPORT § 9.5).

**Context.** Out-of-core shortest path costs ~0.8 s p50 on Friendster because bidirectional BFS touches many cold blocks. Can a compact index (landmarks / ALT bounds, or pruned landmark labeling on the core) bring it to interactive latency within a memory budget?

**Method**
- [ ] Highway labelling first (exact, landmark-based), then landmark-based distance bounds with k = 16–64 landmarks (k·n bytes) to prune bidirectional search
- [ ] Pruned landmark labeling on the k-core or on the community quotient graph, with exact search inside communities
- [ ] Measure index size, build time, and query p50/p99 warm and cold on twitter-2010 and Friendster

**Acceptance criteria**
- [ ] A go/no-go with the measured index size, build time and query p50/p99, warm and cold, against bidirectional search without the index; if go, a follow-up feature issue.

**Depends on** {{#m7-02-shortest-paths}}, {{#m7-03-ooc-queries}}
