---
id: zhang-2025-frontorder
title: "FrontOrder: Frontier-Guided Graph Reordering (ICDE 2025); POSTER: Frontier-guided Graph Reordering (PPoPP 2025)"
authors: Xinmiao Zhang, Cheng Liu, Shengwen Liang, Chenwei Xiong, Yu Zhang, Lei Zhang, Huawei Li, Xiaowei Li
year: 2025
venue: ICDE 2025 (pp. 3453–3466); PPoPP 2025 poster (pp. 542–544)
doi: 10.1109/ICDE65448.2025.00258 ; 10.1145/3710848.3710895
record: openalex:W4413360254; crossref:10.1109/ICDE65448.2025.00258; crossref:10.1145/3710848.3710895 (poster)
fulltext: owner download (IEEE Xplore, Sapienza licence) and ACM PDF of the poster, 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-zhang-frontorder.pdf sha256:3eace8fd83f99433bc9ff4eb301f4e5009ee9cc9e31bfdd5d6fae730cc2f39fa ; poster /home/tux/graphlab/papers/r5-storage/2025-zhang-frontorder-poster.pdf sha256:122cf716267e0053f356faae89c3e9c28190c6b769651554dfdade5e4316645b
code: https://github.com/RecoderChris/FrontOrder @ bd20f256d9e03d5e0c89fbcf7b79b7e3dfed75da (Apache-2.0); local clone /home/tux/graphlab/sota-2026-11-26/papers/compression/code/FrontOrder
read: full
read_parts: [ICDE paper §I–VIII, Algs. 1–3, Tables I–VII, Figs. 8–15 text; poster pp. 542–544 in full; code: README.md, main.cpp, order.hpp (FrontOrder() 110–300), tools/embedding.py, system/GPOP/bfs/bfs.cpp 80–165, system/GPOP/include/pcp.h 81–90]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, chen-2022-corder, wei-2016-gorder, arai-2016-rabbitorder, lim-2014-slashburn]
cited_by: [zhang-2025-hisorder]
---
**Two documents, one work.** The PPoPP poster is the 2-page version of the ICDE paper (the
paper says "Extended version of a 2-page poster on PPoPP 2025", p. 3453 footnote). Same
method and testbed; the poster reports 2.65× (Ligra) and 1.73× (GPOP) average speed-ups, the
paper 2.33× and 1.57× after more runs. Not a duplicate to skip: one card covers both.

**Problem and contract.** A vertex order for in-memory partition-centric (GPOP) and
vertex-centric (Ligra) systems. Goal: fewer cache misses and better load balance. Kernel
results do not change (a relabelling).

**How it works.** Vertex locality is defined as the number of shared k-hop in-neighbours
summed over k (Eq. 1). The paper shows that this equals co-activation in the same BFS level,
over BFS runs from every vertex (Eqs. 2–5), and estimates it from m random BFS runs (m = 10
in the evaluation, § VI-A). Feature of a vertex: its BFS level in each run. K-means with a
Hamming distance (Eq. 6), K from the elbow method (16–128 per graph, Table IV), stop when 90%
of centroids are unchanged or after 100 iterations. Speed-ups: deduplicate identical feature
vectors and skip centroids that did not move (Alg. 3; 1.59–10.28× and 1.45–6.43× faster).
Then frontier-guided partitioning (Alg. 2): each cluster is split into hot (degree above
average) and cold vertices, dealt evenly over the smallest multiple of t partitions of L2
size that holds it. The code seeds BFS sources with the clock (`pcp.h:83`) and sizes
partitions from the thread count (`main.cpp:61, 86–99`): not deterministic.

**Results, with their conditions.** 2× Xeon Platinum 8163 (48 cores, HT), 1 MB L2, 512 GB;
Ligra defaults; GPOP partition = L2 size; BFS and SSSP averaged over 50 random sources;
10 repetitions; baseline = original order (OG) as shipped (Table III). Graphs: roadNet-CA,
sk-2005, DBpedia, Kronecker-26, com-Twitter, Twitter-MPI, com-Friendster, RMAT-27.
- Average speed-up over OG (Table III): FrontOrder 1.31× (BFS), 2.41× (SSSP), 3.10× (WCC),
  2.47× (PageRank Δ = 0.5) on Ligra; 1.66×, 1.56×, 1.33×, 1.74× on GPOP.
- **Degree orders slow down against OG in this setup** (Table III averages): DBG 0.74×,
  0.55×, 0.86×, 0.46× on Ligra and 0.61×, 0.65×, 0.55×, 0.68× on GPOP; Sort, FBC and HC
  similar. Corder and Rabbit stay ≥ 1.04×. The authors blame load imbalance from packed hubs
  (§ VI-B).
- Ablation (Fig. 10): clustering alone gives 1.05× (Ligra) and 1.06× (GPOP) on BFS; most of
  the gain is the load balancing. An "ideal" order (BFS visit order from the query's own
  source, plus their partitioning) gives 2.02× on GPOP BFS; FrontOrder reaches 89.6% of it
  (Fig. 9).
- L2 misses on GPOP BFS: 0.707× of OG on average (Table V).
- Reorder time, mapping table only (Table VI): 5.7–70.2 s (TW 10.6 s, FR 33.9 s), against
  DBG 0.01–1.0 s and Corder 0.02–1.4 s; the BFS sampling time is not reported. Peak memory
  2.99–6.01× the CSR, 27.41× on roadNet-CA (Table VII).

**Break-even (arithmetic from Tables III and VI).** Twitter, Ligra BFS: 10.6 s / (0.21 −
0.16 s) ≈ 212 BFS runs; Corder: 0.8 s / (0.21 − 0.19 s) ≈ 40 runs. Twitter, Ligra PageRank
(Δ = 0.5): 10.6 s / (46.81 − 15.60 s) < 1 run. So the cost repays fast only where the
baseline kernel is slow.

**Limits.** Speed-ups are on two research frameworks; the Ligra PageRank baselines (e.g. TW
46.81 s, DBG 127.81 s) are far slower than our kernels' times on similar graphs, so the
ratios may not transfer. No effect on compressed size is reported; spreading each cluster
over all partitions works against gap coding (inference from Alg. 2). Not deterministic
(code). Sampling time excluded from Table VI.

**Takeaways for Everygraph.** No order adoption: non-deterministic, 3–6× CSR peak memory,
and its gain is load balance, which our scheduler should provide without a relabelling. One
finding that changes a takeaway: FrontOrder's own baselines show DBG, HubSort and HubCluster
slower than the input order on both frameworks (Table III). With Corder's Table 5 and Li–Kuo
Fig. 2, three papers now disagree with Faldu's DBG gains; see synthesis T14. Cost of the
check that matters for us: rerun m1-09's `dbg` arm on twitter-sym and Friendster at 1, 4 and
16 threads; if the ratio moves with the thread count, the gain or loss is load balance, not
locality.

**Safe claims and do-not-claim.** Safe, with the setup above: FrontOrder averages 1.31–3.10×
over the original order on Ligra and 1.33–1.74× on GPOP (Table III), at 5.7–70.2 s of reorder
time (Table VI) and 3–6× the CSR in peak memory (Table VII); in the same runs DBG averaged
0.46–0.86× of the original order's speed. Do not claim: that DBG is slow in general (two
frameworks, one machine), or any compressed-size effect.

**Citation leads.** HisOrder (FCPC'25, carded); GPOP (TOPC 2020); VEBO (PPoPP'19 poster);
ReCALL (HiPC'17); Pre-Select (ATC'19).

**Decision proposed.** reject as an Everygraph order; the DBG disagreement goes to T14 and
to an m1-09 thread-count check.
