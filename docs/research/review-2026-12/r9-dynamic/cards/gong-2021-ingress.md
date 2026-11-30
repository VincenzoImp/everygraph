---
id: gong-2021-ingress
title: "Automating Incremental Graph Processing with Flexible Memoization (Ingress)"
authors: Shufeng Gong, Chao Tian, Qiang Yin, Wenyuan Yu, Yanfeng Zhang, Liang Geng, Song Yu, Ge Yu, Jingren Zhou
year: 2021
venue: PVLDB 14(9) 2021; extended as "Ingress: an automated incremental graph processing system", VLDB Journal 2024
doi: 10.14778/3461535.3461550 (journal: 10.1007/s00778-024-00838-z)
record: crossref:10.1007/s00778-024-00838-z; PVLDB doi from the paper's own reference line
fulltext: http://www.vldb.org/pvldb/vol14/p1613-gong.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2021-gong-ingress.pdf sha256:d0b65b15e634c8d419fcfbc893e7124eba7ddce1ce3b78b0ef96495c37a6f4d7
code: none found in this pass (a guessed repository URL did not exist)
read: full
read_parts: [all sections §1–§8, Algorithms 1–2, Theorems 1–3, Figures 5–10 and Table 3 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [mariappan-2019-graphbolt, vora-2017-kickstarter]
cited_by: []
---
**Problem and contract.** Turn a batch vertex-centric algorithm into an incremental one
automatically, choosing how much of the old run to remember.

**How it works.** An update is modelled as *cancellation* of old messages that are now
invalid and *compensation* with new messages (§3). Four memoization policies (§1):
memoization-free (keep only the final result; fits delta-based PageRank, whose sum
aggregation lets negative and positive deltas be applied to the old result),
memoization-path (keep the messages that form the parent paths; fits SSSP),
memoization-vertex (all vertex states per round; GCN forward), memoization-edge (all old
messages; the default, e.g. GraphSAGE with mean). Sufficient conditions for each policy are
checked with the Z3 SMT solver (§1).

**Results, with their conditions.** Twitter-2009, 1% updates: 8.89× faster than GraphBolt
on PageRank and 28.28× faster than KickStarter on SSSP, with 2.26% and 34.26% of their
space (Table 1, §1). Average 15.93× over earlier incremental systems (abstract).

**Limits.** Convergence-based PageRank: the incremental run reaches the same fixed point
within the tolerance, not the same bits. Distributed (GRAPE-based) runtime.

**Takeaways for Everygraph.**
- *Which results can be updated from the result alone* is a property of the algorithm:
  PageRank (sum aggregation, unique fixed point) needs no extra state; SSSP/BFS need the
  parent column; others need per-round state. This belongs in the per-algorithm capability
  sheet that r2/r11 propose (QUESTIONS.md, "a capability sheet per algorithm"): a field
  "update after append: none | from result | from result + parents | per-round state |
  recompute", with "result is equal to from-scratch: exact | to tolerance | no".
- For Everygraph's bit-identity promise, a PageRank updated by deltas is a *different
  result kind* (equal to tolerance only). It may serve as a warm start whose final
  iterations are recomputed, but then the bits depend on the start, so the planner must
  never use it silently for a deterministic request (same rule as the "fast" mode).

**Safe claims and do-not-claim.** Safe: "Delta-based PageRank can be incrementalized
without memoizing anything beyond the result (Ingress §1–2)." Do not claim equality
of the bits with a fresh run.

**Citation leads.** Layph (SIGMOD 2023, same group, layered incremental processing);
GRAPE incremental (Fan et al., "incrementalization of graph algorithms", SIGMOD 2017 /
TODS); delta-based PageRank (Maiter).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 3 policy details, § 4.1–4.3
conditions C1–C5, algorithms and Theorems 1–3, § 5 system and Z3 policy selection, § 6
experiments, § 7, § 8) were read now. New points: (1) *A ladder of state sizes.* Beyond
the previous result, the auxiliary state is O(1) for memoization-free, O(|V|) for
memoization-path, O(r|V|) for memoization-vertex and O(r|E|) for memoization-edge, r the
number of rounds (§ 3, "Space complexity"); the policy is chosen per algorithm from
sufficient conditions (inverse of the update function, partial aggregation, traceability,
single effective message), checked by Z3 in under 50 ms (§ 5.2, § 6.2). PageRank and PHP
are memoization-free (a delta restart from the converged values with cancellation and
compensation messages, § 4.1); SSSP and CC are memoization-path (§ 4.2). (2) *Correctness
is stated in exact arithmetic.* Theorems 1–3 say the restarted computation "converges to
the correct result"; floating-point order and the convergence tolerance are not
discussed. For PageRank the result is equal to a fresh run only to tolerance, as the card
already says. (3) *Speed against recomputation is not the argument for recomputing
PageRank.* With memoization-free PageRank, Ingress stayed faster than recomputation up to
|ΔG| = 20% of |G| on the Euro-Road graph (§ 6.3, Fig. 7), and was 1.07–47.55× faster than
its own recompute baseline at 1% updates (§ 6.2). Only GCN-forward (memoization-vertex)
became slower than recomputation, from 10% updates on. So Everygraph's rule "recompute
PageRank" rests on the determinism contract (equal to a fresh run), not on speed; the
synthesis is corrected accordingly. (4) Tornado "returns erroneous results" for SSSP and
CC because their output depends on the initial state (§ 6.1): independent evidence that
restarting a non-unique fixed point from an old state is unsafe. (5) Setup: AliCloud 52
vCPU, 384 GB; updates are random, equal numbers of insertions and deletions, 1% of |G| by
default (§ 6.1); policy-selection time is excluded from response times.

**Decision proposed.** adopt the capability-sheet field; defer the engine.
