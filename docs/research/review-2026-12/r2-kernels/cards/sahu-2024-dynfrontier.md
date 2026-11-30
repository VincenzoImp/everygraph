---
id: sahu-2024-dynfrontier
title: An Incrementally Expanding Approach for Updating PageRank on Dynamic Graphs (arXiv 2401.03256, Dynamic Frontier) and its DF* companion (arXiv 2401.15870)
authors: Subhajit Sahu (2401.03256, per the arXiv API); the companion paper not re-checked
year: 2024
venue: arXiv 2401.03256 v3; arXiv 2401.15870 v2
arxiv: 2401.03256; 2401.15870
record: arxiv:2401.03256; arxiv:2401.15870
local: /home/tux/graphlab/papers/r2-kernels/2024-sahu-dynfrontier.pdf sha256:68b9c6c98aea5a4a92c22d1066227bba1d3117ee616ce4d508d2657e17d5cb22; /home/tux/graphlab/papers/r2-kernels/2024-sahu-dfstar.pdf sha256:764ac5c7f34f89ae4e11af03fea1ea91556f01a48fb9d5fc623be19a61c810a3
read: partial
read_parts: [abstracts, method, tolerance sections] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** After a batch of edge changes, process only affected vertices; frontier tolerances; pruning; asynchronous single rank vector.

**Results, with their conditions.** EPYC 7742, 64 cores, L∞ tolerance 1e-10: 7.8× over a static recompute for batches of 1e-7·|E| to 1e-3·|E|.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Only for incremental recompute (r9-dynamic). The deterministic part is the warm start from a previous result.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor (hand to r9-dynamic).
