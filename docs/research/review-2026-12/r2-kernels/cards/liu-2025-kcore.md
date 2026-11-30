---
id: liu-2025-kcore
title: Parallel k-Core Decomposition: Theory and Practice
authors: Youzhe Liu, Xiaojun Dong, Yan Gu, Yihan Sun
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3))
doi: 10.1145/3725332
arxiv: 2502.08042
record: s2:1def502d3472de2eae4e26f2865f787790c2a74b
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2502.08042.pdf sha256:e2c10af29475e737f667d60c0e64cec2d6288389e4cccdf91c174afd847dd536
code: https://github.com/ucrparlay/Parallel-KCore @ b4966c8ffc48f6e0de8c6a50ffb626af37a91bb8 (NO licence: read only)
read: full
read_parts: [§1–8, Alg. 1–5, Tables 2–3, Figs. 5–15; KCore/kcore.h:24–135, sampler.h, hashbag.h:25–50] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: [jiang-2026-toggletree]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Online peeling with an active set; sampling for vertices of degree > 2000 (samples by hash32(u·n+v), deterministic per edge; Las Vegas restart, never observed); VGC queue of 128; hierarchical buckets when average degree > 16.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, mean of 5. Orkut (Table 2): 0.526 s; Julienne 1.23, ParK 1.38, PKC 0.810. Table 3 on orkut: Plain 0.528, Sample+HBS 0.474, all techniques 0.526: at most about 10% on orkut. Big wins elsewhere: TW sampling 2.6×, CW 4.3×, GRID VGC 31×. Our official orkut row: ours 0.572 vs Parallel-KCore 0.455 (R).

**Limits.** In RAM, random access each subround; orkut needs 5,667 subrounds (a streamed peel would need thousands of passes). Memory from the code: 14 bucket hash bags + 1, each ≥ 2n u32 slots, ≥ 120 B per node plus about 22 B (inference).

**Takeaways for Everygraph.** On orkut our gap is not in VGC or sampling (their Table 3); look at frontier and bucket structures (jiang-2026-toggletree). Their memory is far above our O(n) budget spirit; our implementation's 1.04 GiB anon peak vs Parallel-KCore's 2.40 on orkut (exploratory) shows the difference.

**Safe claims and do-not-claim.** Safe: "after Liu et al. SIGMOD'25." Do not say we use their code; do not quote the 315× (vs ParK on a dense graph).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor (followed); experiment: a cheaper frontier structure.
