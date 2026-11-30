---
id: wang-2023-scc
title: Parallel Strong Connectivity Based on Faster Reachability
authors: Letong Wang, Xiaojun Dong, Yan Gu, Yihan Sun
year: 2023
venue: SIGMOD 2023 (PACMMOD 1(2))
doi: 10.1145/3589259
arxiv: 2303.04934
record: s2:fb740ebcdbda7094e7eed37f33ee3aa4b6a18ecb
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2303.04934.pdf sha256:bb54a8830309fd01e26cfdaf266eea63217887b0f70a3da675c95d0cc1c70d35
code: https://github.com/ucrparlay/Parallel-Strong-Connectivity @ 21550b06154bdc75d82767e749848691485b14db (MIT); PASGAL src/SCC/scc.h:21–180 read
read: full
read_parts: [§1–7, Alg. 1–5, Tables 1–3, Figs. 1, 7–11; App. A proof not read] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, shun-2014-phasehash]
cited_by: [liu-2025-kcore, jiang-2026-toggletree]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** BGSS: random permutation, prefix-doubling batches (β = 1.5), forward and backward multi-reachability, removal of cross edges; VGC (local BFS up to 512 visits); hash bags; a phase-concurrent hash table for (vertex, source) pairs (O(n log n) whp); trimming.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, Table 2: LJ 0.038 s vs GBBS 0.118; TW 0.226 vs 0.387; HL12 95.5 vs 361; k-NN GL5 (diameter 12,059) 0.865 vs GBBS 10.5 vs Tarjan 4.83. Slower than Tarjan only on CH5 (23%). VGC cuts reachability rounds 3–200× (Fig. 10). Ours (S file, 16 threads): twitter-dir 0.744 s vs one-thread Tarjan 16.4 s; roadnet-ca 0.0657 vs 0.0717.

**Limits.** In RAM; random access; labels from a permutation, reproducible with a fixed seed but not canonical.

**Takeaways for Everygraph.** The partition is unique; relabel to the minimum id in one O(n) pass. The pair table grows with log n per node (our C14 cliff: unbounded SCC memory). Streamed SCC would need about D passes per batch: a research item. Our roadnet result (barely above one-thread Tarjan) is where VGC matters most.

**Safe claims and do-not-claim.** Safe: "BGSS prefix-doubling reachability with VGC and hash bags." Do not claim "faster than Tarjan on all graphs" (CH5).

**Citation leads.** A deterministic work–depth tradeoff for SCC (SPAA'25, ACM); semi-external SCC (search).

**Decision proposed.** monitor (in use); run PASGAL SCC on our machine (P5).
