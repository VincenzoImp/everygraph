---
title: State arrays above 1 GiB: segment size on 64-bit native targets
milestone: M3 · Engine and kernels
labels: type:decision, area:engine, P2, risk:low, size:S
---
**Closed by the review of 2026-12.** Scope moved to {{#f1-03-node-array}}. The measurement this issue asked for is the review's r8 E1 (`docs/research/review-2026-12/r8-scale/experiments/e1.md`): with 1 GiB segments PageRank ran at 1.00× and union–find at 1.47–1.56× of one allocation; one segment as large as needed on 64-bit native targets ran 2^29-node WCC and PageRank in memory, with peaks within 0.3% of the plan. The premise of this file was wrong: the cap refuses every operation above 2^27 nodes, not f32 state above 2^28 (audit D-03).
