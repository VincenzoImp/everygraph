---
title: Comparisons that hold: validated outputs, equal measurement, intervals, true out-of-core
milestone: M3 · Engine and kernels
labels: type:infra, area:bench, P0, risk:medium, size:M
---
**Closed by the review of 2026-12.** Scope moved to {{#m3-12-perf-tracking}}. Built by PR #250: every reference output checked against ours before timing, equal measurement, the out-of-core lint, ConnectIt, Parallel-KCore, PASGAL and the COST line. The official orkut window ran (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`, validation `20261127T022357Z`). Left, now in m3-12: the `-march=native` and unbound variants, interleaved against consecutive order, a large web and road graph.
