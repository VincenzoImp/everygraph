---
title: Common neighbours search the longer list instead of decoding both
milestone: 0.2 · Queries and the live map
labels: type:feature, area:query, P2, risk:low, size:S, later
---
**Goal.** `common_neighbors(hub, small)` costs about the small list's length times a search in the hub's list.

**Context.** {{#m1-17-chunked-hub-records}} (PR #528): today both lists are decoded whole and merged; raw hub lists already make this 0.001–0.005× of today's cost, chunks 0.001–0.003×.

**Acceptance criteria**
- [ ] Galloping or binary search into the longer list when it is held raw or decodable by prefix; same answers as the merge (oracle).
- [ ] A/B on a hub of twitter-sym and sk-2005 recorded.

**Depends on** {{#m8-08-release}}
