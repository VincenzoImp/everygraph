---
id: saket-2015-recall
title: Map-based visualizations increase recall accuracy of data
authors: Bahador Saket, Carlos Scheidegger, Stephen G. Kobourov, Katy Börner
year: 2015
venue: Computer Graphics Forum 34(3), 441–450 (EuroVis 2015)
doi: 10.1111/cgf.12656
record: crossref:10.1111/cgf.12656
fulltext: https://www2.cs.arizona.edu/~kobourov/recall.pdf (author's page)
local: /home/tux/graphlab/papers/r10-users/2015-saket-recall.pdf sha256:7899315d3b8001b4e3d5593f9349bf1e4ac87775aab7adf19600f3082468ef73
read: full
read_parts: [§1–7, Tables 1–3, Figs. 2–4]
retrieved: 2026-11-30
area: r10-users
cites: [saket-2014-nodelinkgroup, jianu-2014-groups]
cited_by: [borner-2018-metaphors]
---
**Note on the id given in the brief.** 10.1111/cgf.12631 resolves to a different paper
("Rationale visualization for safety and security"). Crossref gives 10.1111/cgf.12656.

**Problem and contract.** Do people remember relational data better after working with a
map-based drawing (GMap regions, NLG) than with the same node-link drawing (NL), minutes and
days later?

**How it works.** 40 participants, 20 per technique, gender- and background-balanced, between
subjects. Two datasets (books: 50 nodes, 75 links, 3 clusters; LastFM: 200 nodes, 500 links,
6 clusters), MDS + modularity clustering, contiguous GMap regions; NL = same drawing without
regions. Phase 1 free viewing; phase 2 six tasks; phase 3 recall without the drawing, either
after ~2 min of visual illusions (immediate) or 4 days later (long-term), 10 per cell; T1–T6
repeated plus T7 overall shape, T8 colours, T9 cluster neighbours. Bonferroni-corrected Welch
t-tests; logistic regression for the interaction; power analysis for ~15 % effects.

**Results, with their conditions.**
- Recall accuracy higher with NLG: sample mean difference 13.6 %, p = 0.001; Fig. 3 gives the
  95 % CI as [4.7, 22.5] (the text prints [9.1, 25.9], which is the Condition interval — an
  error in the paper) (§6, Fig. 3).
- Long-term recall worse than immediate by 17.5 % (p = 6.9 × 10⁻⁵) with no interaction with
  technique (p = 0.411): maps did not slow forgetting (§5–6).
- The gap is largest on T7–T9 (shape, colours, neighbours); on T1–T6 alone it falls to "just
  under 10 %", still significant (§6, Fig. 4). In T7–T9 each group was shown answer options in
  its own style, so these tasks partly test recognition of the drawing style.
- Phase 2 (with the drawing): NLG 7 % more accurate, p = 0.056, not significant (§4.3).
- Participants spent about 20 s (~25 %) longer exploring NLG; comments: "This is beautiful"
  (§7).

**Limits.** 10 people per cell; four fixed images; one group-colour palette; students aged
21–30. The authors state the datasets may confound the result.

**Takeaways for Everygraph.**
- *A map look may help memory, modestly, with labels and colours present.* Combine with
  jianu-2014-groups (labels explain the memory effect) and borner-2018-metaphors (no recall
  difference): the "maps are memorable" claim is fragile. Do not use it to justify Bubbles or
  Cells.
- *Engagement and beauty.* People linger on and like map-like drawings. Together with the trust
  literature (mayr-2019-trust: aesthetics is one route to trust without checking) this predicts
  that an attractive map is trusted more than it deserves. This is the reason for m5-12, not an
  argument against a good-looking map.

**Safe claims and do-not-claim.** Safe: "in one study of 40 people, recall of small graphs was
about 14 points more accurate after a map-like drawing than after the same node-link drawing".
Do not claim: maps help analysis accuracy (phase 2 n.s.) or slow forgetting (no interaction).

**Citation leads.** Saket et al. EuroVis 2016 short paper on enjoyment (www2.cs.arizona.edu/
~kobourov/enjoy.pdf); Ghani & Elmqvist 2011 (spatial features aid navigation memory); Tory et
al. 2009 (density plots hinder recall).

**Decision proposed.** monitor.
