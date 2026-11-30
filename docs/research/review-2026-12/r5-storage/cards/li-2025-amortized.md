---
id: li-2025-amortized
title: "Amortized Cost in Graph Reordering: Why BFS Ordering Deserves More Attention"
authors: Shang-Lin Li, Tung-Wei Kuo
year: 2025
venue: SSDBM 2025 (article 2, 12 pages)
doi: 10.1145/3733723.3733730
record: openalex:W4411469363; crossref:10.1145/3733723.3733730
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-li-amortized.pdf sha256:255e25309ad087c8da4982f882b4d9b9d21791a9efed22fb39e31f5bd3224581
code: none found
read: full
read_parts: [§1–6, Tables 1–5, Figs. 2–11 (bar and line charts: values read only where the text states them)]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, wei-2016-gorder, arai-2016-rabbitorder, drescher-2023-boba, lim-2014-slashburn]
cited_by: []
---
**Problem and contract.** Amortized cost = T_reorder / (T_before − T_after): the number of
kernel runs that pay for a reorder; ∞ when there is no gain (§2.3). Compares the input order,
a BFS order, Gorder (window 5), RCM, DegSort, Hub Sort, Hub Clustering and DBG on Ligra.

**How it works.** BFS order: BFS from one random vertex, neighbours in input order, no
sorting inside a level; vertices not reached are appended in input order (§3.2). It differs
from RCM in three ways: random start instead of the lowest degree, no sort by degree, only
the start's component. 20 random starts hit the largest component at least 16 times on every
graph (Table 3). **Reorder time includes the edge-list → CSR conversion** for every method
(§4.2.2).

**Results, with their conditions.** Intel i9-9900K (8 cores, 16 threads; thread count of
the runs not stated), 128 GB, Ligra kernels: BC, Bellman–Ford SP, PageRank, PageRank-Delta,
Radii. 12 real graphs: 4 directed (pokec, flickr, liveJournal, pld-arc, Table 4) and 8
bipartite (Table 5); BA and Powerlaw-Cluster graphs of 1 M nodes.
- PageRank-Delta amortized cost on pokec / liveJournal: Gorder 111.28 / 77.68 runs, RCM
  24.93 / 19.29 (Table 1).
- Average speed-up: BFS order 24%, RCM 26% (§4.2.1, Fig. 2); degree orders are negative on
  pokec and liveJournal (Fig. 2f, Table 2).
- BFS order has the lowest amortized cost in 47 of 60 cases and ∞ once, against 8–15 times
  for the others; on average 25% below RCM and 80% below Gorder and the degree orders
  (§4.2.3).
- BA graphs: every order's cost rises with density m; PC graphs: BFS and RCM speed-ups grow
  with clustering p, near 100% at p = 1 (Figs. 6–7, 11).

**Limits.** (1) **8 of 12 real graphs are bipartite with a constructed input order:** right
side ids 0…r−1, then the left side (§4.1.1). That puts every edge across a large id gap, so
any traversal order gains; the paper says BFS order "achieves greater acceleration on
bipartite graphs" for this reason (§4.2.1). The headline "90% lower on bi-fkr" is such a
case. (2) The start vertex is random and not seeded in the text: not reproducible as
described. (3) Speed-ups are bar charts; only Table 1 gives numbers. (4) No compressed size,
no BFS kernel, no WCC timing (MIS and CC changed iteration counts and MIS size, §6).

**Takeaways for Everygraph.** Supports m1-09 and m2-24 in a narrower form than the abstract:
on the four non-bipartite graphs a single BFS order is about as fast as RCM for traversal
kernels and much cheaper than Gorder (Table 1). It gives no evidence on bits per entry, where
m1-09 measured BFS order at −10% to +6%. Use: BFS order stays the cheap traversal order, with
a fixed start (lowest id of the largest component, or a seeded choice) for D14. The metric
"runs to break even" is the right one for `explain()` (synthesis § 6).

**Safe claims and do-not-claim.** Safe: on Ligra, an 8-core i9-9900K, and 12 graphs of which
8 bipartite, a BFS order had the lowest amortized reorder cost in 47 of 60 cases (§4.2.3); on
pokec and liveJournal PageRank-Delta, Gorder needed 111 and 78 runs to repay, RCM 25 and 19
(Table 1). Do not claim: the 90% figure without "bipartite graph with sides numbered apart";
any effect on compression; a deterministic BFS order from this paper.

**Citation leads.** Parallel RCM (Karantasis et al., SC'14); SeqDFS; the butterfly-counting
degree-sort variant for bipartite graphs.

**Decision proposed.** adopt the metric (break-even runs) in `explain()`; BFS order stays an
m1-09/m2-24 candidate with a deterministic start; no new arm.
