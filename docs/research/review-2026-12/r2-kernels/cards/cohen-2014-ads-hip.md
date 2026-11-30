---
id: cohen-2014-ads-hip
title: All-Distances Sketches, Revisited: HIP Estimators for Massive Graphs Analysis
authors: Edith Cohen
year: 2014 (PODS); 2015 (TKDE)
venue: PODS 2014; IEEE TKDE 27(9)
doi: 10.1145/2594538.2594546
arxiv: 1306.3284
record: crossref:10.1145/2594538.2594546
local: /home/tux/graphlab/papers/approx-rust/2014-cohen-ads-hip.pdf sha256:2f6592b9b2c3440f3a30543b7f077aa1f2fefe2163f4c2db506c2b62a18d3bba
read: partial
read_parts: [§1–3, §5.6, Fig. 3, App. B.1–B.5; estimator proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [boldi-2013-hyperball]
cited_by: [yang-2025-oasis]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Unbiased HIP estimators from all-distances sketches (k·ln(n/k) entries per node); a limited DP keeping k registers is exactly ANF/HyperANF, and HIP applies to it; ties at equal distance broken by edge-scan order (App. B.3).

**Results, with their conditions.** Simulations only: HIP below HyperLogLog's NRMSE for k = 16/32/64.

**Limits.** Full ADS memory 30–60× the graph (Oasis).

**Takeaways for Everygraph.** Confirms HyperBall over ADS for #52. HIP-on-HyperBall needs a fixed tie-break inside each iteration to stay bit-identical; its unbiasedness under that rule is unproven (an open question).

**Safe claims and do-not-claim.** Do not claim HIP drops into HyperBall deterministically.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer (a later #52 experiment).
