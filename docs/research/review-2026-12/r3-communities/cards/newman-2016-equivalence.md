---
id: newman-2016-equivalence
title: "Community detection in networks: Modularity optimization and maximum likelihood are equivalent"
authors: M. E. J. Newman
year: 2016
venue: Physical Review E 94:052315
doi: 10.1103/PhysRevE.94.052315
arxiv: 1606.02319
fulltext: https://arxiv.org/pdf/1606.02319
local: /home/tux/graphlab/papers/r3-communities/2016-newman-equivalence.pdf sha256:6ba8cc38560046f3c003287de41ccf80d527d66f11335efef1ae1f7538b36065
code: none read here
read: full
read_parts: [whole paper: §I–§IV, Eq. 1–18, Fig. 1, Table I]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [zhang-2014-significant, fortunato-2007-resolution, guimera-2004-fluctuations]
cited_by: []
area: r3-communities
---
**Problem and contract.** Give modularity a principled derivation and a value for its resolution γ.

**How it works.** Maximizing the degree-corrected planted-partition likelihood with known ω_in, ω_out equals maximizing generalized modularity Q(γ) with γ = (ω_in − ω_out)/(ln ω_in − ln ω_out) (Eq. 14–15). ω_in and ω_out are estimated from a partition by Eq. 17–18, which need only the in-group edge count, the between-group count and the community degree sums κ_r; iterate partition → γ → partition.

**Results, with their conditions.** On synthetic planted-partition graphs (q equal groups of 250) the iteration recovers the true γ; on 8 small real networks γ ranges 0.59–3.63, mostly ≠ 1, larger with more communities; usually within a few percent after one iteration, never more than ten (simulated annealing).

**Limits.** Assumes all communities statistically alike (one ω_in, one ω_out) and favours equal sizes; no convergence guarantee on real graphs; only small graphs.

**Takeaways for Everygraph.** (1) The γ estimate needs only quantities every hierarchy level already stores (internal weight and degree sum per community), so a "γ suggested by the data" can be reported per level for free — useful for m4-02 (objectives and resolution) and for labelling a map level whose γ is far from 1 [I]. (2) "Modularity assumes alike communities" is a stated limitation to put beside D16's choice of modularity for maps. Running the iteration costs one more Leiden per step.

**Safe claims and do-not-claim.** Safe: "modularity with resolution γ is the maximum-likelihood objective of the degree-corrected planted-partition model, with γ given by Eq. 15". Do not claim the iteration converges on real graphs.

**Citation leads.** Karrer & Newman 2011 (DC-SBM, pending); Newman & Reinert 2016 (number of communities); Zhang & Moore 2014.

**Decision proposed.** adopt as a reported diagnostic (γ per level from the quotient); experiment before using it to choose γ.
