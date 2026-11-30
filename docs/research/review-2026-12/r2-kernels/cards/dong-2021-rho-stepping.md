---
id: dong-2021-rho-stepping
title: Efficient Stepping Algorithms and Implementations for Parallel Shortest Paths
authors: Xiaojun Dong, Yan Gu, Yihan Sun, Yunming Zhang
year: 2021
venue: SPAA 2021
doi: 10.1145/3409964.3461782
arxiv: 2105.06145
record: crossref:10.1145/3409964.3461782
fulltext: https://arxiv.org/pdf/2105.06145v3
local: /home/tux/graphlab/papers/kernels/2021-dong-rho-stepping.pdf sha256:87e18463f90480230d54cf02e35285c4d11cb27dc11647e1612063279a8473d4
code: https://github.com/ucrparlay/Parallel-SSSP @ a160e5eaf5bed40e2c2626d6d46e526129b2f274 (MIT)
read: full
read_parts: [§1–7, App. B–H, Tables 2–4, Figs. 1–3, 7–15; §5 proofs skimmed; sssp.h:1–336, sssp.cc:119–142, graph.h:24–30] (delegated to the SSSP reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping, zhang-2020-ordered-graphit, nguyen-2013-galois]
cited_by: [dantonio-2026-mind-the-gap, dantonio-2025-adamw, wen-2025-practicalbfs, dantonio-2025-wasp]
---
**Problem and contract.** Exact SSSP, positive weights, through a lazy-batched priority queue (Update, Extract(θ)); algorithms differ in θ. Distances only.

**How it works.** Δ*-stepping: θ = iΔ, i advances every step (no bucket settling). ρ-stepping: θ = the ρ-th smallest frontier distance from 1000 samples. Sparse mode: hash bag + 2 flag arrays; dense mode: flags over n; switch at frontier < n/(m/n). Bidirectional relaxation on undirected graphs (pull then push). Local BFS up to 4096 vertices on super-sparse rounds. Defaults ρ = 2^20, Δ = 2^15 for u32 weights.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, uniform integer weights [1, 2^18) on social/web graphs, original weights on roads, best Δ per competitor, 10 sources (Table 4): orkut Δ* 0.123 s, ρ-best 0.125, ρ fixed 2^21 0.132, GAP 0.240, Galois 0.194, Julienne 0.268. 1.3–2.6× over prior systems on social/web; RoadUSA Δ* 0.26, Galois 0.29, GAP 0.33. A Δ 2–4× off costs about 20%, 4–8× off about 50% (Figs. 1, 14); best Δ differs by up to 2^12× between systems on one graph.

**Limits.** ρ's robustness was tested only on uniform weights (dantonio-2026-mind-the-gap refutes it for natural weights); no parents; u32 distances; the threshold sample reads a frontier whose order depends on CAS timing (inference). Memory about 14 B per node (u32), 18 B with f64 (code).

**Takeaways for Everygraph.** Our SSSP is already Δ*-like. Cheap ideas: a sampled-quantile threshold mode (deterministic if sampled with a counter-based RNG over our sorted frontier), and bidirectional relaxation on symmetric graphs. Test: on orkut, our Δ* across a Δ sweep against the Parallel-SSSP binary with identical integer weights, recording visits per vertex.

**Safe claims and do-not-claim.** Safe: "ρ-stepping was reported 1.3–2.6× faster than GAP, Galois and Julienne on five social/web graphs at 96 cores with uniform integer weights." Do not claim ρ needs no tuning.

**Citation leads.** Radius stepping (SPAA'16); Meyer, Buckets strike back (IPDPS'02); parallel PPSP and batch queries (SPAA'25, arXiv 2506.16488).

**Decision proposed.** experiment: a quantile-threshold mode behind a flag, with a bit-identity test across modes.
