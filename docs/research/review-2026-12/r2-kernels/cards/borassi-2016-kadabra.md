---
id: borassi-2016-kadabra
title: KADABRA is an ADaptive Algorithm for Betweenness via Random Approximation
authors: Michele Borassi, Emanuele Natale
year: 2016 (ESA); 2019 (JEA)
venue: ESA 2016; ACM JEA 24
doi: 10.1145/3284359
arxiv: 1604.08553
record: crossref:10.1145/3284359
local: /home/tux/graphlab/papers/approx-rust/2016-borassi-kadabra.pdf sha256:6e42bfafd925bb6186254a3a4d621671775c7dac9fe767425c3f7d057a63fa86
code: https://github.com/natema/kadabra @ cd10b4b5a87c1d1382010d4d122e31494e85d12b (Apache-2.0); NetworKit port in icebug @ 3299989
read: full
read_parts: [§1–6, Algs. 1–3, App. B–D, Figs. 1–4; Sp_sampler.cpp (backtrack_path re-checked by the area author), Rand_gen.cpp; icebug KadabraBetweenness.cpp:1–647] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [brandes-2001-betweenness]
cited_by: [pellegrina-2021-silvan, cousins-2021-bavarian, vandergrinten-2019-parallel-adaptive]
---
**Problem and contract.** Betweenness with an additive (λ, δ) guarantee for all nodes, and a top-k mode.

**How it works.** Sample (s, t), balanced bidirectional BFS, take one shortest path, add integer hits; adaptive stop with per-node bounds, capped by the Riondato–Kornaropoulos sample count. About √m edges per sample empirically; the theorem gives n^{(4−β)/2} for power laws.

**Results, with their conditions.** 48-core E7-8857 v2, λ = 0.005, 30 mostly small graphs: about 100× (undirected) and 70× (directed) faster than RK, while the sample-count gain is only 1.79× / 2.05×. No orkut.

**Limits.** **A bias in the public code, read and not run:** in `backtrack_path` the running total adds `n_paths[v]` (a fixed endpoint) instead of the predecessor's `n_paths[w]` (kadabra-orig src/Sp_sampler.cpp:182, read by the area author); the same line is in SILVAN (src/Sp_sampler.cpp:256) and NetworKit (KadabraBetweenness.cpp:625, per the helper). Predecessors are then not chosen in proportion to their path counts where several shortest paths exist. NetworKit also has an unreduced `sum +=` in an OpenMP loop (helper). A 32-bit LCG and rand() seeds; not deterministic.

**Takeaways for Everygraph.** Reimplement the design with an RNG keyed by (seed, sample index), stop tests at fixed global sample counts and the m2-26 math; never use the public codes as an oracle; validate against exact Brandes. Test of the bias: on a grid, sampler hit frequencies over 10^6 samples vs exact Brandes. #52 corrections: the 100× holds on small graphs; √m per sample is empirical.

**Safe claims and do-not-claim.** Do not claim "100× faster" without the small-graph condition, or √m per sample as a theorem.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the design, reimplemented; reject the reference codes as an oracle.
