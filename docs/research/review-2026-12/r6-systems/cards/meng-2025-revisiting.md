---
id: meng-2025-revisiting
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: Proc. ACM Manag. Data 3(3) (SIGMOD 2025), Article 208
doi: 10.1145/3725345
arxiv: 2506.21811
fulltext: https://arxiv.org/pdf/2506.21811 (v2)
local: /home/tux/graphlab/papers/r6-systems/meng-2025-revisiting-arXiv2506.21811.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
record: Crossref 10.1145/3725345; arXiv:2506.21811
read: partial
read_parts: [§1, §3 (Tables 1-3), §4.3 (Table 4), §7.2-7.4, Table 8, §8.5, §9]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** A new graph-analytics benchmark: eight algorithms (PR, SSSP,
LPA, WCC, triangle counting, betweenness, k-clique, core decomposition), a generator
(FFT-DG) that controls density and diameter, and an LLM-based API usability score. It
targets distributed platforms (GraphX, PowerGraph, Flash, Grape, Pregel+, Ligra,
G-thinker).

**How it works.** FFT-DG keeps LDBC-DG's first two steps and replaces the per-edge
sampling (§4). Datasets (Table 4): S8-Std 3.6 M / 153 M edges (diameter 6), S8-Dense
1.2 M / 159 M (diameter 5), S8-Diam 3.6 M / 155 M (diameter 101), S9 variants about
1.4-1.5 B edges, S9.5 4.36 B, S10 12.62 B. Settings (§7.2): PR and LPA 10 iterations;
SSSP and BC from vertex 0; TC and KC report counts only.

**Results, with their conditions.** A 16-machine cluster (4 × Xeon Platinum 8163,
512 GB each); single-machine experiments use 32 threads (§7.1, 7.4). FFT-DG is closer to
LiveJournal than LDBC-DG on six statistics (Table 8). Ligra "performs well for
single-machine tasks" but ranks last overall because it is not distributed (§9).

**Limits.** Distributed focus; the ranking weights usability scored by LLMs; source
vertex 0 for SSSP and BC contradicts the GAP practice that m8-03 adopts (64 sources).

**Takeaways for Everygraph.**
1. *Diameter variants at equal size* (S8-Std against S8-Diam: same n and m, diameter 6
   against 101) isolate the per-level cost of BFS, SSSP and semi-external frontier
   passes. A candidate input for E-r6-3 and for r1's frontier-driver question. Cost:
   generate S8 variants with their artifact (not checked to exist publicly).
2. The algorithm set adds betweenness, k-clique and core decomposition to Graphalytics.
   It supports keeping k-core in the product and betweenness in the plan (m3-09).

**Safe claims and do-not-claim.** Safe: "a SIGMOD 2025 benchmark adds density and
diameter variants of equal size (Meng et al., Table 4)". Do not claim its platform
ranking for single machines.

**Citation leads.** Its artifact (generator code); LDBC-DG; WGB (Ammar and Özsu 2013).

**Decision proposed.** experiment: use the S8-Std/S8-Diam pair if the generator is
public; otherwise a road graph covers high diameter (m3-26 already adds roadnet-ca).
