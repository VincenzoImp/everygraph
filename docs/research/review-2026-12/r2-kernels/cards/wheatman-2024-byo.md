---
id: wheatman-2024-byo
title: BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9)
doi: 10.14778/3665844.3665859
record: openalex:W4401352238
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/byo-vldb24.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: https://github.com/wheatman/BYO (not cloned)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 2–6; Table 5 partly garbled, prose used] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2018-gbbs, shun-2013-ligra, beamer-2015-gap, azad-2020-gapframeworks]
cited_by: []
---
**Problem and contract.** Compare 27 graph containers on 10 GBBS algorithms × 10 graphs through a thin container API (NeighborSet: map, size, optional early exit and parallel map; GraphContainer: map_neighbors, num_vertices, optional degree, num_edges).

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Xeon Gold 6338 (64 cores), 16 channels. The minimal API is 1.16× slower than the full one on average (no early exit: LDD 3× on Kron; no parallel map: k-core 1.8× on Twitter). Containers vs CSR: 1.11–1.44×; compressed variants 1.10–1.23× slower than uncompressed. Frameworks (Fig. 6): GAP 1.6× faster than BYO; GBBS ≈ BYO; 1.7× over Ligra; about 4× over GraphBLAS.

**Limits.** Undirected, unweighted; Fig. 6 not like for like (they say so).

**Takeaways for Everygraph.** Our `Source` trait is BYO's container API in all but name; early exit and degree are the must-haves, parallel map inside a list matters for hubs. Same-framework compression was slower here, consistent with ADR 0004 and the planner's raw tier for traversals. Bytes per edge vary 2–10× by graph: the cost model should use measured per-graph bytes.

**Safe claims and do-not-claim.** Safe: "With a fixed framework, container choice changes average time by 1.1–1.4× vs CSR (64 cores)." Do not claim compression never helps (they note it is needed at 100 B+ edges).

**Citation leads.** CPAM, Aspen, Terrace (r9-dynamic).

**Decision proposed.** monitor; evidence for the Source API shape (r11).
