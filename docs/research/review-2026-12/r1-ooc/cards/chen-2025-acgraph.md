---
id: chen-2025-acgraph
title: "ACGraph: An Efficient Asynchronous Out-of-Core Graph Processing Framework"
authors: Dechuang Chen, Sibo Wang, Qintian Guo
year: 2025
venue: PACMMOD 3(6), art. 290 (SIGMOD 2026)
doi: 10.1145/3769755
arxiv: 2511.07886
fulltext: https://arxiv.org/abs/2511.07886
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/acgraph-2511.07886.pdf sha256:ca3f97983b29b92e3628741eaed91dd0329da84742910905f977b219117d62ea
code: https://github.com/CUHK-DBGroup/ACGraph (no licence file, per the earlier review)
record: S2:e600c867fdc7896485e391b00e2da1c84a916727
read: full
read_parts: [all 27 pages of arXiv v1: §§ 1–8, Algorithms 1–3, Tables 1–2, Figs. 1–17 (bar values on log scales not quoted)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, kim-2022-blaze, papon-2024-cave, liu-2017-graphene, wang-2026-chunkgraph, yang-2024-seraph, yang-2024-grafu]
cited_by: [liao-2026-kedagraph]
---
**Problem and contract.** Semi-external processing on one SSD with little memory, with
asynchronous execution for algorithms that converge under any order (BFS, WCC by label
propagation, 10-core, SSPPR and PageRank by forward push), and a synchronous mode (MIS).

**How it works.** 4 KiB blocks are the scheduling unit; a worklist with a queue of cached
blocks served before a priority queue of uncached ones; a block whose vertices are
reactivated while in memory is processed again at once (§ 4.1–4.2). io_uring, the executor
threads also issue I/O ("adaptive thread distribution", § 4.5). Hybrid storage: lists of
degree ≤ 2 stored in memory with no extra metadata, by reordering and "virtual vertices"
(§ 5.2).

**Results, with their conditions.** 2 × Xeon Gold 5218 (64 threads), 377 GB, one 1 TB PCIe
SSD (6 GB/s), kernel 5.8, `O_DIRECT`, 3 runs, end-to-end time including loading; 256 MB pool
for all systems. **§ 3.1, Fig. 2:** with synchronous WCC, Belady's OPT, a near-OPT policy and
LRU differ by under 0.7% in bytes read, and a pool of 20% of the graph cuts reads by only
about 10% ("disk read reduction scales near-linearly with cache pool size"); for synchronous
BFS, OPT at 20% cuts reads by 25–29%. § 3.2: synchronization stalls: Blaze averages 2.4 GB/s
against a 4.1 GB/s peak, CAVE 0.27 against 2.3 GB/s. Speed-ups over Blaze up to 15.21×
(k-core), over CAVE up to 12.34× (Fig. 8); Galois in memory 1.13–3.51× faster than ACGraph
(BFS, WCC, k-core, PR), with Galois's load time excluded. Read inflation 4.8 bytes per edge on
Friendster BFS against a 4-byte minimum (Fig. 10). MIS (synchronous): 2.0–2.3× over Blaze
with equal I/O volume, from the pipeline alone (§ 6.4). Pool 1–16% of the graph: flat
(Fig. 14); "insensitive to cache pool size once it exceeds a modest threshold (e.g., 40 MB)".

**Limits.** Asynchronous results are order-dependent for sums (PageRank by push) and the
paper's "PageRank" is forward push to r_max = 10⁻¹⁰, not power iteration. No licence file.

**Takeaways for Everygraph.**
- **Fig. 2 is direct evidence for synthesis § 2.2 lesson 1 and T5:** for whole-graph passes
  the replacement policy does not matter, and bytes fall about linearly with the resident
  share, as `(1 − f)` predicts.
- The pipeline (I/O issued by the compute threads, no barrier stall) gave 2.0–2.3× at equal
  bytes in synchronous MIS: an upper reference for what overlap (H2) can give on a
  frontier kernel, on their machine.
- Tiny lists resident with the index: same idea as ChunkGraph (§ 2.4 candidate).
- The handoff's "about 20–25 s on Friendster PageRank" is a forward-push run read off a
  log-scale chart: not comparable and not quotable (synthesis § 9).

**Safe claims and do-not-claim.**
- Safe: in ACGraph's trace study of synchronous WCC, OPT, LRU and a near-OPT policy differed
  by under 0.7% in bytes read, and a 20% pool cut reads by about 10%.
- Do not claim: a time in seconds for ACGraph on Friendster; that it computes PageRank by
  power iteration.

**Citation leads.** Blaze, CAVE, Galois; forward-push PPR; KLA; io_uring studies (Jasny'26).

**Decision proposed.** evidence for T5 and H2; tiny-list residency to the § 2.4 experiment;
asynchronous mode rejected for order-sensitive kernels (D14).
