---
id: wei-2016-gorder
title: Speedup Graph Processing by Graph Ordering
authors: Hao Wei, Jeffrey Xu Yu, Can Lu, Xuemin Lin
year: 2016
venue: SIGMOD 2016 (Proc. 2016 International Conference on Management of Data), pp. 1813–1828
doi: 10.1145/2882903.2915220
record: crossref:10.1145/2882903.2915220
fulltext: author copy (local PDF; the repository also ships it as paper.pdf)
local: /home/tux/graphlab/papers/storage/2016-wei-gorder.pdf sha256:6cf8931cb081ac7824a7c8e3dbe591712496393e6102c57ac076b2c157b85bb4
code: https://github.com/datourat/Gorder @ 7ccdfe9315641525dd3e4c445b208ad010260dd6 (MIT); clone /home/tux/graphlab/scratch/competitors/Gorder
read: full
read_parts: [§1–5, Algorithms 1–5, Theorems 2.1–3.5, Tables 1–10, Figs. 1, 5–9, Appendix Exp-A–D, Figs. 11–15; code main.cpp:53, Graph.cpp:144–200 (Transform), 415–623 (GorderGreedy), 652– (RCMOrder), UnitHeap.cpp:69–80]
retrieved: 2026-11-30
area: r5-storage
cites: [lim-2014-slashburn, boldi-2011-llp, boldi-2004-webgraph]
cited_by: [lecuyer-2021-gorderreplication, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, balaji-2018-reordering, li-2025-amortized, drescher-2023-boba, zhou-2024-gograph, graphbrew-2026]
---
**Problem and contract.** A vertex order that cuts CPU cache misses for any graph
algorithm, without changing the algorithm or the data structure. Results do not change;
only ids. Objective: maximize F(φ), the sum of S(u, v) over pairs at most w = 5 apart in
the order, with S = common in-neighbours (siblings) + edges between u and v (§2, Eq. 1–3).
NP-hard (Theorem 2.1). Single machine, in RAM, single-threaded ordering.

