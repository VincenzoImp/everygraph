---
id: lancichinetti-2008-lfr
title: Benchmark graphs for testing community detection algorithms
authors: Andrea Lancichinetti, Santo Fortunato, Filippo Radicchi
year: 2008
venue: Physical Review E 78:046110
doi: 10.1103/PhysRevE.78.046110
arxiv: 0805.4770
fulltext: https://arxiv.org/pdf/0805.4770
local: /home/tux/graphlab/papers/r3-communities/2008-lfr.pdf sha256:88445a51177b85d037e65e45a5e911fb7d4a6765c2cd670e69cb702e448a0633
code: none read here
read: full
read_parts: [whole paper: §I–§IV, construction steps 1–5, Figs. 1–8]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [fortunato-2007-resolution]
cited_by: []
area: r3-communities
---
**Problem and contract.** The Girvan–Newman benchmark (128 nodes, equal degrees, equal groups) cannot separate methods.

**How it works.** Power-law degrees (exponent γ) via the configuration model; power-law community sizes (β); each node shares a fraction 1 − µ of its links inside its community; nodes are placed by a "homeless node" process and rewired to approach µ.

**Results, with their conditions.** Generation time linear in edges, practical to 10^5–10^6 nodes (2008). Simulated-annealing modularity starts to fail at small µ because of the resolution limit, worse for N = 5,000 than 1,000; the per-node µ is a bell curve, not exact.

**Limits.** Power-law assumptions; every node is in a community; later work found LFR's own ground-truth communities can be disconnected (park-2024-wellconnected).

**Takeaways for Everygraph.** The planted-graph arm of the quality protocol (synthesis § 4) should state which LFR parameters it uses and check that the planted communities are connected before scoring against them (park-2024). External-memory LFR generators exist up to 68 G edges (hamann-2018-dslm). Where: m4-05.

**Safe claims and do-not-claim.** Safe: "LFR adds heterogeneous degrees and community sizes, controlled by µ". Do not treat LFR ground truth as real-world truth.

**Citation leads.** Lancichinetti & Fortunato 2009 (directed/weighted LFR; comparative analysis, in communities/); Hamann et al. 2018 external-memory LFR.

**Decision proposed.** adopt for the planted arm of the protocol, with the connectivity check.
