---
id: peixoto-2014-nestedsbm
title: Hierarchical block structures and high-resolution model selection in large networks
authors: Tiago P. Peixoto
year: 2014
venue: Physical Review X 4, 011047
doi: 10.1103/PhysRevX.4.011047
arxiv: 1310.4377
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2014-peixoto-nested-sbm.pdf sha256:633c0433fbb90a8734c9ca6878052fad05f860ba20219bf231cb112530d875fa
code: none read here
read: secondary
read_parts: [results read by the first review; not re-read]
retrieved: 2026-11-30
record: openalex W1928856156
cites: []
cited_by: [peixoto-2021-descriptive]
area: r3-communities
---
Nested SBM: a hierarchy of block models fitted by minimum description length; the hierarchy stops where a level with one block describes the data best. **Takeaway.** It is the principled answer to Q3 (a level is informative if it shortens the description). At our scale too slow on one machine (peixoto-2021-descriptive). 
**Safe claims and do-not-claim.** Safe: nested SBM selects hierarchy depth by description length. Do not quote speeds without the 2021 text.

**Citation leads.** graph-tool docs; Peixoto 2017 (non-parametric SBM).

**Decision proposed.** defer (offline evaluator on ≤ 10^7 edges).
