---
id: afarin-2023-commongraph
title: "CommonGraph: Graph Analytics on Evolving Data"
authors: Mahbod Afarin, Chao Gao, Shafiur Rahman, Nael Abu-Ghazaleh, Rajiv Gupta
year: 2023
venue: ASPLOS 2023
doi: 10.1145/3575693.3575713
record: crossref:10.1145/3575693.3575713
fulltext: https://www.cs.ucr.edu/~nael/pubs/asplos23.pdf
local: /home/tux/graphlab/papers/dynamic/2023-afarin-commongraph.pdf sha256:f5de2133e7a4a47015301f740bd6fea6e48f1a3c39fea5cdb99529299e9c2969
code: none checked
read: partial
read_parts: [abstract, §1, §2 motivation (deletion vs addition cost), §3 direct hop, §4 triangular grid and Steiner-tree schedule, §5 setup and scalability text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [vora-2017-kickstarter]
cited_by: []
---
**Problem and contract.** Evaluate a monotone query (BFS, SSSP, SSWP, SSNP, Viterbi) on
many snapshots of an evolving graph over a time window.

**How it works.** Deletions cost about 3× additions in KickStarter's incremental model
(§2, Fig. 2, "nearly 3×"). CommonGraph computes the query once on the intersection of
all snapshots (the "common graph", a CSR that is never mutated), then reaches each
snapshot by *adding* its missing edges, kept as separate CSR batches (§3). Direct hop:
each snapshot from the common graph independently and in parallel. Work sharing: a
"triangular grid" of shared addition batches and a Steiner-tree schedule over it (§4,
Algorithm 1).

**Results, with their conditions.** 56-core Intel Xeon E5-2680, 520 GB (§5). 1.38–8.17×
over KickStarter (abstract). With a fixed total of updates, 75K-edge batches for 50
snapshots favour work sharing; 375K-edge batches for 10 snapshots favour direct hop
(§5, Fig. 9 text); work sharing wins beyond 23–35 snapshots depending on the benchmark.

**Limits.** Monotone kernels only. The common graph must be built first. Compared only
against KickStarter.

**Takeaways for Everygraph.**
- *For an append-only file the common graph is the earliest snapshot*, so every
  snapshot transition is additions only, and the transitions are exactly the runs. The
  as-of sweep of m7-05 (one pass over events in time order for monotone kernels) is
  CommonGraph's direct hop specialised to a chain. Evidence for m7-05 C5; no change.
- *Immutable base + per-batch CSR* is again the representation (as LSMGraph, LLAMA).
- If retraction runs ever exist, CommonGraph's trick — compute on the intersection, add
  forward — keeps the monotone kernels cheap; record it in the retraction note.

**Safe claims and do-not-claim.** Safe: "CommonGraph is 1.38–8.17× faster than
KickStarter on 5 monotone benchmarks over many snapshots (56-core Xeon)." Do not claim
anything for non-monotone kernels such as PageRank.

**Citation leads.** MEGA / "work-sharing over evolving graphs" follow-ups by the same
group (2024–2025); Tegra; Chronos; "stable vertex values" (Afarin et al. 2025).

**Decision proposed.** adopt as evidence for the as-of sweep; no format change.
