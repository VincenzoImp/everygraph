---
id: wu-2021-idd
title: Understanding Data Accessibility for People with Intellectual and Developmental Disabilities
authors: Keke Wu, Emma Petersen, Tahmina Ahmad, David Burlinson, Shea Tanis, Danielle Albers Szafir
year: 2021
venue: CHI '21, Article 606, 16 pages
doi: 10.1145/3411764.3445743
record: crossref:10.1145/3411764.3445743
fulltext: https://stateofthestates.ku.edu/sites/stateofthestates/files/2023-03/CHI-Paper.pdf (copy hosted by the State of the States project site, ku.edu)
local: /home/tux/graphlab/papers/r10-users/2021-wu-idd.pdf sha256:cdc98fadb1aadcbefe753f29ea5a12efaa76e1b3d7efb0fc64b5f92189a8a3e6
read: full
read_parts: [Abstract, §1-6.1, Table 1, Figs. 1-5 (captions)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability, angerbauer-2022-cvd, sechayk-2026-oncursor]
---
**Problem and contract.** Do visualization guidelines made with neurotypical
participants hold for people with intellectual and developmental disabilities
(IDD)? Three factors: chart type, embellishment (abstract, chart junk, icons),
continuity (continuous vs discrete marks). Scope: simple charts of self-advocacy
data, not interactive or network views.

**How it works.** Remote, moderated Zoom sessions (§4.3). 34 participants, 12 with
IDD (6 intellectual disability, 6 autism), 22 without, ages mean 30.3 (§4.4).
Stimuli: D3 charts 900 × 550 px; time series (bar, line; 18 points) and
proportions (pie, stacked bar, treemap; 5 categories) × 3 embellishments × 2
continuities, each for two tasks (§4.1). Tasks with 2-3 answer options, set with
practitioners to avoid frustration: extrema, trend, value interval, comparison
(§4.2). Synthetic data with tuned difficulty (§4.2.1). 15 tutorial items with
feedback. Interviews between blocks (hierarchical preference questions). GLiMs
per task with ability level and design factors; 95% bootstrapped CIs (§5,
Table 1). $10 gift card.

**Results, with their conditions** (Table 1, Figs. 3-5).
- People with IDD were above chance on all tasks; ability level was significant in
  all eight models.
- Chart type, value estimation: with IDD, stacked bars 54.2% ± 10.2% vs pie 25.0% ±
  10.3% (χ²(5,32) = 10.264, p < .006); pie was below chance. Non-disabled
  participants showed no chart-type effect. Overall, bars beat lines for extrema
  (90.3% vs 80.6%) (§5.1).
- Embellishment: icons sped up trend judgments (11.6 s vs 14.6 s chart junk and
  14.7 s abstract) but widened the extrema accuracy gap (IDD 81.3% vs control
  98.9%) (§5.2). Autistic participants tended to prefer abstract marks;
  participants with intellectual disability liked embellishment (qualitative).
- Continuity: discrete marks raised extrema accuracy for IDD from 79.2% to 91.7%
  and made trend detection about 20% faster (21.1 s to 16.8 s); control unchanged
  (§5.3).
- Guidelines (§6): avoid pie charts; use familiar metaphors (stairs, pizza);
  manage visual complexity; use discrete encodings for axis-aligned charts. The
  designs that helped IDD did not hurt the control group.

**Limits.** 12 participants with IDD, two diagnoses pooled, recruited through a
self-advocacy network; no correction for the many tests in Table 1 (the paper
notes some p values only as marginal); 2-3 answer options make chance high
(33-50%); synthetic data; static charts; no interaction, no zoom, no hierarchy.
Authors state that no design fits all and that sample size prevents analysis of
individual differences (§6.1).

**Takeaways for Everygraph.**
- The plan has no item for cognitive access. The DECISIONS row checks with
  Nielsen's heuristics and an LLM agent; neither represents people with IDD, and
  this paper shows their results differ from non-disabled baselines in ways an
  agent would not predict (pie below chance, icons helping speed but hurting
  accuracy).
- What transfers is general and cheap: plain-language captions (m5-12's caption
  strip), exact counts as numbers next to areas (the map already labels counts),
  discrete and labelled rather than area-only quantities, few simultaneous
  encodings. Where: `design/DECISIONS.md` as a rule for the caption strip and the
  inspection panel; Chartability's Understandable and Assistive items as the
  check. Cost: wording review. Risk: low.
- Not transferable: any effect size to a zoomable network map. Nobody has tested
  people with IDD on node-link or nested-region maps (none found in this cluster).

**Safe claims and do-not-claim.** Safe: "we follow plain-language and
label-the-number rules suggested for cognitive access (Wu et al. 2021)." Do not
claim the viewer is usable by people with cognitive disabilities: no such test is
planned, and the evidence base is 12 people on simple charts.

**Citation leads.** Wu et al. 2023 "Data, data, everywhere" (arXiv 2303.05655);
Wu et al. ASSETS 2024 "Our stories, our data" (arXiv 2408.16072); arXiv 2309.12194
(cognitively accessible visualizations); arXiv 2608.17039 "What cognitive
accessibility reveals about data visualization" (2026); W3C COGA "Cognitive
Accessibility User Research"; Haroz et al. ISOTYPE (working memory).

**Decision proposed.** defer the claim, adopt the cheap rules: the plan should say
plainly that cognitive access is not evaluated in 0.1.
