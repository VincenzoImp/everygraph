---
id: pellegrina-2021-silvan
title: SILVAN: Estimating Betweenness Centralities with Progressive Sampling and Non-uniform Rademacher Bounds
authors: Leonardo Pellegrina, Fabio Vandin
year: 2021 (arXiv); 2024 (TKDD)
venue: ACM TKDD 2024
doi: 10.1145/3628601
arxiv: 2106.03462
record: crossref:10.1145/3628601
local: /home/tux/graphlab/papers/approx-rust/2021-pellegrina-silvan.pdf sha256:bb2468c8950e79a2716b2937395960df58dcf767b05b9cb9c9ac9e19d2df0b97
code: https://github.com/VandinLab/SILVAN @ 25d37a836a0c16d4be93f2735ba4a046f6b0cb8a (Apache-2.0)
read: full
read_parts: [§1–2, §4.2–4.4, §5.1–5.2, Table 1, Figs. 1–3, 5; Probabilistic.cpp, Sp_sampler.cpp, Rand_gen.cpp; proofs skimmed] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [borassi-2016-kadabra, cousins-2021-bavarian, brandes-2001-betweenness]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** c-MCERA (c = 25) with empirical peeling by variance; schedule m_i = 1.2·m_{i−1}; a top-k mode with a relative guarantee.

**Results, with their conditions.** 64-core Xeon, δ = 0.05, 18 graphs (largest 437 M edges): ≥ 20% fewer samples than KADABRA, under half on 14 of 18; under 17 min on every graph.

**Limits.** Baseline is the original KADABRA code; not deterministic; dense int64 Rademacher sums: about 200 B per node (13 GB on Friendster, not the 6.6 GB of #52).

**Takeaways for Everygraph.** Adopt the bounds and schedule with integer estimators, signs keyed by (seed, sample, trial), sparse or i32 sums, stop tests only at m_i.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the statistics; experiment with the estimator.
