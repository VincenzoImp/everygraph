---
id: block-2022-provenance
title: "The Influence of Visual Provenance Representations on Strategies in a Collaborative Hand-off Data Analysis Scenario"
authors: Jeremy E. Block, Shaghayegh Esmaeili, Eric D. Ragan, John R. Goodall, G. David Richardson
year: 2022
venue: IEEE TVCG (VIS 2022; Crossref lists year 2022, pages 1–11, no volume)
doi: 10.1109/TVCG.2022.3209495
arxiv: 2208.03900
record: crossref:10.1109/tvcg.2022.3209495
fulltext: https://arxiv.org/abs/2208.03900v1
local: /home/tux/graphlab/papers/r10-users/2022-block-provenance.pdf sha256:dbf53f66b40f18cbc801d4690c26cc498a5961dbb923ff51cc23eaba8def8a7c
read: full
read_parts: [§1–6, §5.1 limitations, Figs. 1–7, reference list]
retrieved: 2026-11-30
area: r10-users
cites: [heer-2008-histories, ragan-2016-provenance, xu-2020-provenancesurvey]
cited_by: []
---
**Problem and contract.** When a second analyst continues a first analyst's work, does a
provenance view help, and does its form matter? Two forms are compared: *Coverage* (what
was looked at, no time) and *History* (what was done, in order). Text documents, not
graphs. The arXiv v1 (8 August 2022) was read; the published version was not compared.

**How it works.** Between-subjects, remote, 30 minutes per session, think-aloud, screen
recording, interaction logs, semi-structured interview (§3.4).
- Participants: 41 undergraduates from an upper-level CS course, paid in course credit;
  5 excluded (technical problems, language, misunderstanding); 36 analysed, 12 per
  condition, later ones assigned to balance groups. Self-rated analysis ability mean 3.14
  of 10: novices (§3.5).
- Task: VAST Challenge 2010 mini challenge 1 (fictional arms dealing), 103 documents, 16
  relevant (§3.2). All conditions got a note from "Analyst A", made from a researcher's
  pantomimed session (15 documents opened, 31 searches, 53 highlights) leading to a
  partly correct conclusion (§3.3).
- Conditions: Control (note only); Coverage (list of countries with bars of the share of
  documents A explored; click colours those documents); History (11 segments of A's
  searches and highlights with small timelines; click colours the documents of a segment)
  (§3.3, Fig. 2).
- Measures: written conclusion scored by one author on a four-level rubric; confidence
  coded high/low from hedges in the interview (one coder, a second on edge cases);
  overlap and independence ratios of documents opened vs A's; interaction rate;
  filtering events; strategies from open coding of the first 10 minutes by one author.

**Results, with their conditions.**
- Written conclusions: no systematic difference by condition; the rubric did not have
  the fidelity to detect one (§4.1, §5.1).
- Confidence: 55% high, 45% low overall. Fisher's exact test found a main effect of
  condition (p < 0.05); Bonferroni post hoc tests found no pairwise difference (§4.1,
  Fig. 3). The text says the majority of the History group had low confidence (§5).
- Overlap ratio: no significant difference (Fig. 4a).
- Independence ratio: Kruskal–Wallis H(2) = 7.01, p < 0.05; Dunn post hoc significant only
  History vs Control (p < 0.05) (§4.2, Fig. 4b). Epsilon-squared is about 0.20 (my
  computation, H/(n−1) with n = 36); the paper reports no effect size.
- Medians: Control opened 41.5 documents at 0.95 interactions/s; History opened 28.5
  documents with 18.0 filtering events (difference not significant) (§4.2).
- Filtering done by minute 15: Fisher's exact p < 0.001; History differed from Control
  (p = 0.001) and from Coverage (p < 0.001); Coverage vs Control no difference (§4.2,
  Fig. 5). This partly reflects the History panel's design: one click per segment.
- Strategies: keyword browsing, random access, reviewing origin, starting over (n = 4);
  association with condition not significant (§4.3, Fig. 6).
- "Overwhelmed": from interviews and observation of the History group, not counted (§5).
- Hypotheses: H1 (history leads to more verification) "supporting evidence"; H2 (coverage
  lets users move on quickly) rejected: Coverage was not better than Control (§5).

**Limits.** n = 12 per cell, novice students, one scenario, text data, 30 minutes. Many
tests with few corrections reported, one coder for the main qualitative measures, no
effect sizes, no measure of correctness that worked. The History panel's interaction cost
(click each segment) is confounded with "history" as content. The prior analyst was
pantomimed. Authors list most of these (§5.1).

**Takeaways for Everygraph.**
1. *Do not ship an interaction history as a sharing feature.* The only firm finding is
   that a full step history changed what the second person read (less independent work)
   and, by their report, overloaded them; coverage was not better than a note. So for a
   shared `.egmap` the minimal design is the author's short note plus named views
   (bookmarks), not a log. Where: m5-06 scope stays as is; record the reason in
   `design/DECISIONS.md` if history is proposed later.
2. *Self-navigation is a different need.* A short back stack (back/forward over views,
   kept in the session or browser history) helps the user who is exploring, and is not
   shared. It is cheap if URL state exists (each view a history entry). This study says
   nothing for or against it.
3. *Privacy.* An interaction log in a shared map shows what the author looked at, which in
   a summary map can point to a small, sensitive region. Never include it in a summary
   export.
Cheapest falsifiable test, only if someone proposes history sharing: 6–8 people continue a
colleague's map with (a) note plus 3 named views vs (b) the same plus a step history;
measure time to the first new finding and whether the colleague's errors are caught.

**Safe claims and do-not-claim.** Safe: "In a 36-person hand-off study with text
documents, a step-by-step history made continuing analysts open fewer documents of their
own (independence H(2) = 7.01, p < 0.05; History vs Control only), and History users
reported feeling overwhelmed." Do not claim that coverage views "help", that history
"lowers accuracy", or that the result holds for graph maps or expert analysts.

**Citation leads.** Zhao et al., knowledge-transfer graphs for hand-off (TVCG 24(1) 2018,
10.1109/TVCG.2017.2745279) [75]; Sarvghad and Tory, analysis history for collaboration
(GI 2015) [56]; Sarvghad, Tory, Mahyar, dimension coverage [57]; Mathisen et al.,
InsideInsights [38]; Wall et al. on coverage and bias [68]; Ragan et al., level of detail
of provenance [52].

**Decision proposed.** reject a shared interaction history for 0.1 and m9-06; monitor
hand-off studies with expert users.
