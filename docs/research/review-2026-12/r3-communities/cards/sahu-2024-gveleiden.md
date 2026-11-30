---
id: sahu-2024-gveleiden
title: Fast Leiden Algorithm for Community Detection in Shared Memory Setting (GVE-Leiden)
authors: Subhajit Sahu, Kishore Kothapalli, Dip Sankar Banerjee
year: 2024
venue: ICPP 2024
doi: 10.1145/3673038.3673146
arxiv: 2312.13936
record: openalex W4401409316 (openalex (via citegraph seeds); arXiv 2312.13936)
fulltext: https://arxiv.org/abs/2312.13936
local: /home/tux/graphlab/papers/communities/2024-sahu-gve-leiden.pdf sha256:3985e6cf2d229e732e0a929405057922f4f917cc49a49aa82da02d806a1d424f
code: https://github.com/puzzlef/leiden-communities-openmp @ f741a40 (MIT); file read: inc/leiden.hxx (copy at /home/tux/graphlab/sota-2026-11-26/papers/communities/code/gve-leiden.hxx), l. 219, 255–259, 412–448, 533–598
read: full
read_parts: [whole paper (arXiv v8): §1–§6, Algorithms 1–4, Table 2, Figs. 1–10; code read earlier]
retrieved: 2026-11-30
cites: [traag-2019-leiden, staudt-2016-plm, lu-2015-grappolo]
cited_by: [gilbert-2026-pleiden, sahu-2026-tracking]
area: r3-communities
---
**Problem and contract.** The fastest published CPU Leiden for one machine with the graph
in RAM. Modularity, asynchronous, not deterministic.

**How it works.** OpenMP loop over vertices in id order, `schedule(dynamic, 2048)`
(l. 219); community totals updated with `omp atomic` float adds (l. 259, 338); refinement
is the same scan function with a `REFINE` flag (l. 412–415, 533–553) and moves only
singletons (`atomic capture` on the community total). Per-thread collision-free hash
tables of size n (stated in the sketches paper, sahu-2024-sketches).

**Results, with their conditions.** Same machine as ours (FINDINGS "Idle-machine re-runs"
A, 32 threads): lj 1.02 s Q 0.7223; orkut 1.45 s Q 0.6636. Paper: sk-2005 (3.8 B edges)
9.4 s on 2× Xeon Gold 6226R, 64 threads.

**Limits.** Graph and O(n)·threads tables in RAM; no budget. Id order costs 2–3 modularity
points on lj and orkut (ADR 0015). Connectivity is not guaranteed under races (earlier review).

**Takeaways for Everygraph.**
- It is the speed reference of DESIGN § 6 for in-RAM Leiden; it has nothing for out of core.
- Its id-order sweep is the most I/O-friendly order there is (one sequential read per
  sweep) and is also the order that loses quality on graphs with id locality. That is the
  tension of `synthesis.md` § 2.

**Safe claims and do-not-claim.** Safe: "GVE-Leiden visits in id order and is not
deterministic" (code). Do not claim: any GVE time on Friendster on our machine (never run).

**Citation leads.** Sahu's dynamic and low-memory papers (sahu-2026-tracking,
sahu-2026-lowmemlpa, sahu-2024-sketches); ν-Leiden (GPU).

**Decision proposed.** monitor (reference baseline; runs belong to the experiments step).

**Full read (round 2, 2026-11-30).** Paper (arXiv v8, ICPP'24 version) now read in full, beside the earlier code read.
Facts: asynchronous ("introduces variability into the final result"); per-thread
collision-free tables of size N (O(T·N) memory — the m4-19 pattern); threshold scaling
(start 0.01, divide by 10 per pass), at most 20 iterations per pass, stop aggregating
when communities shrink less than to 0.8×. **Greedy refinement beat randomized
refinement in both time and modularity on their 13 graphs (Figs. 1–2)** — evidence that
our greedy default costs no quality at one iteration, though it says nothing about the
asymptotic guarantees. Time split: 46% local moving, 19% refinement, 20% aggregation,
63% in the first pass. Two Xeon Gold 6226R (2 × 16 cores), 64 threads; sk-2005 (3.8 G
edges) in 9.4 s. Modularity vs NetworKit Leiden +25% on average, mainly road and k-mer
graphs (NetworKit's greedy, lock-based refinement is weak there); vs original Leiden
−0.3%. **Original leidenalg with ModularityVertexPartition produced disconnected
communities on webbase-2001 and sk-2005 through floating-point precision** (gains
scaled by total weight vanish) — independent support for our fixed-point integer gains
(`level.rs` `GAIN_SCALE`). Social graphs spend most time in aggregation.
