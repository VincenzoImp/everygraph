---
id: nguyen-2016-dpcommunities
title: Detecting communities under differential privacy
authors: Hiep H. Nguyen, Abdessamad Imine, Michaël Rusinowitch
year: 2016
venue: ACM WPES 2016, pp. 83–93
doi: 10.1145/2994620.2994624
arxiv: 1607.02060
record: crossref:10.1145/2994620.2994624
fulltext: https://arxiv.org/abs/1607.02060
local: /home/tux/graphlab/papers/human-factors/2016-nguyen-dp-communities.pdf sha256:143543c338f456c2a7ddaebb9104580d1d39ce60405db1bbc68f5d3dc546a8c2
read: partial
read_parts: [§1–3 (incl. edge vs node DP), §4.A LouvainDP, §5 ModDivisive outline and sensitivity proof, §6 (Table II, §6.B–D text, Figs. 5–7 captions)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Output a partition of the nodes into communities under edge-DP
(neighbouring graphs differ by one edge); node-DP is called "much harder" (§3).

**How it works.** LouvainDP: group nodes at random into groups of size k, publish a noisy,
filtered weighted supergraph, run Louvain on it (O(m)). ModDivisive: top-down k-ary tree of
depth maxL, each split sampled by the exponential mechanism with modularity as score (sensitivity
< 3/m, §5), budget halved per level (λ = 2).

**Results, with their conditions.** Table II graphs: as20graph (6,474 nodes), ca-AstroPh
(17,903), amazon (334,863), dblp (317,080), youtube (1,134,890; non-private Louvain modularity
0.710). ε ∈ {0.1…0.5}·ln n (0.5 ln n = 7.0 on youtube, Fig. 5). ModDivisive wins on the three
large graphs (§6.D); the modularity axis of its youtube plot (Fig. 6a) tops at 0.4, below non-private 0.710;
best cuts lie near the root because lower levels get less budget.

**Limits.** ε values are large in any plain-language reading (see boninsegna-2025-topdown fn. 10).
Edge-DP only. Ground truth is non-private Louvain. 20 samples per case, figures only.

**Takeaways for Everygraph.** Confirms m9-12's premise: a private hierarchy is the hard part, and
useful private partitions need ε of several units. If m9-12 proceeds, a top-down private
k-ary tree (ModDivisive) matches Everygraph's capped tree shape; evaluate at ε ≤ 1, not only
ln n / 2.

**Safe claims and do-not-claim.** Safe: as in m9-12. Do not cite it as making DP maps practical.

**Citation leads.** Xiao et al. HRG-MCMC (DP via hierarchical random graphs); DER (quadtree);
TmF; EdgeFlip; Campan et al. (communities after anonymization).

**Decision proposed.** monitor.
