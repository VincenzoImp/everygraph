---
title: BFS and SSSP when the data does not fit: active-list reads and direction chosen by bytes
milestone: G · Graphalytics
labels: area:engine, type:feature, P1, risk:high, size:L, lab-evidence
---
**Goal.** BFS and SSSP finish within the Graphalytics time limits on datasets whose adjacency does not fit the budget, with the same results as in RAM.

**Context**
- Out of core, a frontier kernel reads only the lists of active nodes. On-demand reads through the Elias–Fano offsets are built (`CompressedStream`, PR #254; Seraph, FAST 2024). The answers of BFS and SSSP are unique fixpoints, so the order of work and skipped lists cannot change them.
- Review S6 (`docs/research/sota-review-2026-11.md`, from m3-22): choose the direction of each BFS step by the bytes it reads, not by the edges it examines; find parents during the push ({{#f2-04-bfs-parents}}).
- Which records to keep resident for frontier kernels is open: high-degree picks lost to a page-utility pick in Basc; low-degree picks were "generally sound"; ChunkGraph keeps lists of degree ≤ 2 in the index (review r1 T11, coherence § 3.4). It is a research track (REPORT § 9.5); this issue uses the f* rule of {{#f2-01-read-mode-residency}} for scans and no resident set for frontiers unless an arm shows a gain.
- BFS and SSSP have no sort-like bound with external state (Vitter 2008; dated, coherence § 5): node state stays in memory; only edges are out of core.

**Design.** GridGraph's active-block scheduling and Seraph's on-demand reads are the practice: skip blocks with no active node, read active lists by offsets, sort the frontier and coalesce reads.

**Acceptance criteria**
- [ ] A lab arm on Friendster at 8 GiB from a cold cache and on a road graph (europe-osm or roadNet-CA): bytes read per step, today's kernel against the direction chosen by bytes; result hashes identical.
- [ ] The winning form in the product, with hashes identical to in RAM on the determinism grid ({{#m3-11-determinism-ci}}).
- [ ] BFS and SSSP on the largest Graphalytics datasets under this host's memory, times recorded; each SLA breach has its cause and an issue.

**Depends on** {{#f2-01-read-mode-residency}}, {{#f2-02-directed-streams}}, {{#f2-04-bfs-parents}}, {{#g-01-datasets-ingest}}
