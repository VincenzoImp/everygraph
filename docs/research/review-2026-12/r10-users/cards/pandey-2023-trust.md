---
id: pandey-2023-trust
title: "Do you trust what you see? Toward a multidimensional measure of trust in visualization"
authors: Saugat Pandey, Oen G. McKinley, R. Jordan Crouser, Alvitta Ottley
year: 2023
venue: IEEE VIS 2023 short paper (arXiv version read)
arxiv: 2308.04727
record: arxiv:2308.04727
fulltext: https://arxiv.org/pdf/2308.04727
local: /home/tux/graphlab/papers/r10-users/2023-pandey-trust.pdf sha256:766288213eb91e978fd4e66e910f067e7531810065ca43a89ed264cc3a6d9f68
read: full
read_parts: [§1–4, Table 1, Figs. 1–3; discussion partially (pdftotext order)]
retrieved: 2026-11-30
area: r10-users
cites: [mayr-2019-trust]
cited_by: []
---
**Found via.** Web search on trust in map-based visualizations (2016–2026 addition).

**Problem and contract.** Propose five dimensions of trust in a visualization (familiarity,
clarity, credibility, reliability, confidence; Table 1 gives one item each) and check whether they
vary with design and source and align with trust rankings.

**How it works.** Exp. 1: 500 Prolific participants (US), each rated 30 of 410 MASSVIS charts on
the five items (5-point), plus Mini-VLAT literacy. Kruskal–Wallis and Bonferroni post hoc. Exp. 2:
15 convenience participants ranked sets of six charts by trust and explained; responses coded.

**Results, with their conditions.**
- Source mattered for four dimensions (all p < .001); scientific charts were rated lower than all
  others on clarity, credibility, reliability and confidence; news charts higher (Exp. 1, Fig. 2).
- Black-and-white charts were rated lower on clarity, reliability and confidence than coloured
  ones; colour count and data-ink ratio affected clarity only (Exp. 1).
- Clarity correlated weakly with literacy (r = 0.31) (Exp. 1).
- Familiarity and clarity ratings matched trust rankings; reliability did not (Exp. 2, Fig. 3).

**Limits.** Single-item dimensions, no validation of the scale; ratings of static charts with no
task or stakes; Exp. 2 has 15 people. Trust here is perceived, not calibrated: no chart was wrong.

**Takeaways for Everygraph.**
- *Colour and clarity raise rated trust independently of correctness.* A colourful, clear map
  will be rated trustworthy whether or not its regions are strong; again an argument for putting
  limits into the picture (weak-level mark, artefact hatching with words).
- *Instrument.* Its Table 1 items ("I would rely on the facts in this visualization") are a cheap
  starting point for an m8-08 session questionnaire, paired with a behavioural measure
  (elhamdadi-2022-trust). Cost: none.

**Safe claims and do-not-claim.** Safe: "people rate colourful, clear charts from familiar
sources as more trustworthy". Do not claim a validated trust scale.

**Citation leads.** Xiong et al. 2019 (map trust); Ullman & Malle MDMT (HRI trust scale); Vistrust
(TVCG 2024).

**Decision proposed.** monitor.
