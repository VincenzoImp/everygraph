---
title: Statistical rigor: significance of communities, description length per level, SBM on the coarsened graph
milestone: 0.x · Analytics
labels: type:experiment, area:community, P2, risk:medium, size:L
---
**Goal.** Users who need statistical evidence for their communities get it at scale: a measure of significance per level and per community, and a recipe to check our hierarchy against a stochastic block model.

**Context**
- Modularity maximization finds communities in random graphs and has a resolution limit. Stochastic block models give evidence but do not scale (one SBM variant took 38.7 hours on a 14 M-node graph, single core; earlier research pass).
- Significance tests are blind on spatial graphs (r3 T7). The description length per level comes free from the stored quotients (r3 T7, T12). Weak splits are kept and labelled (r3 T8, ADR 0016).
- The hierarchy is stored per level with exact quotients ({{#m4-06-hierarchy-artifact}}).

**Design**
- Production practice: graph-tool's nested SBM and its description length; NetworKit's community quality measures.
- Description length per level from the stored quotient graphs, as a registry operation that reads results and no adjacency.
- Null-model comparison: modularity of the found partition against degree-preserving randomizations, per level; per-community significance against the configuration model; the known blind spot on spatial graphs stated.
- Export of the level-k quotient graph to graph-tool for a nested SBM; compare its hierarchy with ours (element-centric similarity, as in {{#m4-05-quality-gates}}).
- Consensus across seeds as an uncertainty measure that the map can show.

**Acceptance criteria**
- [ ] The description length per level equals a reference computation on the oracle graphs (test).
- [ ] A documented recipe "when you need statistical evidence", run on lj and one road and one web graph of the matrix.
- [ ] A recorded decision on native support for each measure.

**Depends on** {{#m4-06-hierarchy-artifact}}, {{#m4-05-quality-gates}}, {{#m4-08-community-tools}}, {{#m8-08-release}}
