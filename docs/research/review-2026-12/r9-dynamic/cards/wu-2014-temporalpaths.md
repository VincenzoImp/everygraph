---
id: wu-2014-temporalpaths
title: "Path Problems in Temporal Graphs"
authors: Huanhuan Wu, James Cheng, Silu Huang, Yiping Ke, Yi Lu, Yanyan Xu
year: 2014
venue: PVLDB 7(9) 2014
doi: 10.14778/2732939.2732945
record: crossref:10.14778/2732939.2732945
fulltext: https://www.vldb.org/pvldb/vol7/p721-wu.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2014-wu-temporal-paths.pdf sha256:5d66b18410fa21f797a7635f0fcec80f18cd0275b734ffa4ff4fe5bac8ccb54c
code: none found
read: partial
read_parts: [abstract, §1, §2 temporal graph model, §3 definitions and Lemmas 1–4, §4.1 edge stream, §4.2 Algorithm 1 and its bounds]
retrieved: 2026-11-30
area: r9-dynamic
cites: [holme-2012-temporal, casteigts-2012-tvg]
cited_by: []
---
**Problem and contract.** Four "minimum temporal paths" from a source over a time
interval [tα, tω]: earliest arrival, latest departure, fastest (least elapsed time) and
shortest (least total traversal time). A temporal edge is (u, v, t, λ): start time t and
traversal time λ; a path must have t_i + λ_i ≤ t_{i+1} (§2–3).

**How it works.** Subpaths of optimal temporal paths need not be optimal (Lemmas 1–4),
so Dijkstra-style greedy fails. Earliest-arrival and latest-departure paths are computed
in one scan of the *edge stream* — all temporal edges sorted by start time — in
O(n + M) time and O(n) space (Algorithm 1, §4.2); fastest paths need one scan per
distinct start time of the source's out-edges; shortest paths need per-vertex sorted
lists (§4.3–4.4).

**Results, with their conditions.** Not read in this pass (§6).

**Limits.** Single source; the edge-stream order is a global time order, not the
per-vertex neighbour order of a CSR.

**Takeaways for Everygraph.**
- *Time-respecting paths need a global time order of events*, not the neighbour-sorted
  adjacency. m7-05 defines temporal path semantics ("define, do not implement"). The
  storage consequence: a time-sorted event permutation (one u32/u64 per event) or a
  time-sorted copy of the event layer — the same structure m7-05's as-of sweep needs.
  One permutation serves both; m7-05's design note should say so.
- *Durations.* Many temporal datasets (calls, flights, sessions) have a traversal time or
  an end time. Everygraph's time role is one instant (graph-semantics § 2.6). Reserve a
  second time role (`end` or `duration`) in the column roles, so that interval edges do
  not need a format change later. Text only.
- *Semantics to fix in the definition:* strict (t_i + λ_i < t_{i+1}) or non-strict (≤),
  and whether λ = 0 is allowed; Wu uses ≤ and λ ≠ 0 (§2).

**Safe claims and do-not-claim.** Safe: "Earliest-arrival paths from one source take one
pass over the time-sorted events and O(n) memory (Wu et al. 2014, §4.2)." Do not claim
the same for fastest or shortest temporal paths.

**Citation leads.** Xuan, Ferreira, Jarry (journeys, 2003); TopChain reachability
(Wu et al. ICDE 2016); temporal betweenness (Buß et al. KDD 2020); Holme & Saramäki.

**Decision proposed.** adopt (definitions for m7-05's design note; reserve the duration
role and the time-sorted permutation); implementation deferred.
