---
id: shun-2013-ligra
title: Ligra: A Lightweight Graph Processing Framework for Shared Memory
authors: Julian Shun, Guy E. Blelloch
year: 2013
venue: PPoPP 2013
doi: 10.1145/2442516.2442530
record: openalex:W2000041758
local: /home/tux/graphlab/papers/kernels/2013-shun-ligra.pdf sha256:68a7f17865e8c06c06cd1ce20662a25fa664d8cba082f8bd8604386ff1a4ecc7
code: https://github.com/jshun/ligra @ 8763202ef09ebf8c5f7d7787cf72f3ca55efbe4c (MIT)
read: full
read_parts: [§1–7, Tables 1–2; ligra/ligra.h:236–272, vertexSubset.h, vertex.h:13–29, apps/BFS.C:26–56] (delegated to a helper of the frameworks reader; the ligra.h threshold re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** A minimal shared-memory framework: edgeMap and vertexMap over vertexSubsets.

**How it works.** A vertexSubset is sparse (id array) or dense (bool[n]); edgeMap goes dense when |U| + Σdeg > m/20 (ligra.h:238, 261); dense mode pulls with a sequential early-exit inner loop.

**Results, with their conditions.** 4 × 10-core E7-8870, 80 threads. Twitter: BFS 0.321 s; one PageRank iteration 2.91 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Memory (32-bit default): symmetric 4 B per adjacency + 16 B per node. Determinism: sparse rounds race; dense rounds pick the first frontier in-neighbour. One file per algorithm (`apps/X.C` with `Compute`): see Extensibility in synthesis.md.

**Safe claims and do-not-claim.** Safe: the edgeMap threshold and API. Do not use its 2013 times as a frontier.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; experiment: write-min parent in sparse rounds (same test as beamer-2015-gap).
