---
id: zhang-2014-significant
title: Scalable detection of statistically significant communities and hierarchies, using message passing for modularity
authors: Pan Zhang, Cristopher Moore
year: 2014
venue: PNAS 111(51):18144–18149
doi: 10.1073/pnas.1409770111
arxiv: 1403.5787
record: openalex W2156028561 (arXiv 1403.5787 (abstract page, v3 2014-12-27))
fulltext: https://arxiv.org/pdf/1403.5787
local: /home/tux/graphlab/papers/r3-communities/2014-zhang-significant.pdf sha256:4ae492b79d47fb7898d2b942c793b2c9ac3fe5b9116b7f273a70db22c3255abf
code: none read
read: partial
read_parts: [abstract, §I (Fig. 1), §II method (retrieval partition), §III.A phase diagram, Table I, §III.C hierarchical clustering, §III.D comparison]
retrieved: 2026-11-30
cites: [guimera-2004-fluctuations, good-2010-degeneracy]
cited_by: [jeub-2018-consensus, peixoto-2021-descriptive]
area: r3-communities
---
**Problem and contract.** Modularity maximization overfits: random graphs reach high
modularity, and near-optimal partitions disagree. The paper asks which communities are
statistically significant and how deep a hierarchy really goes.

**How it works.** Modularity is the energy of a Gibbs distribution at inverse temperature
β. Belief propagation (BP) estimates the node marginals; the "retrieval partition"
assigns each node its most likely group. In an Erdős–Rényi graph there is no retrieval
phase between the paramagnetic and spin-glass phases; with real structure there is.
The number of groups q* is where the retrieval modularity stops growing. Hierarchy:
apply recursively to each group and stop when a subgraph has no retrieval state (§III.C).

**Results, with their conditions.** Fig. 1: an ER graph (n = 5,000) reaches modularity
0.391 by simulated annealing, more than the true partition (0.333) of a planted graph of
the same size and degrees. Table I: web-Google (916,428 nodes, 4.3 M edges) q* = 5,
Q 0.724, 2,331 s, 505 iterations; Gnutella q* = 7 where Louvain finds 66 groups;
Epinions q* = 4 where Louvain finds 949. Political blogs: a 5-level hierarchy with 14
groups, recursion stopped by the test.

**Limits.** Cost grows with q and the number of BP iterations: 39 minutes for a 4.3 M-edge
graph (their machine, 2014). At Friendster scale (1.8 G edges) this is far outside a map
build. It finds few, large groups: a "significant" structure, not a navigation structure.

**Takeaways for Everygraph.**
- The principle is the right one for Q3 ("is this level or split informative?"): stop
  splitting a region when the split is not distinguishable from a random graph with the
  same degrees. Where: m4-07 (map hierarchy) and m4-05 (quality gates).
- The method itself is too slow at our scale. Cheaper stand-ins: the closed-form
  ER bound (guimera-2004-fluctuations) as a flag, and one Leiden run on a degree-preserving
  rewired copy of a region as the calibrated null. See `synthesis.md` § 4.

**Safe claims and do-not-claim.** Safe: "modularity finds illusory communities in random
graphs; a recursive significance test can stop a hierarchy (Zhang and Moore 2014)". Do not
claim it scales to billions of edges.

**Citation leads.** Reichardt and Bornholdt (2006, expected modularity); Decelle et al.
(2011, SBM detectability); Kawamoto and Kabashima (modularity BP, 2015–2017); Peixoto
nested SBM.

**Decision proposed.** adopt the principle (stop rule by significance); reject the BP
method at our scale.
