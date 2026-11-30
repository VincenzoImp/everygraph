---
title: M3 performance pass: close the measured speed gaps
milestone: M3 · Engine and kernels
labels: type:feature, area:engine, P1, risk:medium, size:L
---
**Closed by the review of 2026-12.** Its items moved:
- BFS with parents (the third pass) and out-of-core BFS: {{#f2-04-bfs-parents}} and {{#f2-15-frontier-out-of-core}};
- k-core, WCC, SSSP, PageRank, strong components and the in-adjacency transpose: {{#f2-05-kernel-gaps}};
- the build: {{#f2-06-ingest-product}};
- the planner's "within 10% of the best configuration" and the fewer-threads fallback: replaced by planner v2, judged by recorded regret on the validation matrix ({{#f1-07-planner-v2}}, {{#f1-09-validation-matrix}});
- the block cache: ADR 0029 is amended (its bytes premise failed: the cache read 305–331 GB against 263 GB for `MADV_RANDOM`, `bench/results/block-cache/exploratory/20261126-friendster-review.jsonl`); the F0 rework wires the cache where it shows a gain, or deletes it (REPORT § 6.13).

**Built here** (kept as evidence): PR #224 (edge-map per-task overhead; WCC 1.03× and 1.05× the lab in two official runs, `bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl`, `20261127T062155Z-3b3befb5cf63.jsonl`); PR #291 (the frontier driver S3; prefix decode for compressed BFS and WCC); PR #339 (PageRank strength pass and exact sums per block).

**Correction.** This file quoted BFS at 1.33× GAP from an exploratory run. The official row is 5.4× GAP with parents (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`).
