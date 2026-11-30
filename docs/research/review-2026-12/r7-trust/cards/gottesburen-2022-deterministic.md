---
id: gottesburen-2022-deterministic
title: Deterministic Parallel Hypergraph Partitioning
authors: Lars Gottesbüren, Michael Hamann
year: 2022
venue: Euro-Par 2022: Parallel Processing, LNCS 13440, 301–316
doi: 10.1007/978-3-031-12597-3_19
record: crossref:10.1007/978-3-031-12597-3_19 ; arxiv:2112.12704
fulltext: https://arxiv.org/abs/2112.12704 (v1, 23 Dec 2021; text read is the arXiv version)
local: /home/tux/graphlab/papers/kernels/2021-gottesburen-det-mtkahypar.pdf sha256:7598e4f87694d9c1b60b5569bbba5848da6b48f7836d1bd0ca0994680d6cf707
code: https://github.com/kahypar/mt-kahypar (not read)
read: full
read_parts: [§1–5, Alg. 1–4, Fig. 1–7; refinement merge details §3.4 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal, bocchino-2009-default]
cited_by: []
---
**Problem and contract.** Deterministic Mt-KaHyPar: same partition for the same input
and seed at any thread count. Three local-moving phases are made deterministic:
community detection (Louvain on the bipartite graph), clustering coarsening, and label-
propagation refinement.

**How it works.** Synchronous local moving (Alg. 2, after Hamann et al. distributed
Louvain): split vertices into sub-rounds with reproducible randomness; in a sub-round
compute each vertex's best move against unmodified state, then approve and apply.
- Random split (§2): 256 fixed chunks regardless of threads; each chunk seeded by (seed,
  first index); 8-bit tags; parallel counting sort by tag gives sub-round boundaries.
- Volume updates (§3.1): float adds are order-dependent, so updates are collected and
  sorted by (community, node), then applied per community; adds and subtractions are
  sorted separately.
- Contraction: remap ids by prefix sum; stable counting sort by community; one thread
  per community aggregates its coarse edges in that order.
- Coarsening (Alg. 4): opportunistic atomic weight, then overweight moves sorted by
  (target, weight, id) and admitted in order. Ties by a hash seeded with the vertex.
- Refinement: approve moves per block pair by a merge-style scan respecting balance.

**Results, with their conditions.** AMD EPYC 7742 (2×64 cores), 1 TB, g++ 9.2 -O3,
94 hypergraphs (set B: VLSI, SuiteSparse, SAT; up to 2·10^9 pins), k ∈ {2, 4, 8, 16, 32,
64}, ε = 0.03, 5 seeds (564 instance/k pairs in the comparisons).
- Sub-rounds (§4.4, Fig. 1): "the number of sub-rounds either does not affect solution
  quality, or using fewer sub-rounds even leads to better quality". Coarsening: 2 best
  in quality but 12% slower than 3 (oscillation slows convergence); 3 chosen.
  Preprocessing (Louvain): little quality effect; 16 kept because their float-update
  sort gets slower with more vertices per sub-round. Refinement: 1 narrowly best.
- Self-relative speedup, full run (§4.5): geometric mean 3.91, 7.04, 12.79, 21.32, 28.73,
  29.09 at 4, 8, 16, 32, 64, 128 threads; maxima 4.9, 8.7, 15.8, 29.1, 48.9, 72.6.
- Det (SDet) vs non-det (S) at 64 threads (Fig. 6): S faster on all but 158 of 564
  instances and "never by a factor of more than 2". Quality: S slightly better; the
  biggest loss is in coarsening; deterministic preprocessing even improves quality (§4.7).

**Limits.** Partitioning, not modularity-maximizing Leiden; the det vs non-det gap is
for the whole pipeline (initial partitioning and FM are shared); quality is measured as
connectivity, not modularity. Float volume updates are
made deterministic by sorting, which costs O(n log n) per sub-round.

**Takeaways for Everygraph (question 2).**
1. Same design as our deterministic Leiden (sub-rounds, frozen state, ordered commits),
   and they report ≤ 2× vs non-det at 64 threads with speedups still rising to 64 threads.
   The visible difference is the number of sub-rounds: they use 16 for Louvain, 3 for
   coarsening, 1–5 for refinement, fixed; we use clamp(next_pow2(n_level/65,536), 4, 1,024),
   i.e. 64–128 on lj/orkut. Cheapest test: det Leiden on lj and orkut with sub-rounds
   forced to {4, 16, 32, 64, 128}, 8 and 16 threads, interleaved; record time, sweeps,
   modularity (seeds 0–4). If 16 keeps modularity within seed spread and lowers time,
   change the rule (lab/m1-04 rule L64k).
2. Their 256-chunk tag split is a parameterless, thread-independent shuffle; ours draws
   per node or per group of 16 with Philox: equivalent determinism; no change.
3. Our commits are cheaper than theirs: fixed-point i64 volumes need no sort
   (hallberg-2014-integer). So the sort they pay is not our cost.
4. Watch the multi-socket note: speedups flatten past 64 threads (second socket). On a
   7950X (one socket, 16 cores) this does not explain our plateau at 8 threads.

**Safe claims and do-not-claim.** Safe: "deterministic parallel local moving in
Mt-KaHyPar was at most 2× slower than the non-deterministic version on 564 instances at
64 threads (Gottesbüren and Hamann 2022)". Do not claim Leiden can reach the same ratio.

**Citation leads.** Hamann et al. 2018 (distributed synchronous Louvain); Gottesbüren et
al. ALENEX 2025 "Deterministic Parallel High-Quality Hypergraph Partitioning" (doi
10.1137/1.9781611978759.17; local kernels/2025-gottesburen-detjet.pdf, DetJet); BiPart
(Maleki et al. PPoPP 2021); Cong and Bader 2005 random permutation.

**Decision proposed.** experiment (sub-round count sweep; it is the cheapest lever the
literature points to).
