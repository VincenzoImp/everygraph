---
id: staudt-2016-plm
title: Engineering Parallel Algorithms for Community Detection in Massive Networks (PLP, PLM, EPP)
authors: Christian L. Staudt, Henning Meyerhenke
year: 2016
venue: IEEE TPDS 27(1)
doi: 10.1109/TPDS.2015.2390633
arxiv: 1304.4453
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2016-staudt-plm.pdf sha256:d6ba79210dcdb622bfdceb2bc12dbf667003c005079fedcbd48b1b59300a1831
code: none read here
read: secondary
read_parts: [read in full by a helper of the first review; not re-read here]
retrieved: 2026-11-30
record: openalex W1989788024
cites: []
cited_by: [gilbert-2026-pleiden, gottesburen-2022-detmtkahypar, hamann-2018-dslm, sahu-2024-gveleiden]
area: r3-communities
---
**Problem and contract.** Shared-memory parallel label propagation (PLP), Louvain (PLM, PLMR with refinement after prolongation) and ensemble preprocessing (EPP), in NetworKit. Asynchronous, randomized order, not deterministic.
**Results (earlier review and DSLM Table 2).** Friendster PLM Q 0.627 (mean of 10 seeds, DSLM paper hardware). PLMR's prolongation refinement 'generally leads to a (sometimes significant) improvement'.
**Takeaways for Everygraph.** The quality reference beside GVE (DESIGN § 6). Prolongation refinement is a quality lever; out of core it costs one more level-0 read per level (earlier review challenge 2).
**Safe claims and do-not-claim.** Safe: 'PLM reaches 0.627 on Friendster (10 seeds, DSLM study)'. Do not claim our gap to PLM on this machine: never run here on Friendster.
**Citation leads.** NetworKit ParallelLeiden (Nguyen 2021 thesis).
**Decision proposed.** monitor (reference run in the experiments step).
