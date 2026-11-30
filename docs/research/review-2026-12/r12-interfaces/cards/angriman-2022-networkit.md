---
id: angriman-2022-networkit
title: "Algorithms for Large-Scale Network Analysis and the NetworKit Toolkit"
authors: Eugenio Angriman, Alexander van der Grinten, Michael Hamann, Henning Meyerhenke, Manuel Penschuck
year: 2022
venue: Algorithms for Big Data, LNCS 13201 (Springer), 3-20
doi: 10.1007/978-3-031-21534-6_1
arxiv: 2209.13355
fulltext: https://arxiv.org/pdf/2209.13355
local: /home/tux/graphlab/papers/r12-interfaces/2022-angriman-networkit.pdf sha256:beeb86d33a9e289cb3ef3154c25837d45b2d1a6b8665730b60dd50d057bc0d28
read: partial
read_parts: [§1, §2.1-2.2, §6, §7]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2209.13355
cites: [staudt-2016-networkit]
cited_by: []
---
**Problem and contract.** An overview of NetworKit eight years on: design, ecosystem and
the research added (centrality, communities, sparsification, drawing). Read for the
interface and project parts only.

**How it works.** Python modules over an independently usable C++ core, joined by Cython
(§2.1). Dynamic adjacency arrays instead of CSR, chosen for updates (§2.1). More than
140,000 lines (§2.2). API breaks are preceded by a deprecation period of at least one
major release; two major releases a year; packages for brew, Conda, pip and Spack (§2.2).
The profiling module and a Gephi bridge are the visual outputs (§6).

**Results, with their conditions.** None for the interface.

**Limits.** Self-report.

**Takeaways for Everygraph.**
- A stated deprecation rule ("one major release") is what api-sketch § 2.10 promises for
  0.x ("a deprecation in a later 0.x release"). NetworKit shows the cost: a regular
  release cadence is needed for the rule to mean anything. Where: m8-08 versioning policy.
- NetworKit chose dynamic arrays for updates and pays memory for it; Everygraph's
  immutable, compressed graph is the opposite choice and must say why in its comparison
  page (`choices.md` E2).

**Safe claims and do-not-claim.** Safe: "NetworKit deprecates for at least one major
release before an API break". Do not cite it for performance.

**Citation leads.** Koch et al. (NetworKit vs distributed frameworks, ref. 46).

**Decision proposed.** monitor.
