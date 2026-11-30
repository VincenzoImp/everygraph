---
id: blelloch-2012-internal
title: Internally deterministic parallel algorithms can be fast
authors: Guy E. Blelloch, Jeremy T. Fineman, Phillip B. Gibbons, Julian Shun
year: 2012
venue: PPoPP '12, 181–192
doi: 10.1145/2145816.2145840
record: openalex:W1979201594
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2012-blelloch-internally-deterministic.pdf sha256:64e6a0dafec7593150d6c1c688a4e066640b51d180738a60cf0be65422d3f126
read: full
read_parts: [§1–7, Fig. 3–6, Tables 1–3]
retrieved: 2026-11-30
area: r7-trust
cites: [bocchino-2009-default]
cited_by: [shun-2014-phaseconcurrent, nguyen-2014-dig, gottesburen-2022-deterministic, arteaga-2014-bitrep]
---
**Problem and contract.** Defines the levels (§1): data-race free; *external determinism*
(determinate: same output for the same input, executions may differ); *internal
determinism* (for any input there is a unique trace: the dependence DAG with every
operation, argument and return value, at a chosen abstraction level, §2); functional;
synchronous. Claim: internally deterministic algorithms are natural and fast. Pseudo-
random numbers are allowed if derived from a seed that is part of the input (§2).

**How it works.** Nested fork-join; logically parallel operations on shared state must
commute and be linearizable (Steele 1990). Building blocks (§3): priority write (writeMin),
priority reserve/check, a history-independent hash table, disjoint sets with an
asymmetric link. *Deterministic reservations* (§5.2, Fig. 3) parallelize greedy loops:
in rounds, take a prefix of the remaining iterates in priority order; reserve phase
(priority-reserve on what the iterate touches), commit phase (commit if the reservation
held), failed iterates retry next round. Deterministic if the prefix size is chosen
deterministically; prefix size trades failed work against parallelism (§5.2). BFS:
priority write picks the parent; frontier keeps sequential queue order (§5.3).

**Results, with their conditions.** 32-core Nehalem X7560 (4 sockets), 64 hyperthreads,
Cilk++, median of 3; graphs: random (10^7 n, 5·10^7 m), rMat (2^24 n, 5·10^7 m), grids.
Table 2 (weighted average seconds, 1 thread / 64 threads):
| problem | deterministic | non-det. comparator | det ÷ non-det at 64 thr |
|---|---|---|---|
| BFS | 7.136 / 0.314 | ndBFS 5.4 / 0.28 | 1.12× (1.32× at 1 thr) |
| MIS | 0.782 / 0.054 | ndMIS 1.649 / 0.056 | 0.96× (det faster) |
| spanning forest | 6.016 / 0.326 | Galois-ST 12.39 / 1.136 | 0.29× (other algorithm) |
| MSF (Kruskal) | 14.666 / 0.785 | serial 8.41 | 1.7× serial at 1 thr |
| sample sort | 2.812 / 0.089 | stlParallelSort 3.606 / 0.151 | 0.59× |
| remove duplicates | 1.034 / 0.042 | serial 0.882 | — |
Spanning forest prefix = 0.02|E|, < 10% failed reservations (§5.3). Speedups mostly > 16.

**Limits.** Comparisons are often against a different algorithm (the Galois codes),
which Nguyen et al. 2014 criticize (nguyen-2014-dig §5.3). No community detection,
label propagation, coloring or k-core. No floating-point reductions. 2012 hardware.

**Takeaways for Everygraph.**
1. Vocabulary for question (3): our ADR 0014 promise is *external* determinism of the
   output (bits), held across threads, budgets and regimes; our Leiden is close to
   *internal* determinism per sub-round (decisions against frozen state, commutative
   integer commits). Use these terms in ADR 0014 and cite this paper and Bocchino 2009.
2. Unique-answer kernels need only external determinism and cost nothing extra if the
   output is canonical (BFS levels, WCC partition labelled by smallest id, k-core
   numbers, triangle counts). Choice-bearing outputs need a priority rule: BFS *parent*
   by writeMin (cost 1.12× here), spanning forest and MIS by deterministic reservations
   (≈ 1× or faster). Greedy coloring fits deterministic reservations or Jones–Plassmann
   with seeded priorities (not in this paper).
3. Deterministic reservations is the same shape as our sub-rounds: a prefix of a
   priority order, reserve against frozen state, commit what holds. Their prefix rule
   (fixed fraction of the remaining work) is a cheaper knob than our fixed count of
   sub-rounds per level (level.rs: clamp(next_pow2(n_level/65,536), 4, 1,024)).

**Safe claims and do-not-claim.** Safe: "for BFS, MIS, spanning forest and sorting,
internally deterministic algorithms ran within 1.12× or faster than non-deterministic
ones on 32 cores (Blelloch et al. 2012)". Do not claim this for local-moving
community detection: it was not studied.

**Citation leads.** Steele 1990 POPL (commutativity and determinacy); Shun et al. 2012
SPAA greedy MIS/matching (kernels/2012-blelloch-greedy-mis.pdf); PBBS; Leiserson et al.
2012 DotMix; Bocchino et al. POPL 2011 (safe nondeterminism).

**Decision proposed.** adopt (terminology in ADR 0014; priority-write/reservation
patterns for future kernels with choices: BFS tree, spanning forest, coloring).
