---
id: pang-2019-mapsvstreemaps
title: "An Experimental Comparison of Map-like Visualisations and Treemaps"
authors: Patrick Cheong-Iao Pang, Robert P. Biuk-Aghai, Simon Fong, Yain-Whar Si
year: 2019
venue: arXiv preprint 1909.09351 (extends VINCI 2017, doi 10.1145/3105971.3105976)
doi: 10.48550/arXiv.1909.09351
record: openalex search 2026-11-30; arXiv 1909.09351v1
fulltext: https://arxiv.org/pdf/1909.09351
local: /home/tux/graphlab/papers/r4-maps/round2/2019-mapsvstreemaps.pdf sha256:4da969a85f580f06debc6945a78048b4d7546c1fde545aaa4c462d190f8e636b
code: none
read: full
read_parts: [§1–5, Tables 1–11; Appendix tables skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: [gansner-2010-gmap, auber-2013-gospermap]
cited_by: []
---
**Problem and contract.** Do lay users read hierarchy relations more accurately in a
map-like region view than in treemaps?

**How it works.** n = 40 students, four order groups; static images of a 4-level student
enrolment hierarchy with meaningless labels and one fill colour; task: name the relation of
two labelled areas (direct/indirect parent/child, same level). Views: non-nested treemap
(Protovis), nested squarified treemap (JIT), map-like hexagon tiling (EHTA, their own).

**Results, with their conditions.** Accuracy: map-like 86 %, nested treemap 72 %,
non-nested 30 % (Table 6; paired t-test nested vs map-like p = .0008). Time per page of
five images: map-like 352 s, nested 273 s, non-nested 302 s (map-like slower than nested,
p = .0048). Ease-of-use: no significant difference; helpfulness: nested 4.9, map 4.3,
non-nested 3.9 (7-point). Comments: irregular shapes make size comparison hard; label
placement is crucial for reading the hierarchy.

**Limits.** Different tools per condition (confound); the authors' own map method; one
task; students; static images.

**Takeaways for Everygraph.**
- Visible nesting borders matter most: removing them (non-nested) dropped accuracy from
  72 % to 30 %. Our discs draw every region outline; keep outlines visible at every zoom
  (m5-06 rule). Map-like shapes gained accuracy but cost time — no case to make our map
  more "geographic".

**Safe claims and do-not-claim.** Safe: "visible nesting raised hierarchy-relation
accuracy from 30 % to 72 % in one 40-person study". Do not claim map-likeness is better
in general: confounded tools, slower.

**Citation leads.** Pang, Biuk-Aghai, Yang 2016 ("What makes you think this is a map?");
Biuk-Aghai et al. 2015 (liquid modelling maps).

**Decision proposed.** adopt (outline rule), as supporting evidence.
