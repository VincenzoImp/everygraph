---
id: wen-2025-practicalbfs
title: Techniques for Practical Parallel BFS and SSSP
authors: Richard Wen, Quinten De Man, Laxman Dhulipala
year: 2025
venue: FCPC@PPoPP 2025 (CC BY 4.0)
doi: 10.1145/3711708.3723448
record: openalex:W4410037283
fulltext: local copy of the ACM PDF (CC BY)
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/fcpc25-deman.pdf sha256:e70799c9cd165c6384b256e439256fc924f88565279f4779ae6b1a3dd75b0cee
read: full
read_parts: [§1–3, Tables 1–2, Figs. 1–2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs, dhulipala-2018-gbbs]
cited_by: []
---
**Problem and contract.** Distance-only BFS queries (preprocessing allowed) and SSSP queries after contraction.

**How it works.** Graph-type test: two BFS rounds from a sample; a blow-up of hundreds means dense, under 10 sparse. Direction switch on depth × |frontier| × average degree > n. Bottom-up checks neighbours in descending degree order. Sparse graphs: fixed blocks in a job pool and 8–16 threads instead of 96. Degree-sorted relabelling, 2 MB pages. SSSP: contract degree ≤ 4 vertices by Luby rounds until < 10^6 remain, Δ-stepping (Δ = 2^20) on the core, uncontract.

**Results, with their conditions.** 4 × Xeon Platinum 8160, 192 hyper-threads, mean of 10 sources. BFS (Fig. 1, bars only): 1.15–2× over GBBS on dense graphs, 3–6× on sparse. SSSP (Table 2): NA road Δ-stepping 8.3 s vs 1.9 s with contraction; LJ 0.25 vs 0.16; ER 0.54 vs 0.57.

**Limits.** No code; preprocessing time not reported; descending-degree lists conflict with ascending-id lists; distances only.

**Takeaways for Everygraph.** Our smallest-id parent rule needs ascending-id lists; relabelling nodes by degree keeps both (inference). The two-round blow-up test is a cheap, deterministic graph-type rule for the planner with a seeded sample. Thread cap and block pool for sparse frontiers fit our level loop; test our BFS on roadnet-ca at 4, 8, 16 threads. Contraction is a derived representation for repeated road SSSP (#91).

**Safe claims and do-not-claim.** Safe: "On roads, 8–16 threads beat 96 for BFS on a 4-socket machine." Do not quote the 1.15–2× over GBBS as a table value.

**Citation leads.** Parallel contraction hierarchies (ICS'25, 10.1145/3721145.3725744); HisOrder (FCPC'25).

**Decision proposed.** experiment: the thread cap or pool and the blow-up test; defer contraction until #91.
