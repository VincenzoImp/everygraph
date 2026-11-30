---
id: krause-2025-detjet
title: Deterministic Parallel High-Quality Hypergraph Partitioning
authors: Robert Krause, Lars Gottesbüren, Nikolai Maas
year: 2025
venue: 2025 Proceedings of the Conference on Applied and Computational Discrete Algorithms (ACDA), 222–236
doi: 10.1137/1.9781611979084.17 (Crossref also returns 10.1137/1.9781611978759.17 with the same metadata)
record: crossref:10.1137/1.9781611979084.17 ; arxiv:2504.12013
fulltext: https://arxiv.org/abs/2504.12013 (v2, 12 May 2025)
local: /home/tux/graphlab/papers/kernels/2025-gottesburen-detjet.pdf sha256:dfc1e18f636396b04297a8787d036aefc55fc9d9e0eac3ae1066e557e942c538
code: https://github.com/kahypar/mt-kahypar/tree/rk-nm/new-deterministic (not read)
read: partial
read_parts: [abstract, §1, §6 (deterministic coarsening: prefix doubling, swap prevention), §7.1 setup, §7.2 (deterministic coarsening, re-read 2026-11-30 round 2), §7.3–7.5 text, Table 1, Appendix B; §2–5 (Jet, flows) skimmed. r3-communities read the whole paper (its card krause-2025-detjet, read: full)]
retrieved: 2026-11-30
area: r7-trust
cites: [gottesburen-2022-deterministic]
cited_by: []
---
**Why this work (extra lead from the area lead).** Follow-up of gottesburen-2022-
deterministic; it closes most of the det/non-det gap in a local-moving pipeline, which is
our question (2).

**Problem and contract.** Deterministic multilevel hypergraph and graph partitioning
with the quality of the non-deterministic default; same result for any thread count.

**How it works (the parts relevant to us).**
- Prefix-doubling sub-rounds in coarsening (§6): start with one vertex per sub-round for
  100 sub-rounds (sequential), then double the sub-round size each time, up to 1% of the
  vertices. Reason: in the first synchronous sub-round all clusters are singletons, while
  asynchronous code lets early merges inform later moves.
- Swap prevention (§6): if u wants v's cluster and v wants u's in one sub-round, keep
  one as target (heavier cluster wins). Everygraph already has a rule for singletons
  ("two singletons never swap", level.rs).
- Jet refinement (§4): a refinement whose rounds are naturally synchronous, with a
  deterministic rebalancer; deterministic flows on top of a non-deterministic max-flow,
  because the resulting bipartition is unique (§5).

**Results, with their conditions.** AMD EPYC 9684X (one socket, 96 cores), 64 threads;
94 hypergraphs + 38 irregular + 33 regular graphs; k ∈ {2, 8, 11, 16, 27, 64, 128},
ε = 0.03, 5 seeds.
- DetJet matches the quality of non-deterministic Mt-KaHyPar-Default and is 15% slower
  in the geometric mean, with a few hypergraph outliers ≥ 4× (§7.5, Table 1). **This
  ratio compares two different refinement algorithms** (DetJet's Jet refinement against
  the default's parallel FM) over the whole partitioner; it is not the price of
  determinism for one algorithm.
- The like-for-like number is the coarsening, a synchronous clustering by local moving
  (the step closest to Leiden's local moving): the earlier and the improved deterministic
  coarsening are **16% and 24% slower** than the non-deterministic coarsening in the
  geometric mean, "due to overheads incurred by the approval step and more frequently
  synchronizing threads" (§7.2). Coarsening is a minority of the total time (App. C).
- Sub-rounds: prefix doubling runs 100 one-vertex sub-rounds, then doubles the sub-round
  size up to 1% of the vertices, so a coarsening pass has about 200 sub-rounds (§6) —
  more than our 64–128, not fewer. The earlier schedule used r = 3 random sub-rounds.
- Over the earlier deterministic mode (SDet): 1.18× better quality (1.42× on irregular
  graphs). Self-relative speedup of Jet: 22.5× average, 55× max on 64 cores, about 12×
  at 16 cores (§7.4, on an EPYC 7702P).
- Appendix B: prefix doubling alone gives no final-quality gain (refinement compensates);
  swap prevention and a rating-function bug fix do.

**Limits.** Partitioning objective (connectivity, cut), not modularity; the 15% is a
whole-pipeline ratio; Jet is a refinement algorithm without an analogue in Leiden.

**Takeaways for Everygraph.** (Corrected 2026-11-30, round 2, after r3-communities §2.5.)
1. Like-for-like, deterministic synchronous clustering costs 1.16–1.24× its asynchronous
   twin at 64 cores, with about 200 sub-rounds per pass. So the price of determinism in a
   local-moving step can be near 1.2×; our 2.4–3.0× for Leiden is not a law. The 1.15×
   whole-pipeline figure must not be cited as that price.
2. Their cost is per-sub-round overhead (approval step, synchronization), not the number
   of sub-rounds as such: they use more sub-rounds than we do. Fewer sub-rounds raised our
   own work 1.4–2.3× (lab m1-04, as r3 reports). So E1 must profile the phases of a
   sub-round (decide, barrier wait, commit) and add swap prevention as an arm, rather than
   cut the number of sub-rounds.
3. Fixing correctness bugs moved quality more than schedule tricks (their App. B):
   compare det and fast Leiden decisions on small graphs for unexplained differences.

**Safe claims and do-not-claim.** Safe: "deterministic synchronous clustering in
Mt-KaHyPar costs 16–24% more time than its non-deterministic version at 64 cores
(Krause et al. 2025, §7.2)". Do not cite the 1.15× as a price of determinism (it compares
two refinement algorithms); do not transfer either ratio to Leiden without measuring.

**Citation leads.** Gilbert et al. Jet (their [21]); Maas et al. graph benchmark sets
([40]); KaMinPar; Picard–Queyranne (unique min cuts).

**Decision proposed.** experiment: a phase profile of a deterministic sub-round and swap prevention, inside r3's E1; prefix doubling only as a secondary arm.
