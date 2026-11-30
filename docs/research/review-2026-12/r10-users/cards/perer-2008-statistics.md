---
id: perer-2008-statistics
title: "Integrating statistics and visualization: case studies of gaining clarity during exploratory data analysis"
authors: Adam Perer, Ben Shneiderman
year: 2008
venue: CHI 2008, 265–274
doi: 10.1145/1357054.1357101
record: crossref:10.1145/1357054.1357101
fulltext: https://www.cs.umd.edu/~ben/papers/Perer2008Integrating.pdf (author copy; also HCIL TR 2008-03)
local: /home/tux/graphlab/papers/r10-users/2008-perer-statistics.pdf sha256:946aace5ec0a2e8e8adb39cd4d42e4768ad45154d0d40c47082b0d948a694958
read: full
read_parts: [abstract, introduction, related work, SNA & SocialAction, evaluation methodology, case studies 1–4, conclusion, discussion, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction, shneiderman-2006-mils, plaisant-2004-challenge]
cited_by: [bonsignore-2009-nodexl]
---
**Problem and contract.** Claim: statistics alone hide patterns, and node-link pictures
alone rarely give more than a few insights; tightly integrating the two "could
dramatically speed insight development". Second claim: long-term case studies capture how
analysts really work better than lab experiments.

**How it works.** SocialAction 2.0 (rewritten for 10,000–100,000-node networks of the
partners). The workflow follows the mantra with statistics at each step: network-wide
measures (density, diameter, components) beside the layout; rank nodes or edges by a
measure, colour the network by rank; filter by rank with sliders; labels always shown with
size controls; click for all attributes; hover shows a node's edges and neighbours.
Method: four case studies, MILC-style. Phases: interview (1 h, sets goals), training
(2 h), early use (2–4 weeks, weekly visits; developers add requested features), mature use
(2–4 weeks, no changes), exit interview (1 h, goals rated). Participants were not
recruited: they "sought out SocialAction on their own".

**Results, with their conditions.** All four are narratives; no numbers on success or time
are reported.
1. Journalist, US Senate co-voting (all senators connected; edge-weight threshold slider
   at 180 and 290 votes showed partisanship; betweenness "centers of gravity"). He had
   tried KrackPlot, Many Eyes and NetDraw without result.
2. Information-retrieval researcher, PubMed related-article networks for 49 queries: global
   statistics (components, density, diameter) used most; he left cluster results out of his
   analysis "due to the subjective nature of cluster size"; asked for, and got, a
   statistics exporter.
3. SNA consultant, board-interlock network (about 500 organisations, almost 8,000 board
   members): the degree × betweenness scatterplot exposed an outlier trustee; showing
   labels exposed data gaps the client then fixed. He would recommend the tool to clients
   but not adopt it himself; missing: more measures, map editing, *saving edits*, vector
   export.
4. Criminologist (about 350 people, typed relations): multiplex view with stable layout;
   ranking and filtering by person attributes; he was sceptical of pictures until the
   statistics behind them were one click away.
The authors also count 39 of 132 InfoVis/VAST 2005–2007 papers with any user evaluation.

**Limits.** n = 4, self-selected enthusiasts, evaluators are the tool's authors, features
were added during the study (action research), no comparison condition, no measure of
insight or error. "Significant discoveries" is the authors' judgement. Graph sizes are
small (hundreds to thousands of nodes) next to Everygraph's.

**Takeaways for Everygraph.**
- The strongest repeated pattern across cases: an analyst moves between a *number* (a
  ranking, a threshold, a network statistic) and the *picture*, and trusts the picture
  only when the number is one click away (case 4), and trusts a number only when the
  picture shows where it is (cases 1, 3). Everygraph's "exact numbers beside the map"
  (inspection panel, caption strip, Connections panel) is on this line. Level.
- Gaps against this workflow, in the documents read: (1) no ranked list of nodes by a
  measure inside the viewer (see perer-2006-socialaction); (2) no two-measure scatterplot
  linked to the map (case 3's key finding); (3) no edge-weight threshold slider in 0.1
  (case 1; m5-13 has "edges above 10 ETH" in M7, live mode only). (2) fits m5-13 or a
  later issue; the cheapest version is in Python: `m.highlight()` from a scatter in a
  notebook, which Everygraph already allows.
- Case 2's distrust of cluster granularity is a direct warning for a map built on one
  community hierarchy: show that a region is one partition among many (m5-12 "honest map"
  already plans this; this card is a user-side reason).
- Case 3's "save edits" and case 2's "export statistics": Everygraph's selection-to-Python
  and URL state cover export; saving analyst annotations is not planned (see synthesis).
- Evaluation method: Everygraph's agent-driven checks (m5-06) cannot see this kind of
  long-term use. A MILC-lite with 2–3 real analysts after 0.1 (m8-09) is the matching
  method; it gives formative findings, not rates.

**Safe claims and do-not-claim.** Safe: "in four long-term case studies, analysts used
ranked measures, scatterplots and threshold filters together with a node-link view
(Perer and Shneiderman 2008)". Do not claim the integration was shown to speed insight:
nothing was measured against a baseline.

**Citation leads.** Perer and Shneiderman 2009 CG&A (design guidelines from these cases);
Perer and Shneiderman 2008 IUI (systematic yet flexible guides); Saraiya et al. 2006
(longitudinal insight study); Greenland (graph signatures).

**Decision proposed.** experiment: add a linked ranked list per selection to m5-06; record
the scatterplot as a post-0.1 idea under m5-13.
