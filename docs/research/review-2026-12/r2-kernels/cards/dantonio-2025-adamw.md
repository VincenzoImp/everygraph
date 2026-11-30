---
id: dantonio-2025-adamw
title: Relax and don't Stop: Graph-aware Asynchronous SSSP
authors: Marco D'Antonio, Kåre von Geijer, Thai Son Mai, Philippas Tsigas, Hans Vandierendonck
year: 2025
venue: FCPC@PPoPP 2025
doi: 10.1145/3711708.3723446
record: crossref:10.1145/3711708.3723446
fulltext: QUB research portal copy (CC BY 4.0)
local: /home/tux/graphlab/papers/kernels/2025-dantonio-adamw.pdf sha256:3f097c190d50c1987322ee85bfed8deb293bc6d2352dc42b13b6e9fe619d90f8
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, zhang-2020-ordered-graphit, meyer-1998-delta-stepping]
cited_by: [dantonio-2026-mind-the-gap]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Sample 100,000 weights; use Wasp if average degree > 8 or mean/median < 2, else a MultiQueue; Δ = median(W)/d if d > 8, else T·median(W)/d; leaves not re-queued when > 10% of vertices; bidirectional relaxation for neighbourhoods within one cache line.

**Results, with their conditions.** 2 × EPYC 7713, 128 threads, 8 FCPC graphs: preprocessing 0.012–0.067 s (8.8% of SSSP time on average); close to each scheduler tuned per graph (Fig. 3, log scale); FCPC winner, 150.9 vs 52.6 M edges/s geomean for the runner-up.

**Limits.** Competition paper; figures only; asynchronous.

**Takeaways for Everygraph.** Δ = median(sampled w) / average degree is a cheap default for our Δ*-like kernel; with a fixed-seed sample and without the thread-count factor T it is data-only, so only speed depends on the machine. Test: heuristic Δ vs swept best Δ on orkut, road-USA and a natural-weight graph.

**Safe claims and do-not-claim.** Do not generalize beyond the 8 graphs and 128 threads.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment: the default-Δ heuristic (without T).
