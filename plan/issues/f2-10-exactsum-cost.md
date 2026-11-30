---
title: The cost of exact sums: one ExactSum per block and its used digit range
milestone: F2 · Engine on every machine
labels: area:engine, type:experiment, P2, risk:low, size:S
---
**Goal.** Measure what the exact accumulator costs in the kernels that use it, and cut that cost where a cheaper form gives the same bits.

**Context**
- Global scalars (PageRank's dangling mass, residuals, totals) go through the exact accumulator of {{#m2-26-core-math}} (rule R6 of {{#m3-11-determinism-ci}}). PR #339 cut the exact sums per block in PageRank and gained time (`bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl`).
- Review r7 E2 (proposed, not run): one `ExactSum` per block, tracking the range of digits in use, could avoid touching the whole accumulator per addition.

**Design.** Keep the result exact; change only the representation. Lab arm in `everygraph-core`: today's accumulator against one per reduction block with a used-digit range, merged in the fixed block order.

**Acceptance criteria**
- [ ] Golden vectors of {{#m2-26-core-math}} pass unchanged on the four targets.
- [ ] An interleaved A/B on PageRank (f64, orkut and Friendster, 16 threads) and on a micro-benchmark of the accumulator, recorded in the pull request; the arm lands only if it is faster on both.

**Depends on** {{#m2-26-core-math}}
