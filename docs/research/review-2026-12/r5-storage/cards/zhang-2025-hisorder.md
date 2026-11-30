---
id: zhang-2025-hisorder
title: "HisOrder: A Historical Frontier-Aware Graph Reordering for Efficient BFS"
authors: Xinmiao Zhang, Xiaorong Qin, Lei Zhang, Cheng Liu
year: 2025
venue: FCPC '25 (1st FastCode Programming Challenge, PPoPP 2025 workshop), pp. 14–18
doi: 10.1145/3711708.3723445
record: crossref:10.1145/3711708.3723445
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-zhang-hisorder.pdf sha256:4a34ef54303a44d9197eca850c299a9dbff13d79dfcd9bd656239b8c0e755cb5
code: none found
read: full
read_parts: [all 5 pages: §1–5, Alg. 1, Tables 1–3, Fig. 3]
retrieved: 2026-12-01
area: r5-storage
cites: [zhang-2025-frontorder, chen-2022-corder, faldu-2019-dbg, wei-2016-gorder]
cited_by: []
---
**Problem and contract.** FrontOrder's method (same group, same month) applied to the GAP
BFS kernel for the SpeedCode competition. Not a duplicate of FrontOrder, but a 5-page
variant with no new technique.

**How it works.** As FrontOrder: 8 BFS samples, BFS level per sample as the feature,
K-means (K = 32) with Hamming distance, deduplicated features and lazy centroid updates
(Alg. 1), then hot and cold vertices dealt over 128 KB partitions (§3–4). Extra changes for
the contest: 1-byte distances and removal of isolated and degree-1 vertices before BFS (§4).

**Results, with their conditions.** 24 cores, 96 GB, GAP BFS with direction optimisation.
Four small-diameter graphs: COL (1.1 M nodes, 113 M edges), SOC (4.9 M, 85.8 M), WEB (6.6 M,
300 M), SYN (10 M, 1 B). Traversal speed in BTEPS (Table 3): original 28.91, 7.32, 19.17,
24.13; Corder 33.10, 8.31, 20.25, 27.33; HisOrder 36.35, 9.60, 22.79, 28.69. Average 1.20×
over the original order from the order; 1.29× more from the two extra changes (Fig. 3).
Preprocessing: only "2.92–12.92× faster" from deduplication; no absolute time.

**Limits.** No reorder time, no sampling time, no other kernel, no thread count stated for
the runs; the sources of the sampled BFS and of the timed BFS are not said to differ.

**Takeaways for Everygraph.** None beyond FrontOrder's card. The 1-byte distance array is a
plain BFS-kernel trick (levels < 256 on small-world graphs), already a kernel choice, not a
storage one.

**Safe claims and do-not-claim.** Safe: on GAP BFS over four graphs, HisOrder gave 9.60
BTEPS on SOC against 7.32 (original) and 8.31 (Corder) (Table 3). Do not claim: any
preprocessing cost or a gain on other kernels.

**Citation leads.** None new.

**Decision proposed.** reject (same reasons as FrontOrder).
