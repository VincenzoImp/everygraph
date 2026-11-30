---
id: balaji-2018-reordering
title: "When is Graph Reordering an Optimization? Studying the Effect of Lightweight Graph Reordering Across Applications and Input Graphs"
authors: Vignesh Balaji, Brandon Lucia
year: 2018
venue: IISWC 2018 (pp. 203–214)
doi: 10.1109/IISWC.2018.8573478
record: openalex:W2904687209; crossref:10.1109/IISWC.2018.8573478
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30; replaces the CMU course-page copy, which is no longer at its recorded path
local: /home/tux/graphlab/papers/r5-storage/2018-balaji-reordering.pdf sha256:58425b7e443804f3df392d0bd08bf5b7b1c0c3eed9b1218a802a48ad26943b9c (slides: /home/tux/graphlab/papers/storage/2018-balaji-reordering-slides.pdf)
code: https://github.com/CMUAbstract/Graph-Reordering-IISWC18 (not cloned)
read: full
read_parts: [§I–VII, Algorithm 2, Tables I–V, Figs. 4–8 captions and text (bar heights not readable as text)]
retrieved: 2026-12-01 (full read of the owner copy)
area: r5-storage
cites: []
cited_by: [zhang-2025-hisorder, barik-2020-vertexreordering, chen-2022-corder, chen-2026-rebo, li-2025-amortized, mehrotra-2024-graphbenchsok, zhang-2025-frontorder]
---
**Problem and contract.** When does a lightweight order (Hub Sorting = frequency-based
clustering, Hub Clustering, Rabbit) give an end-to-end gain, reordering time included?
GAP and Ligra kernels, in memory, shared memory.

**How it works.** Hub Sorting: vertices with degree above the average get the first ids, in
descending degree; the others keep their input order (§II-C). Hub Clustering: same without
the sort. Out-degree for pull kernels, in-degree for push. A predictor, Packing Factor
(Algorithm 2): the number of cache lines that hold at least one hub in the input order,
divided by ceil(hubs / vertices per line). Reorder only if it is above 4 (§V-B).

**Results, with their conditions.** 2× Xeon E5-2660v4 (28 cores, 56 threads, turbo off,
2 GHz), 64 GB; 56 threads; mean of 16 of 17 trials, first trial dropped (warm). Baseline:
**the input order as shipped** (§IV, Fig. 4 caption), not random ids. Table I (GAP
PageRank, Gorder single-threaded): run time baseline / Gorder / Gorder time: gplus
6.40 / 4.48 / 1,686 s; web 7.84 / 7.77 / 460 s; pld 12.40 / 6.54 / 7,255 s; twitter
21.3 / 13.09 / 25,200 s; kron26 12.88 / 5.01 / 53,234 s. Their break-even column:
873, 6,477, 1,237, 3,072, 6,771 runs (our check for twitter: 25,200 / (21.3 − 13.09) =
3,069 runs; arithmetic). Lightweight orders: up to 1.75× end-to-end with selective Hub
Sorting, never more than 0.1% slowdown (abstract, Fig. 7); graphs with Packing Factor < 4
gain at most 1.25× before overhead (§V-B); speed-up correlates with Packing Factor,
r = 0.9, 15 graphs, PageRank and Radii (Fig. 6). BFS, BC and k-core gain little even before
overhead, because they touch few edges per iteration (Finding 6). Hub Sorting slows
bipartite graphs whose input order keeps the two sides apart (Finding 3, Fig. 5). Orders
change the iteration count of Components and MIS: 0.56×–2.27× iterations (Table IV).
Packing Factor costs ≤ 0.1% of one baseline run (§V-C footnote 4). Triangles excluded (GAP
already sorts by degree).

**Full read (2026-12-01).** §V–VII add no number beyond the earlier read: Packing Factor's
high-PF graphs also get fewer LLC and DTLB misses (Fig. 8, 28 threads); Takeaway 4 says push-only
kernels (PageRank-Delta, Bellman–Ford) lose to false sharing, not to reorder cost (Table V).
No takeaway changes.

**Limits.** Hub Sorting reorder times are only in bar charts (Fig. 4); no number to quote.
Same-machine Gorder is single-threaded, so its break-even is pessimistic. 2018 hardware,
70 MB LLC. No compression and no thread-count determinism discussion (Hub Sorting as
described is deterministic: a sort by degree with input-order ties, if stable).

**Takeaways for Everygraph.** (1) The input order is a real baseline with real locality;
gains against it are what matters (m1-09 agrees: random is worse on every kernel). (2) A
one-pass "is reordering worth it" gate before the expensive step is cheap: Packing Factor
for cache, our log-gap cost for storage (m1-09: correlation 0.998). Both belong in the
encoder statistics and `explain()`. (3) Orders can change iteration counts of
label-propagation-like kernels (WCC, MIS); our D14 says the result is the same, but time may
not be: m1-09's Afforest slowdown on community orders fits this. Cheapest test: compute
Packing Factor on the four m1-09 graphs and compare with the DBG PageRank ratios there.

**Safe claims and do-not-claim.** Citable, with the setup (2× Xeon E5-2660v4,
56 threads, warm, input order as the baseline): lightweight orders gave up to 1.75× end to
end with selective Hub Sorting, and graphs with Packing Factor < 4 gained at most 1.25×
before overhead (§V-B); Gorder needed 873–6,771 runs to break even for GAP PageRank
(Table I; single-threaded Gorder). Speed-up correlates with Packing Factor, r = 0.9, 15
graphs, PageRank and Radii (Fig. 6). Do not claim: that reordering "pays off" in general,
that Hub Sorting reorder times are known (bar charts only), or that the Gorder break-even
holds for a parallel Gorder.

**Citation leads.** Rabbit Order, Gorder, DBG and the IISWC 2021
locality analysis (all in the queue). Citers in this review: barik-2020-vertexreordering,
mehrotra-2024-graphbenchsok, li-2025-amortized, chen-2022-corder, chen-2026-rebo,
zhang-2025-frontorder. Code: github.com/CMUAbstract/Graph-Reordering-IISWC18 (not cloned).
Term: "packing factor".

**Decision proposed.** experiment: add Packing Factor (≈20 lines) beside the log-gap gate in
m1-09 / m2-24 statistics; no order adoption from this paper.
