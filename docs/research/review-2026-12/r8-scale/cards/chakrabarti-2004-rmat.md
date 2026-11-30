---
id: chakrabarti-2004-rmat
title: "R-MAT: A recursive model for graph mining"
authors: Deepayan Chakrabarti, Yiping Zhan, Christos Faloutsos
year: 2004
venue: SIAM SDM 2004, pp. 442–446
doi: 10.1137/1.9781611972740.43
record: crossref:10.1137/1.9781611972740.43
fulltext: https://www.cs.cmu.edu/~christos/PUBLICATIONS/siam04.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2004-chakrabarti-rmat.pdf sha256:498fd9adecb394655716bf122181fdafaccc60006966de07c686c2840722da39
read: partial
read_parts: [§1–3 (model and parameters), §4 results skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [graph500-2026-spec, funke-2019-kagen]
---
**Problem and contract.** A small-parameter generator for graphs with power-law-like
degrees and community-like structure.

**How it works.** Each edge picks a cell of the adjacency matrix by recursive descent into
quadrants with probabilities (a, b, c, d), with optional noise per level. Edges are
independent, so generation is trivially parallel and streamable.

**Results.** Fits degree distributions and some spectral properties of the tested real
graphs (§4, not re-checked).

**Limits.** Many isolated vertices and duplicate edges at large scales; tiny diameter;
no locality. gill-2020-optane shows such graphs mislead on algorithms that depend on
diameter.

**Takeaways for Everygraph.** RMAT/Kronecker (Graph500 parameters) is the right generator
for an id-width test above 2^32 (cheap, seeded, streamable), not for performance claims
on web graphs. Duplicates and isolated vertices exercise our ingest's collapse and dense
renumbering at scale.

**Safe claims and do-not-claim.** Safe: the model's definition. Do not claim RMAT results
generalize to web crawls.

**Citation leads.** Leskovec et al. 2010 (Kronecker); Graph500; Seshadhri et al. "An
in-depth analysis of stochastic Kronecker graphs" (JACM 2013) on their flaws.

**Decision proposed.** adopt (for the id-width test only).
