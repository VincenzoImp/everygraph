---
id: beamer-2015-gap
title: The GAP Benchmark Suite
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015 (v4 2017)
venue: arXiv
arxiv: 1508.03619
record: openalex:W1807272711
fulltext: https://arxiv.org/abs/1508.03619v4
local: /home/tux/graphlab/papers/kernels/2015-beamer-gap.pdf sha256:7a84108f196fcfc570432ea1fb4e35ae3f713bf06026c5a839f5a48d60228c16
code: https://github.com/sbeamer/gapbs @ 941462c7c42e786e4e006a9211b0576ef78d23f7 (BSD-style, UC Regents)
read: full
read_parts: [§1–3, App. A, Table 1; src/bfs.cc:46–260 (BUStep and TDStep re-checked by the area author), sssp.cc:65–140, cc.cc:25–140, benchmark.h:31–122, graph.h:98–145, sliding_queue.h] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: [azad-2020-gapframeworks, dhulipala-2018-gbbs, dong-2024-pasgal, wheatman-2024-byo]
---
**Problem and contract.** A specification of six kernels (BFS with parents, SSSP distances, PageRank to Σ|Δ| < 1e-4, CC, BC from 4 sources, TC) on five graphs, with reference code. Rules (§2.3): one layout for all kernels; conversions and relabelling timed; original labels in outputs; one implementation for all graphs; only SSSP's Δ per graph; 64 trials for BFS/SSSP, 16 for PR/CC/BC, 3 for TC.

**How it works.** BFS: direction-optimizing; the parent array starts at −out_degree so top-down counts scout edges without offset reads (bfs.cc:81, 118); bottom-up with bitmaps scans each unvisited node's in-list in order and stops at the first frontier neighbour (BUStep, bfs.cc:46–64); top-down sets parents by CAS (TDStep, bfs.cc:67–89); α = 15, β = 18. SSSP: Δ-stepping with thread-local bins and bucket fusion below 1000 entries. CC: Afforest (the text still says Shiloach–Vishkin). Verifiers per kernel.

**Results, with their conditions.** The specification paper has no timing tables. Our official orkut run: GAP BFS with parents 0.0156 s vs ours 0.0836 s; SSSP f64 0.185 vs 0.232; CC 0.0127 vs 0.0181; PageRank 0.456 vs 0.505 (R file).

**Limits.** Text older than the code; PR tolerance allows summation-order noise; no determinism requirement.

**Takeaways for Everygraph.** **GAP's bottom-up step already yields our deterministic parent** (the first frontier neighbour in a sorted list is the smallest parent at depth d−1); only top-down rounds race. So our 5.4× BFS gap is not the price of determinism. An issue-sized rewrite: −degree encoding in the parent array, bitmap frontier in bottom-up, thread-local queue buffers, and `fetch_min` on the parent in top-down (with a separate visited bit). Expected to close most of the gap with determinism kept (inference). GAP's rules are the right fairness rules for our official numbers; check that ours time the parent pass and allocation as GAP's trial time does. Memory: 8 B per node index, 4 B per neighbour (8 B weighted), out and in for directed graphs.

**Safe claims and do-not-claim.** Safe: the GAP rules as listed. Do not claim "GAP CC = Shiloach–Vishkin".

**Citation leads.** Azad IISWC'20; ordered GraphIt (bucket fusion); Afforest.

**Decision proposed.** adopt the GAP rules and the BFS techniques; experiment: deterministic-parent DO-BFS as above (P2).
