---
id: jia-2026-fastcc
title: "FastCC: A System-Algorithm Co-Design for Connected Components Computation on Large Power-Law Graphs"
authors: Menghan Jia, Yongquan Fu, Yiming Zhang, Xinhai Chen, Dongsheng Li
year: 2026
venue: ACM TACO 23(2), art. 48 (June 2026), 25 pages
doi: 10.1145/3803020
record: crossref:10.1145/3803020
fulltext: owner download (ACM DL, CC BY-NC-ND 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-jia-fastcc.pdf sha256:e21bf04d3b359af7cfe4885ae46dab38e9c947d6f5ea939dc42d4402cf2b54a2
code: https://doi.org/10.5281/zenodo.16890804 (not read)
read: full
read_parts: [§1–7, Algs. 1–4, Tables 1–8, Figs. 1–8; references skimmed]
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, sutton-2018-afforest, beamer-2015-gap]
cited_by: []
---
**Problem and contract.** Connected components (WCC on the undirected view) on
power-law graphs in shared memory. Output: a label per vertex; the root's component gets
the root's id, the rest get ConnectIt's union-find labels. No canonical labelling.

**How it works.** BFS sampling with a fixed plan (§3–4):
- The root is the highest-degree vertex, found during CSR construction (§3.1).
- One push step only: the root's adjacency list is split by edge index over the
  workers, and each worker writes `label = root` to its slice of neighbours, without
  checks or atomics (Alg. 1).
- Then pull only: each worker owns a fixed vertex range and keeps a private frontier of
  its unlabelled, non-isolated vertices (Alg. 2). A pull round scans each frontier vertex's
  list and stops at the first neighbour labelled `root` (early exit). Labels written in
  this round are visible at once ("relaxed synchronization", Alg. 3), so a label can
  travel several hops in one round. The frontier is compacted in place. One barrier per
  round.
- Completion: ConnectIt's union-find, unchanged, on the vertices still unlabelled
  (Alg. 4, §3.1).
- Workers are MPI processes over shared memory (shmget), one single-threaded process
  per core (§3.2, §5.1).

Alg. 4 as printed loops `while q1 > 0`. A vertex outside the root's component never
finds a root-labelled neighbour, so it stays in the frontier and the loop would not end.
The code must stop when the frontier stops shrinking; the paper does not say so.

**Results, with their conditions.** 2 × Xeon MAX 9462 (64 cores), HBM2e in cache mode,
512 GB, `numactl -i all`, mean of 5 runs, "algorithm-execution time" (load and CSR
build excluded). Second machine: 2 × Xeon Platinum 8558P (96 cores, DDR5), four graphs.
- **The headline "10.6–55.5× (average 37.8×) over ConnectIt and vGraph" is the mean, per
  graph, of FastCC's speed-up over all 12 baselines in Table 3**, slow non-sampling ones
  included (SV, LP, LTJ, JYT, BFSCC, ECL-CC). Recomputed from Table 3: TW 56.1×,
  UK 10.5×, K27 55.4×, which matches the stated range. The conclusion (§7) states a
  different range, 4.97–38.6× (average 23.1×).
- **Against the best baseline per graph (Table 3, 9462):** IC 1.60×, TW 3.06×, HP 2.28×,
  UK 1.28× (all over GAP's Afforest, "UF-neighbor"); K25–K29 1.62–2.38× (over vGraph).
  Clueweb12 (42.6 G edges): 19.2× over vGraph, the only baseline that did not run out of
  memory.
- **Against ConnectIt's best sampling variant:** 1.54× (UK) to 7.17× (K27).
- **Without HBM (Table 5, 8558P, computation time):** over GAP Afforest TW 3.3×
  (0.024 vs 0.080 s), UK 1.3× (0.186 vs 0.241), Kron26 3.5×, Kron27 3.3×.
- Peak memory (Table 6, whole run with CSR build): TW 25.2 GB vs ConnectIt 82.8 and
  GAP 44.6; the gain is mostly in preprocessing (streamed chunk build, as vGraph).
- Ablations (Figs. 6–8, Table 8): a random root varies TW from 0.050 to 0.203 s; the
  fixed root without edge splitting is 76% slower than a random root on Kron26; relaxed
  synchronization cuts the remaining pull time on TW from 0.091 to 0.034 s. After the
  first push, pull with early exit reads 72% of the edges push would on TW and 3.5% on
  Kron26; on UK it reads 74× more (load ratio 0.013), yet one push step still wins
  overall because relaxed rounds label 57% of the remaining vertices in the second round.
- Not compared: GBBS, Galois, Ligra; any run at 16 threads; Friendster.

**Limits.** Authors: designed for power-law graphs with a giant component reachable from
the top hub; road graphs and graphs with many mid-size components are not evaluated.
Ours: the main results run on HBM; every baseline is in its default configuration on the
authors' machine; the sampling phase depends on the giant component containing the
maximum-degree vertex; the "relaxed" pull reads other workers' labels without
synchronization (benign in C here, a data race by the letter of the C++ model).

**Takeaways for Everygraph.**
- **The WCC frontier has moved, but by about 1.3–3.5×, not 10–55×.** Against GAP's
  Afforest on its own machine FastCC is 1.3–3.5× faster at 64–96 cores. Our WCC is
  1.43× slower than GAP's Afforest on orkut at 16 threads (synthesis § 2). If the ratio
  holds at 16 threads, the gap to FastCC is about 2–5× on social graphs. Where: m3-05
  (components), P5 (same-machine references). Condition: power-law graphs with one
  giant component.
- **The design keeps our answer unique.** The set reached from the root is the root's
  component for any schedule, so the relaxed pull (a chaotic, Gauss–Seidel-like sweep)
  and the edge-split first step change only the time. Labels are made canonical
  afterwards (minimum id per component), as for every WCC strategy we have (T8). Rust
  needs relaxed atomic loads and stores for the label array (almost free, T14).
- **Parts that transfer:** the root from the stored degrees (free in `.eg`); one
  edge-split push from the hub; per-worker vertex ranges with private, in-place
  compacted frontiers; pull with early exit and in-round visibility; union-find only on
  what is left. Cost: a second WCC strategy under the existing contract, about 300
  lines in the lab. Risk: graphs where the max-degree vertex is not in the giant
  component (fall back to the current sampling). Alternatives: our current
  Afforest-like sampling; ConnectIt's BFS sampling.
- Cheapest falsifiable test: a lab arm in P5 or the WCC part of m3-22 — orkut,
  twitter-sym and Friendster at 16 threads, FastCC-style sampling against our `cc` and
  GAP's Afforest, labels hash-identical after canonicalization. Kill if under 1.3× over
  our `cc` on twitter-sym and Friendster.
- Streamed form: the pull phase reads each unlabelled vertex's list once per round, so
  it is a fit for a semi-external run only if rounds are few (TW: most labels in round 2,
  Fig. 8). Not a reason to change T8.

**Safe claims and do-not-claim.** Safe: "FastCC is 1.3–3.1× faster than GAP's Afforest
on four real power-law graphs at 64 cores with HBM (Jia et al. 2026, Table 3), and
1.3–3.5× on DDR5 at 96 cores (Table 5)." Do not claim "10–55× over ConnectIt": that
figure is a mean over twelve baselines, most of them non-sampling.

**Citation leads.** vGraph (NUMA-aware BFS sampling, [17]); ECL-CC CPU; ConnectIt's
BFS sampling; GreenGraph500 entries using FastCC.

**Decision proposed.** experiment (a lab arm, P5 / m3-22): the gap to the frontier is
real but moderate, and the design keeps the unique answer.
