---
id: schaub-2017-facets
title: The many facets of community detection in complex networks
authors: Michael T. Schaub, Jean-Charles Delvenne, Martin Rosvall, Renaud Lambiotte
year: 2017
venue: Applied Network Science 2:4
doi: 10.1007/s41109-017-0023-6
arxiv: 1611.07769
record: openalex W2550720082 (arXiv 1611.07769)
fulltext: https://arxiv.org/pdf/1611.07769
local: /home/tux/graphlab/papers/r3-communities/2017-schaub-facets.pdf sha256:744c5fe944875d784b0db3f10ce7cb7448360bf928c07606fb9a4163f7e374e9
code: none
read: full
read_parts: [§I–VII, Fig. 1]
retrieved: 2026-11-30
cites: [rosvall-2011-hierinfomap, fortunato-2007-resolution]
cited_by: []
area: r3-communities
---
**Problem and contract.** A position paper: "community detection" covers four different
goals, and methods should be chosen and compared by goal.

**How it works.** Four perspectives (Fig. 1): cut-based (few links between balanced
groups), clustering (dense groups), stochastic equivalence (SBM, inference), dynamical
(coarse-graining of a process on the graph). §VI example: for coarse-graining an epidemic,
"it does not matter whether or not random fluctuations generated the modules"; an SBM
view of the same ER graph would say there is nothing to find.

**Results, with their conditions.** No experiments. "No general purpose algorithm will
ever serve all applications" (§VII).

**Limits.** Conceptual; no metric to choose a perspective.

**Takeaways for Everygraph.** Answers Q2 directly: a map clustering is a descriptive
coarse-graining (cut/clustering/dynamical perspectives), not an inference claim. It may
split structure that a significance test would not support, as long as the map does not
present that split as a finding. So the map needs (a) bounded fan-out and stable
navigation, and (b) an honesty label per region from a significance flag; the scientific
output needs a significance-aware objective or test. Where: ADR 0016 (two outputs),
m4-07, m4-05.

**Safe claims and do-not-claim.** Safe: "the right community notion depends on the goal".
Do not claim it endorses modularity for maps.

**Citation leads.** Peixoto 2021 (descriptive vs inferential); Rosvall et al. 2019 "Different
approaches to community detection"; Delvenne et al. 2010 (Markov stability).

**Decision proposed.** adopt (framing for D16 and the quality protocol).
