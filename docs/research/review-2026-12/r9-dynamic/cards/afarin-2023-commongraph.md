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
read: full
read_parts: [all sections §1–§7, Tables 2–5, Figures 8–11 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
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

**Full read (2026-11-30, continuation round).** The evaluation (§ 5 results, Tables 2–5, Figures 8–11),
related work and conclusion were read now; with the earlier read of § 1–§ 5 setup the
paper is read in full. New points: (1) *The setup is a mixed feed.* 50 snapshots, each
75,000 changes split evenly between additions and deletions (about 0.01% of LiveJournal);
host with 56 cores and 520 GB (§ 5). Speed-ups over KickStarter: 1.02–7.91× with direct
hops, 1.38–8.17× with work sharing (Table 4); direct hop wins below about 23–35
snapshots, work sharing above (Fig. 8). The gain grows with the share of deletions
(Fig. 10), and the breakdown shows it comes from avoiding deletion processing and graph
mutation (Fig. 11). (2) *Consequence for Everygraph.* An append-only `.eg` file has nested
snapshots: the common graph of any set of snapshots is the earliest one, and every hop is
additions only. CommonGraph's main gain (turning deletions into additions) is therefore
already free for Everygraph; what transfers is the parallel direct hop from one stored
result to each later time point (Table 5 estimates 51–396× with enough cores, the
longest single hop against sequential KickStarter), which is the monotone continuation of
§ 5 of the synthesis applied per time point. (3) Memory use of the per-snapshot results is
not reported. Only monotone kernels (BFS, SSSP, SSWP, SSNP, Viterbi) are evaluated.
Takeaway unchanged; its weight for append-only data is lower than the headline suggests.

**Decision proposed.** adopt as evidence for the as-of sweep; no format change.
