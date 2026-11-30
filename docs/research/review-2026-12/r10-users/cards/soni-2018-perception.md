---
id: soni-2018-perception
title: The perception of graph properties in graph layouts
authors: Utkarsh Soni, Yafeng Lu, Brett Hansen, Helen C. Purchase, Stephen Kobourov, Ross Maciejewski
year: 2018
venue: Computer Graphics Forum 37(3), 169–181 (EuroVis 2018)
doi: 10.1111/cgf.13410
record: openalex:W2857341988
fulltext: https://repository.arizona.edu/bitstreams/b80aaf3e-ad44-401a-a67d-85740c9a8166/download (accepted manuscript, University of Arizona repository)
local: /home/tux/graphlab/papers/r10-users/2018-soni-perception.pdf sha256:e39bfefdfdc131e7021436344fc09a5bbe56b086d4be78f362f94567c8b8773b
read: full
read_parts: [§1–6, Tables 1–4, Figs. 1–5, Algorithms 1–2]
retrieved: 2026-11-30
area: r10-users
cites: [purchase-1997-aesthetic]
cited_by: [venturini-2021-networks]
---
**Note on authors.** The brief lists "Soni, Lu, Jianu et al."; the paper's authors are Soni, Lu,
Hansen, Purchase, Kobourov, Maciejewski (no Jianu).

**Problem and contract.** How small a difference in graph density, or in average local clustering
coefficient (ALCC), can people see between two drawings, and does the layout (force-directed
sfdp/Yifan Hu, circular, MDS) change it? Weber's-law modelling of just-noticeable differences.

**How it works.** Mechanical Turk, n = 588 in total. Side-by-side drawings of 100-node graphs
(density: random connected graphs; ALCC: Holme–Kim scale-free with tunable clustering, 194
edges). Staircase to 75 % discrimination; screening of 20 easy judgments; $0.50 per person.
Density: 7 base values × above/below, ~105 people per layout. ALCC: MDS 75 people, FD 201
people (redesigned after ceiling effects); circular dropped as useless for ALCC (Table 3).
Linear fits of JND vs value (Table 2), Box-Cox individual fits, Mann–Whitney between layouts.

**Results, with their conditions.**
- Density follows Weber's law for FD and circular (R² ≈ .90, .83), less for MDS (.44) (Table 2);
  no significant difference between layouts (§4.3.3).
- ALCC follows an inverse Weber's law: JND falls as clustering rises (Table 2: FD
  β0 = .576, β1 = −.648; MDS .362, −.380). MDS beat FD (Mann–Whitney p < .05, §5.3.3).
- From the Table 2 fits (my arithmetic, not stated in the paper): at ALCC = 0.3 the JND is
  about 0.38 for FD and 0.25 for MDS; at density 0.5 the JND is about 0.05 (FD).
- FD needed design changes because many people could not reach a stable JND at low ALCC
  (ceiling effects, §5.2).

**Limits.** One graph order (100 nodes); synthetic generators; property definitions explained
to crowd workers in a short page; average-JND fits on few points; no task beyond comparison.

**Takeaways for Everygraph.**
- *People cannot see how clustered a graph is from a drawing* unless the difference is large
  (JND of roughly a quarter to a third of the ALCC range at moderate values, FD). The strength
  of a community level is not visible in a picture; it must be stated as a number. This backs
  m5-12's per-level strength against an edge-shuffled baseline, and argues that the strength is
  shown as text/glyph beside the level, not left to the eye.
- *Layout matters for some properties and not others.* No layout is neutral; this is r4-maps'
  ground for metrics.

**Safe claims and do-not-claim.** Safe: "crowd workers needed large differences in clustering
coefficient to tell two 100-node drawings apart". Do not extrapolate the JND numbers to maps of
regions or to larger graphs.

**Citation leads.** Rensink & Baldridge 2010 and Harrison et al. 2014 (JND method); Kay & Heer
2016; later GD/EuroVis perception studies ("Perception of node-link diagrams: the effect of
layout on the perception of graph properties", Diagrams 2022, DOI 10.1007/978-3-031-15146-0_32).

**Decision proposed.** adopt (as evidence that m5-12 must state structure strength in numbers).
