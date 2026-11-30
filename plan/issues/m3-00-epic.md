---
title: M3 epic: engine and kernels
milestone: M3 · Engine and kernels
labels: type:epic, area:engine, P0
---
**Closed by the review of 2026-12.** Scope moved to {{#f2-00-epic}} and to the F0, F1 and G milestones (`docs/research/review-2026-12/REPORT.md` § 9).

**What M3 did not meet, recorded.** The exit bar "every GAP kernel at least as fast as GAP on this machine" was missed on every measured kernel. Official run on orkut at 16 threads (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): PageRank 1.11× GAP, components 1.43× GAP Afforest, SSSP (f64) 1.25× GAP, BFS with parents 5.4× GAP, k-core 1.26× Parallel-KCore; triangles not built. The 2 GiB exit criterion for Friendster PageRank was missed too: 1.47× of in RAM against 1.35× (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`). The new milestones have no numeric bars: each kernel records a like-for-like comparison with the best known implementation, and each gap has its cause and an issue (REPORT § 8.2).
