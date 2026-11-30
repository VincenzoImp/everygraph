---
id: lecuyer-2021-gorderreplication
title: "[Re] Speedup Graph Processing by Graph Ordering"
authors: Fabrice Lécuyer, Maximilien Danisch, Lionel Tabourier
year: 2021
venue: ReScience C 7(1), #3
doi: 10.5281/zenodo.4836230
record: datacite:10.5281/zenodo.4836230 (Zenodo; not in Crossref)
fulltext: https://doi.org/10.5281/zenodo.4836230
local: /home/tux/graphlab/papers/storage/2021-lecuyer-gorderreplication.pdf sha256:8d25df75988bd50132ac65396cdefeffce7662d8a861248f6f321d283333e18c
code: https://github.com/lecfab/rescience-gorder (SWH swh:1:dir:e318a0ad72f81e2cb2af1ca614d1c171dd3f0909; not cloned, licence not checked)
read: full
read_parts: [§1–5, Tables 1–3, Figs. 1, 3–6, S1]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, lim-2014-slashburn, balaji-2018-reordering, boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** An independent replication of wei-2016-gorder: ten orders
(Original, Random, MinLA, MinLogA, RCM, InDegSort, ChDFS, simplified SlashBurn, LDG, Gorder
w = 5), nine kernels, nine datasets (the original eight plus epinion). Their own CSR and
kernel code; Gorder's unit heap taken from the authors' code (§2.3).

**How it works.** Re-implements the kernels from the paper's short descriptions (§2.1: NQ
sums neighbour degrees; PR 100 iterations, α = 0.85; DS greedy; Diam 5,000 SSSP). SlashBurn
is simplified (one hub per step, isolated nodes only, §2.3). MinLA/MinLogA by local search;
simulated annealing did no better (Fig. 3). perf/ocperf cache counters (§3.5).

**Results, with their conditions.** SGI UV2000, Xeon E5-4650L 2.6 GHz, 128 GB, 20 MB L3;
kernels single-threaded (not stated otherwise).
- Gorder is first in 40 of 81 series; RCM first in 24, ChDFS in 16 (Fig. 6a). The
  original paper had Gorder outranked once. RCM wins BFS, SP and Diam; ChDFS wins DFS
  (§3.3).
- Against the input order: "10 to 50% faster than without ordering" (§1); on sdarc runtime
  −15% to −50% with the same CPU-execution time, a 3× cut of cache stall (§3.5, Fig. 1).
  Up to 2.5× for Diam on sdarc against the input order, 3.7× against Random (PR, wiki).
- The input order beats MinLA and MinLogA (§3.3).
- Ordering time (Table 2, seconds): Gorder livejournal 118, twitter 25,475 (7.1 h), sdarc
  32,488 (9.0 h); RCM 10 / 158 / 406; InDegSort 1 / 30 / 85; ChDFS 1 / 54 / 76. Gorder
  throughput falls from 380 K edges/s (pokec) to 60 K edges/s (sdarc): not linear. Their
  hardware is 2–5× slower than the original's for the same codes.
- PR cache (Table 3): L1 miss sdarc Original 19.0% → Gorder 9.3%, RCM 11.0%, ChDFS 11.8%;
  Random 23.4%.
- Window w from 64 to 2,048 gives 3% more PR speed than w = 5 on flickr (Fig. 4).

Labelled arithmetic (their numbers): Gorder on twitter costs 25,475 s; RCM costs 158 s and
is within a few percent of Gorder on most kernels (Fig. 5, Fig. 6a; exact ratios only in
bars). So against RCM, Gorder's extra 25,317 s must be repaid by the small remaining gap:
thousands of runs, as the authors say citing balaji-2018-reordering (§4).

**Limits.** Kernel implementations differ from the original (descriptions were short);
SlashBurn simplified; per-kernel ratios only in figures; no memory, size or determinism
numbers; Random is the only added baseline. Single-threaded kernels on a NUMA machine.

**Takeaways for Everygraph.** The replication moves the weight from Gorder to cheap
traversal orders: RCM and DFS orders are as good in half the cases for 1–2% of the cost.
This supports m1-09's arms (BFS order: BFS 0.31–0.64, PageRank 0.59 on Friendster, 218 s
sequential there) and argues against adding Gorder. If a kernel-locality order is ever
wanted, test RCM (a BFS from low-degree starts, deterministic with id tie-breaks) before
anything heavier. Cheapest test: an `rcm` arm in `lab/m1-09-hierarchy-order/src` beside
`bfs`, bits and A/B kernels.

**Safe claims and do-not-claim.** Safe: an independent replication confirmed Gorder as best
on average but found RCM or ChDFS faster in about half of 81 series (Fig. 6a), and Gorder
ordering times of 7.1 h (twitter) and 9.0 h (sdarc) on an E5-4650L (Table 2). Do not claim:
exact per-kernel ratios (figures only); that Gorder is "always best".

**Citation leads.** balaji-2018-reordering (amortization, already carded); Then et al. VLDB
2014; Stanton–Kliot KDD 2012; Corneil et al. 2003 (BFS diameter).

**Decision proposed.** reject (Gorder, on this evidence); prefer traversal orders (BFS, RCM)
for any kernel-locality arm.
