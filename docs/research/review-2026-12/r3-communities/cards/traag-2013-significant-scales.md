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
read: full
read_parts: [whole paper: §I–§IV, Theorems 1–6, Figs. 1–5]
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

**Full read (round 2, 2026-11-30).** Whole paper read with the Methods (§IV). Corrections to how T7 used it: (1) the random
baseline ⟨S⟩ ≈ n log n is **a conjecture from simulations** on ER graphs with n ≤ 10^4
(Fig. 3b); the authors say a proof and the standard error are missing. (2) The null is
Erdős–Rényi, not degree-corrected; the authors name degree correction as future work.
(3) Benchmarks are LFR with n = 1,000 and 5,000 only. So Eq. 8 is cheap (sizes and
internal edges per community) but its threshold is not established at our scale and is
biased on skewed degrees; a rewired copy (synthesis § 4, step 2) is needed to calibrate
it. Two useful tools not used before: Theorems 1–2 (CPM's cost is linear in γ, and
Σ n_c² is monotone in γ) give an exact bisection to find every γ where the CPM optimum
changes — a "resolution profile" whose long plateaus mark clear-cut scales; and
significance optimized directly by Louvain moves (§IV-B) is not resolution-limit-free.
