---
id: riolo-2020-consistency
title: Consistency of community structure in complex networks
authors: Maria A. Riolo, M. E. J. Newman
year: 2020
venue: Physical Review E 101:052306
doi: 10.1103/PhysRevE.101.052306
arxiv: 1908.09867
fulltext: https://arxiv.org/pdf/1908.09867
local: /home/tux/graphlab/papers/r3-communities/2020-riolo-consistency.pdf sha256:d0f7f6c57e5e0c2a5be48f39c095dd4041edd3261732b1397368023180eb32aa
code: none read here
read: full
read_parts: [whole paper: §I–§IV, Eq. 1–8, Figs. 1–8]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-quality.tsv, 6 seeds)
cites: [good-2010-degeneracy, guimera-2004-fluctuations, zhang-2014-significant]
cited_by: []
area: r3-communities
---
**Problem and contract.** Many high-scoring partitions differ; does that make community detection unreliable?

**How it works.** Sample partitions from the DC-SBM posterior by Monte Carlo; find "building blocks" (node groups almost always together) by greedily maximizing the average reduced mutual information between the blocks and the sampled partitions (Eq. 8).

**Results, with their conditions.** Ring of 20 five-cliques: the blocks are exactly the cliques, although the best partitions merge cliques into groups of 10–25 nodes. Les Misérables (77 nodes): 8 blocks describe four competing partitions except for at most 7 nodes. A school friendship network: 9 blocks. Only small graphs; the sampler does about 10^6 steps/s.

**Limits.** No large graph; the posterior sampler is not a Leiden ensemble; blocks can be disconnected (disassortative groups).

**Takeaways for Everygraph.** Seed-to-seed ARI (our protocol, synthesis § 4) understates consistency when partitions are rearrangements of the same blocks. A cheap analogue at our scale is the co-membership of refined communities across R seeds: groups that stay together in every seed are the stable "atoms" a map can anchor ids and labels on. Where: m4-05 protocol, m4-06 stable ids. Cost: R runs plus one hash join of R labelings [I].

**Safe claims and do-not-claim.** Safe: "competing high-scoring partitions of small networks are built from shared blocks". Do not claim this was shown for 10^9-edge graphs or for modularity heuristics.

**Citation leads.** Newman, Cantwell, Young: reduced mutual information (arXiv 1907.12581); Riolo et al. 2017 (number of communities); Calatayud 2019 (solution landscape, pending).

**Decision proposed.** adopt as a protocol item: report block-level co-membership across seeds beside seed-ARI.