**How it works.** GO-PQ (Algorithm 2): a greedy best-neighbour heuristic. Start at the
vertex of largest in-degree. Repeatedly append the unplaced vertex with the largest score
against the last w placed vertices. Keys change by ±1 when a vertex enters or leaves the
window (its neighbours and its in-neighbours' out-neighbours). The priority queue is a
"unit heap": a doubly linked list by key plus a head table; lazy updates keep a negative
`update` field and fix the list only on increments or at pop (Algorithms 3–5); 8 billion
updates on Flickr needed only 0.66 billion list moves (§3.3). Out-degree > √n vertices
("huge nodes") are skipped in sibling updates (§3.2; Kendall τ 0.7 against no pruning on
Flickr). Time O(Σ d_out(u)²) (Theorem 3.4); space O(n) plus the graph. 1/(2w)-approximation
(Theorem 3.1).

Code (read): `main.cpp:53` seeds `rand()` with `time(0)`, but the ordering never calls it.
`Graph::Transform` (`Graph.cpp:144`) first renumbers the graph by an RCM-like BFS order
(`RCMOrder`, `Graph.cpp:652`, `std::sort` by degree without a tie rule) and only then runs
`GorderGreedy` (`Graph.cpp:415`). The paper does not mention this RCM pre-pass. The first
vertex is the first of maximal in-degree in id order (strict `>`); heap ties follow list
position. Zero-degree vertices go to the end (`Graph.cpp:623`). So the order is a
deterministic function of the input ids and the libstdc++ `std::sort`, single-threaded.

**Results, with their conditions.** Machine: Core i7-4770 (8 MB L3), 32 GB, g++ 4.9.2.
Kernels single-threaded (Appendix Exp-A adds 4 threads). PR 100 iterations; NQ, PR, Diam
once; others 10 runs, total time. Eight directed graphs, 30 M–1.9 B edges (Table 2).
- Against the original ids (the input order): Fig. 9 shows Gorder faster in 69 of 72
  (graph × kernel) cases against all orders; "best speedup over Original larger than 2"
  (§4 Exp-2). Per-kernel ratios against Original are only in Fig. 9 bars; not read as
  numbers. Readable: Diam (Table 10) twitter Original 48,238 s → Gorder 32,808 s (−32%),
  sd1-arc 50,784 → 30,202 s (−41%), LiveJournal 3,040 → 2,556 s (−16%).
- Cache (Tables 3, 4, 6, 7, perf): PR L1 miss ratio Flickr 52.1% → 37.9%, sd1-arc
  58.4% → 31.5%; L3 references sd1-arc 180.0 B → 79.5 B.
- Ordering time (Table 8–9): LiveJournal 39.5 s, twitter 5,339 s (1.48 h), sd1-arc
  5,665 s (1.57 h); RCM 144 s and DegSort 5.9 s on twitter.
- Not measured: compressed size, memory of the ordering, determinism, multi-threaded
  ordering, input-order sensitivity.

Labelled arithmetic (their numbers). Break-even on twitter for Diam (5,000 SSSP runs):
saved 48,238 − 32,808 = 15,430 s per Diam run, cost 5,339 s → pays in 0.35 of one Diam run.
For a PageRank of 100 iterations it needs the Fig. 9 ratio, not read. Against RCM, which is
nearly as good and takes 144 s, Diam saves 40,730 − 32,808 = 7,922 s per run.

**Limits.** The authors': the ordering is offline; graph updates degrade Gscore without
recomputation (Fig. 15). Ours: (1) "Original" is the input order, the right baseline, but
the per-kernel gains are only in a bar chart; (2) the code's RCM pre-pass means the published
Gorder is "Gorder after RCM", which the paper does not say; (3) Diam is the most favourable
kernel for break-even (≥ 30,000 s runs); (4) no compression measurement; (5) O(Σ d_out²) is
bad for symmetric hub-heavy graphs, the huge-node pruning helps only for out-degree > √n;
(6) single-threaded (koohiesfahani-2021-localityanalysis Table II: 5,697 s on Twitter-MPI,
4,894 s on Friendster, 19–33 GB).

**Takeaways for Everygraph.**
- Not a candidate for the compaction order (m2-24, m1-09): no size evidence, single-threaded
  greedy with a linked-list heap, hours on twitter-scale graphs. m1-09's cheap orders give
  the same kernel shape: BFS order 0.31–0.64 BFS and 0.59 PageRank on Friendster; DBG 0.54
  PageRank on Friendster (m1-09 `results/README.md` kernel table).
- Its score is a useful lens for our kernels: siblings (shared in-neighbours) dominate pull
  PageRank reuse. The log-gap cost (m1-09 gate) measures gaps within one list, which is
  "type I" locality in koohiesfahani-2021-localityanalysis; Gorder targets types II–III.
  The two objectives differ; a store order chosen for size need not be the best for
  kernels.
- Determinism: the code is deterministic for a given input and libstdc++, but its RCM
  sort has no tie rule; a port must add id tie-breaks (D14). Licence MIT; read only.
- Cheapest falsifiable test, if ever wanted: run the clone on lj (39.5 s in the paper)
  under an 8 GB limit, then feed the permutation to m1-09's eval for bits and PageRank A/B.

**Safe claims and do-not-claim.** Safe: on an i7-4770, single thread, Gorder ran Diam 32–41%
faster than the input ids on twitter and sd1-arc (Table 10) and took 1.5 h to compute on
those graphs (Table 9); Gorder beat 9 other orders in 69 of 72 cases in the authors' runs
(Fig. 9). Do not claim: a per-kernel speed-up figure for PR or BFS from this paper (bar
chart only); anything about compression; that the code is the algorithm alone (it runs RCM
first); that the replication found the same ranking (it did not, see
lecuyer-2021-gorderreplication).

**Citation leads.** Then et al. VLDB 2014 (MS-BFS, BFS256); Chierichetti et al. KDD 2009;
Stanton–Kliot KDD 2012 (LDG); Fisher et al. best-neighbour maxTSP heuristic; Ailamaki et
al. VLDB 1999. Citers: parent chase (G).

**Decision proposed.** reject as a storage or compaction order; monitor as a kernel-locality
reference (its objective informs m1-09's choice of kernel benchmarks, not the format).
