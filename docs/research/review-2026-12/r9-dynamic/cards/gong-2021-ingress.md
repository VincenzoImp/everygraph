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
read: partial
read_parts: [abstract, §1 incl. Table 1 text, §2 model and examples (delta PageRank, SSSP), §3 cancellation/compensation overview, policy list]
retrieved: 2026-11-30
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

**Decision proposed.** adopt the capability-sheet field; defer the engine.
