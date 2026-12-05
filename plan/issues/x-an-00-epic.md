---
title: 0.x epic: the algorithm catalog after 0.2
milestone: 0.x · Analytics
labels: type:epic, area:algorithms, P1, later
---
Tracking issue for the later thread "Analytics".

**Goal.** The algorithm families users meet first and we lack, each on the registry and the primitives, under the budget, with the same bits on every machine (REPORT § 9.6). The registry (§ 6.3) and the primitives (§ 6.4) exist to make this list cheap.

**Order** (by presence in ten catalogs, r2 T13 and `r2-kernels/catalogs.md`)
1. {{#x-an-01-generators}} (10 of 10)
2. {{#x-an-02-spanning-forest-biconnectivity}} (MST 10 of 10; biconnectivity 8 of 10)
3. {{#m3-09-centrality}}: closeness and harmonic (RRB in RAM, HyperBall streamed), betweenness by sampling
4. {{#x-an-03-colouring-matching-mis}} (10, 9 and 7 of 10)
5. {{#x-an-04-dag-cliques}} (8 and 8 of 10)
6. {{#x-an-05-diameter-neighbourhood}} (7 of 10; no catalog ships HyperBall)
7. {{#x-an-06-similarity-partition-comparison}} (7 of 10)
8. {{#x-an-07-max-flow}} (8 of 10)
9. {{#m9-10-statistical-rigor}}
10. {{#x-an-08-projection-wrangling}}: the projection and wrangling story (r10 W4)

Partition-centric PageRank enters only if its research track passes ({{#m1-08-memory-bandwidth}}).

**Exit criteria** (no numeric targets)
- [ ] Every family above is a registry entry with counted work, an oracle relation and a certificate, `experimental` or `stable` by the gates of CLAUDE.md § 6.
- [ ] Each has a recorded like-for-like comparison with the best known implementation.

**Depends on** 0.1 ({{#m8-08-release}}).
