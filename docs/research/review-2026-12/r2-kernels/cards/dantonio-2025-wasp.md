---
id: dantonio-2025-wasp
title: Wasp: Efficient Asynchronous Single-Source Shortest Path on Multicore Systems via Work Stealing
authors: Marco D'Antonio, Thai Son Mai, Philippas Tsigas, Hans Vandierendonck
year: 2025
venue: SC 2025, 2109–2125
doi: 10.1145/3712285.3759872
record: crossref:10.1145/3712285.3759872
fulltext: https://research.chalmers.se/publication/549745/file/549745_Fulltext.pdf (CC BY 4.0; ACM returns 403 to scripts)
local: /home/tux/graphlab/papers/r2-kernels/2025-dantonio-wasp.pdf sha256:54659c9db12c8f9751ec83ebefdee8f65e3e473df1ffbb6b906cbc394ed09068
code: https://github.com/DIPSA-QUB/wasp @ 7dc65fbbb2cee97ad0fb0d00bedb954b105824e9 (BSD-3-Clause, a GAP fork)
read: full
read_parts: [abstract, §1–7, Figs. 4–8, Tables 2–4, App. A; src/sssp.cc, src/bfs.cc, include/bucketing/*.h, containers/chunk.h, leaves.h] (delegated to the gaps reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, dong-2021-rho-stepping]
cited_by: []
---
**Problem and contract.** SSSP distances (no parents), non-negative weights, int32 or float32 builds (no f64).

**How it works.** Per-thread Δ-buckets of 64-vertex chunks; the current bucket is a Chase–Lev deque; no barriers: an idle thread steals full chunks tier by tier (NUMA) only from victims whose current level ≤ its own next level. Relaxation by CAS-min. Leaf pruning (degree-1 vertices never pushed), splitting lists > 2^20 entries, pull-before-push for degree ≤ 8 (undirected). Δ default 1.

**Results, with their conditions.** 2 × EPYC 7713 (128 cores) and 2 × Xeon Gold 6438Y+ at 128 threads, one source, integer weights 1–255 except natural-weight graphs, Δ tuned per code and graph. Table 2, geomean speed-up of Wasp: 1.67× over Δ*-stepping, 1.83× over GAP, 3.86× over GBBS, 2.19× over ρ-stepping (EPYC), inflated by Mawi (21–382×). Fig. 5a (EPYC): orkut Wasp 0.10 s, Δ* 0.11, GAP 0.13; Friendster (68.3 M, 2.58 B) 1.49 vs GAP 1.72; Road-USA 0.10 vs GAP 0.22, GBBS 5.13. The text says Wasp "starts slow" with few threads and catches GAP at about 16 threads or more (Fig. 6).

**Limits.** Two-socket servers, no 16-thread headline data; integer weights; no parents; no f64; a linear bucket scan per advance (inference: quadratic in levels per thread with Δ = 1); stale BFS code with racy parents.

**Takeaways for Everygraph.** On social graphs at our scale Wasp is unlikely to beat GAP much (1.3–1.4× at 128 threads, parity near 16). Its three schedule-free optimizations (leaf pruning, list splitting, pull-before-push for small degrees) can be tried in our synchronous `sssp.rs` behind a flag. Distances are schedule-independent, also in floats if every addition uses the same precision (inference: the least fixed point of a monotone rounded relaxation); parents by a deterministic pull post-pass. Run it as a same-machine reference (int32/float32 builds) on orkut, twitter-sym and an OSM road; drop the asynchronous idea for social graphs if it is under 1.15× over GAP there.

**Safe claims and do-not-claim.** Safe: "Wasp reports 2.2× geomean over tuned baselines at 128 threads, mostly from road and hub-dominated graphs (SC'25 Table 2)." Do not claim a gain at 16 threads or on social graphs.

**Citation leads.** AdaMW (FCPC'25); Toward efficient asynchronous SSSP (IPDPSW'25, 10.1109/IPDPSW66978.2025.00220).

**Decision proposed.** experiment: a same-machine reference run; trial the three optimizations in sssp.rs; do not port the scheduler.
