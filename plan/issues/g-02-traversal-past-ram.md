---
title: BFS and SSSP on the Graphalytics datasets that do not fit: runs, SLA and what the largest graphs add
milestone: G · Graphalytics
labels: type:feature, area:engine, P1, risk:medium, size:M, lab-evidence, later
---
**Goal.** BFS and SSSP run on the largest Graphalytics datasets, whose adjacency does not fit this host's memory, under the official rules, with the same results as in RAM; each SLA breach is reported with its cause. The out-of-core regime of frontier kernels itself is {{#f2-15-frontier-out-of-core}}, in F2; this issue adds what only the largest datasets need, and the runs.

**Context**
- The design half of this issue (active-list reads, sparse or dense per level by bytes, the pass bound as a safety net) moved to {{#f2-15-frontier-out-of-core}} so that 0.1 runs frontier kernels out of core on any graph.
- graph500-30 has 447 M nodes and 17 B edges (`docs/ROADMAP.md`, goal 2); its data part does not fit this host's 61 GB, and its node state for SSSP (distances and buckets) is large. Graphalytics sets a time limit per run (SLA).
- Which records to keep resident for frontier kernels is open (high-degree picks lost to a page-utility pick in Basc; review r1 T11, coherence § 3.4); a research track ({{#rs-02-frontier-residency}}).
- BFS and SSSP have no sort-like bound with external state (Vitter 2008; dated, coherence § 5): node state stays in memory; only edges are out of core.

**Design**
- Run BFS and SSSP through the product on each official dataset that does not fit, through the Graphalytics driver of {{#m8-11-graphalytics-eligibility}}.
- Profile the largest runs (bytes per level, sparse or dense choice, node state against the budget); each gap that only these graphs show (for example in-lists of a directed dataset, the size of SSSP's buckets) becomes a change in this issue or an issue of its own.
- A resident set for frontier lists only if {{#rs-02-frontier-residency}} shows a gain.

**Acceptance criteria**
- [ ] BFS and SSSP on every official dataset whose adjacency does not fit this host's memory, validated against the Graphalytics reference outputs; times, peaks and bytes read recorded (result files)
- [ ] Each SLA breach has its cause and an issue
- [ ] Result hashes equal those of an in-RAM run where one fits (the smaller datasets) on the determinism grid ({{#m3-11-determinism-ci}})

**Depends on** {{#f2-15-frontier-out-of-core}}, {{#f2-02-directed-streams}}, {{#g-01-datasets-ingest}}
