---
id: koohi-2022-lotus
title: LOTUS: Locality Optimizing Triangle Counting
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2022
venue: PPoPP 2022
doi: 10.1145/3503221.3508402
record: crossref:10.1145/3503221.3508402
local: /home/tux/graphlab/papers/kernels/2022-koohi-lotus.pdf sha256:429946f7a8dbcd530b9787677ebf04d1303294a61ba4665ba31492482a09c024
code: not released (LaganLighter @ d2730ca44e8e472e93e1d62e0ee723f0bb2542ab, GPL-3.0, docs/8.0-lotus.md: "Source code: To be added")
read: full
read_parts: [§1–7, Algs. 1–3, Tables 1–9, Figs. 4–9] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2015-triangles]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** The 64K highest-degree nodes are hubs; a 256 MB triangular bit array of hub–hub edges; hub neighbours as u16 ids, non-hub as u32; three phases (hub pairs probed in the bit array, hub–non-hub intersections, non-hub merge); squared edge tiling.

**Results, with their conditions.** End-to-end including preprocessing (Table 5). 2 × Gold 6130 (32 cores): Twitter-2010 Lotus 6.7 s, GAP 32.7, GBBS 32.8; Friendster 56.7 vs 70.5 vs 76.4. Epyc 7702 (128 cores): Friendster 23.8 vs GBBS 24.5. Averages 2.2× over GBBS, 3.8× over GAP. Table 4: Friendster 4,173,724,142 triangles.

**Limits.** Gains shrink with large L3 and low skew (Friendster: 7.6% of edges touch a hub). Count only. No code.

**Takeaways for Everygraph.** An optional optimization for skewed graphs after the #51 baseline; the bit array and u16 lists are derived artifacts to declare to the planner. Test: hub-edge share on twitter-2010 vs Friendster; implement only above about 40%. Its Table 4 verifies #51's Friendster count.

**Safe claims and do-not-claim.** Do not claim it helps on Friendster or that it is reproducible (no code).

**Citation leads.** iHTL (koohi-2021-ihtl); GAP's WorthRelabelling heuristic.

**Decision proposed.** defer; experiment on twitter-2010 after #51.
