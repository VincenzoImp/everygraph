---
id: peixoto-2021-descriptive
title: Descriptive vs. inferential community detection in networks: pitfalls, myths and half-truths
authors: Tiago P. Peixoto
year: 2023
venue: Cambridge Elements (arXiv 2021)
arxiv: 2112.00183
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2021-peixoto-descriptive-inferential.pdf sha256:83d9dc845a476c01915bc28471216c6f4d840d2af60b02c22b7b24fefe093380
code: none read here
read: partial
read_parts: [first review: results on modularity and speed; re-read here: the performance paragraph (l. 2170–2182 of the text) and Fig. 17 caption]
retrieved: 2026-11-30
record: openalex W4297415453
cites: [good-2010-degeneracy, zhang-2014-significant, peixoto-2014-nestedsbm]
cited_by: []
area: r3-communities
---
Separates descriptive clustering (summarize a given graph) from inferential (explain how it was generated). Modularity overfits random graphs. Speed (laptop i9-9980HK): SBM inference 'up to 10^7 edges on a laptop, but in fact can scale to 10^9 or more on HPC systems'; the Bayesian planted-partition (PP) model 'comparatively fast'.
**Takeaways.** (1) Q2: the map is descriptive, the scientific output should offer an inferential option. (2) The rejection of nested SBM 'on scale' holds for one machine at 10^9 edges in reasonable time; the Bayesian PP model is the cheapest inferential alternative and should be checked as an offline evaluator (graph-tool, LGPL-3.0). **Safe claims:** 'modularity overfits; inference methods reach 10^7 edges on a laptop (Peixoto)'. **Do not claim** nested SBM cannot run at 10^9: the author says it can on HPC. 
**Citation leads.** Ghasemian et al. 2020 (overfit and underfit); Zhang and Peixoto 2020 (planted partition).

**Decision proposed.** defer (offline evaluator).
