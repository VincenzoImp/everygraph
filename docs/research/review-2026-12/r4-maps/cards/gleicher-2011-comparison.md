---
id: gleicher-2011-comparison
title: "Visual Comparison for Information Visualization"
authors: Michael Gleicher, Danielle Albers, Rick Walker, Ilir Jusufi, Charles D. Hansen, Jonathan C. Roberts
year: 2011
venue: Information Visualization 10(4)
doi: 10.1177/1473871611416549
record: crossref doi:10.1177/1473871611416549 (10(4):289–309)
fulltext: https://graphics.cs.wisc.edu/Papers/2011/GAWJHR11/paper.pdf (authors' preprint, "subtle differences" from the final version)
local: /home/tux/graphlab/papers/found/10_1177_1473871611416549.pdf sha256:9e154c9e9385671d8f3517e5d141b6083b34d1869aa6a9a4e76006f241e9f753
code: none
read: full
read_parts: [§1–4, Figs. 1–10; appendix list of systems not read]
retrieved: 2026-11-30
area: r4-maps
cites: [roberts-2007-cmv]
cited_by: []
---
**Problem and contract.** A taxonomy of visual designs for comparing complex objects.

**How it works.** Three building blocks — juxtaposition (side by side; relies on memory),
superposition (same space; relies on the visual system; needs "a sense of the same
space"), explicit encoding (computed relationships drawn; relies on computation; risks
decontextualization) — and their pairwise hybrids. Validated by classifying 111 systems,
173 designs (§ 3).

**Results, with their conditions.** No measurements; trade-offs stated: juxtaposition
burdens memory, superposition clutters and needs a common spatialization (for graphs,
"laying out the union graph"), explicit encoding needs known relationships and loses
context; hybrids manage the trade-offs.

**Limits.** A design space, not evidence of effectiveness.

**Takeaways for Everygraph.**
- Our fixed map layout is the common space that makes superposition cheap: two results
  on the same graph (two PageRank runs, two time windows) can be a diverging map
  (superposition + explicit difference). Two partitions (two seeds, two resolutions)
  have no common map: use an alluvial or contingency view (explicit) linked to the map
  (juxtaposition + linking). This sets the comparison rows of § 4 and #64's visual side
  (m4-08).
- Never show two separately laid-out maps side by side as a comparison (naive
  juxtaposition, Fig. 2a).

**Safe claims and do-not-claim.** Safe: "comparison designs are built from
juxtaposition, superposition and explicit encoding". Do not cite as evidence that one
works better.

**Citation leads.** Gleicher 2018 (considerations; queued); Graham & Kennedy (tree
comparison survey); Holten & van Wijk 2008 (hierarchy comparison).

**Decision proposed.** adopt (as the vocabulary of comparison views).
