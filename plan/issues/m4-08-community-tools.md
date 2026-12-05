---
title: Community comparison and inspection tools
milestone: 0.2 · Queries and the live map
labels: type:feature, area:community, P2, risk:low, size:S, later
---
**Why.** Users need to judge a partition, compare runs and parameters, and export results — beyond a single modularity number.

**Scope**
- [ ] Partition comparison: element-centric similarity and per-node frustration first (gates-2019-clusim; r3 T17), then NMI, ARI and variation of information beside them (NMI rewards more clusters); contingency table as Arrow, top-k blocks per column for the alluvial view of 0.2 (r4 § 4)
- [ ] Per-community metrics: size, density, conductance, internal/external degree, enrichment vs the configuration-model expectation
- [ ] Stability report across seeds and resolutions, using the routine of {{#m4-05-quality-gates}}
- [ ] Exposed through the operation registry ({{#f3-01-leiden-registry}}): no per-tool code in the CLI or Python
- [ ] Significance caveats in the docs: modularity's resolution limit, communities found in random graphs

**Acceptance**
- Metrics equal scikit-learn / igraph implementations on oracle partitions

**Depends on** {{#m4-01-leiden-production}}, {{#f3-01-leiden-registry}}, {{#m4-05-quality-gates}}
