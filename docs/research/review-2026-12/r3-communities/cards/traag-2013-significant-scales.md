---
id: traag-2013-significant-scales
title: Significant Scales in Community Structure
authors: V. A. Traag, G. Krings, P. Van Dooren
year: 2013
venue: Scientific Reports 3:2930
doi: 10.1038/srep02930
arxiv: 1306.3398
record: openalex W2146046001 (arXiv 1306.3398)
fulltext: https://arxiv.org/pdf/1306.3398
local: /home/tux/graphlab/papers/r3-communities/2013-traag-significant-scales.pdf sha256:60480ae6a099e65e80212f083cf3316355a8b6e90f7fcf8904a5298016a22697
code: leidenalg `SignificanceVertexPartition` (GPL-3.0; not read)
read: partial
read_parts: [abstract, §I, §II.A scanning resolutions (bisection on γ), §II.B significance, Eq. 5–8]
retrieved: 2026-11-30
cites: [traag-2011-cpm, fortunato-2007-resolution]
cited_by: []
area: r3-communities
---
**Problem and contract.** Which resolution of a multi-resolution method (CPM) gives a
partition that is significant, and how to scan resolutions cheaply.

**How it works.** (i) CPM partitions stay optimal over intervals of γ, so the resolution
profile is found by bisection on γ (§II.A). (ii) Significance S(σ) = Σ_c C(n_c, 2)·D(p_c ‖ p)
(Eq. 8): the log-probability that an ER graph G(n, p) contains the found communities as
dense subgraphs of density p_c, from Eq. 5. It needs only community sizes and internal
edge counts. It can be optimized directly, or used to pick the γ of maximal significance.

**Results, with their conditions.** Benchmarks and European Parliament votes (not
re-checked here).

**Limits.** ER null (no degree correction), so hubs inflate significance; asymptotic
approximation.

**Takeaways for Everygraph.** A closed-form score per partition and per community, cheap
after aggregation (sizes and internal weights are already in the quotient). Two uses:
(a) a per-level "informative" number in the map hierarchy and in `explain()`; (b) choosing
CPM resolutions for map levels (m4-02 has CPM). Where: m4-07, m4-16 (community summary
stats), m4-05. Cost: O(communities). Test: compute S on lj/orkut levels and on a rewired
copy; a non-informative level should score near the rewired copy.

**Safe claims and do-not-claim.** Safe: "significance (Traag et al. 2013) scores a partition
against an ER null from sizes and internal densities". Do not call it a p-value under
degree heterogeneity.

**Citation leads.** Surprise (Aldecoa and Marín 2011); asymptotic surprise (Traag 2015).

**Decision proposed.** experiment (as a per-level flag).
