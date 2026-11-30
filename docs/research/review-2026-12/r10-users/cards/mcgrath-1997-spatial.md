---
id: mcgrath-1997-spatial
title: The effect of spatial arrangement on judgments and errors in interpreting graphs
authors: Cathleen McGrath, Jim Blythe, David Krackhardt
year: 1997
venue: Social Networks 19(3), 223–242
doi: 10.1016/S0378-8733(96)00299-7
record: openalex:W2000493345
fulltext: http://www.analytictech.com/borgatti/mcgrath.pdf
local: /home/tux/graphlab/papers/r10-users/1997-mcgrath-spatial.pdf sha256:883fab5c2067e139e8c608be2f1c53f8a53ba20fb89669b83ccbd80931bd219a
read: full
read_parts: [§1–4, Tables 1–10, Figs. 1–6, Appendix Tables A.1–A.2 (A.3–A.10 badly extracted by pdftotext)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Does the position of a node in a drawing change what viewers infer
about its structural role, when the graph itself is held fixed? Three judgments: prominence
(close to degree), bridging (close to betweenness), and the number of subgroups.

**How it works.** 80 graduate students who had just finished an organisational-theory course.
One graph: 12 actors, 48 directed (symmetric) ties, density 36 %, four cliques; degree and
betweenness correlate r = 0.93 (§2.2, Table 2). Five hand-made arrangements of the same graph
(Fig. 1); arrangement 5 is a circle. Each student saw three of five in an incomplete balanced
Latin square (Table 1; N per questionnaire 12–20). For five focal nodes A–E (true order
A = B > C > D = E on both measures) students rated prominence and bridging on 1–7 Likert scales
and wrote the number of subgroups. Scores were mean-centred per respondent; OLS per node with
arrangement dummies against the circle and respondent controls (Tables 5, 7); Kolmogorov–Smirnov
tests on group counts (Table 9); error types α (equal judged different), β (different judged
equal), γ (order reversed) (Figs. 5–6).

**Results, with their conditions.**
- Position moved judgments of the *less central* nodes. The arrangement dummies were jointly
  significant for prominence only for D and E, the two least prominent nodes (Table 5); for
  bridging for A, B and E (Table 7). The top nodes A and B were *not* rated more prominent when
  drawn in a central cluster (arrangement 1) — the authors' own contradiction of the simple theory.
- Placing a node between clusters raised its bridging score; moving it to the centre raised its
  prominence (§3.2.1–3.2.2, coefficient signs in Tables 5 and 7).
- Reversal errors are common: in arrangement 1, 40.9 % judged C less prominent than E although
  C has the higher degree (Appendix Table A.1, quoted in §3.3); only 47.7 % saw A and B as equally
  prominent. For bridging the same C < E error was 13.6 % (Table A.6, quoted in §3.3).
- The circle hid differences: 29 % gave all five nodes equal bridging scores in the circle, at
  most 4 % in any other arrangement (Table 10, quoted in §3.3).
- Group counts differed between arrangements only at p = 0.08 (ANOVA, §3.2.3); distributions
  differed by K–S mainly for the circle (Table 9, Fig. 3). The best arrangement for prominence
  (2) was not the best for group count (1) (§3.3, Fig. 4).

**Limits.** One 12-node graph, hand-drawn layouts, one population (business graduate
students), Likert ratings without time, many per-node regressions without correction. Table
extraction from the scan is partly garbled, so only numbers quoted in the running text are used
here. Effects are modest and node-dependent; "the influence can be predicted to some degree"
(§4) is the authors' fair summary. No replication at scale is cited.

**Takeaways for Everygraph.**
- *Centrality read from position.* The map places siblings by stress on the parent's quotient
  graph (D17), so a region drawn at the centre of its parent will be read as "core". The
  evidence predicts this mostly for small or weakly coupled regions, which are the ones most
  likely to be misread. Where: m5-12 caption text ("position inside a parent follows its
  connections; the centre is not a rank"), and the Connections panel's ranked pairs as the place
  to read centrality. Cost: text only. Test: show 10 people two maps of the same parent with the
  siblings' positions permuted; ask which region is "most central"; count answers that follow
  position rather than the coupling numbers.
- *No single best drawing.* The arrangement that conveys rank is not the one that conveys
  groups (§3.3). This supports keeping exact numbers (panel, matrix) beside the picture rather
  than tuning the layout for one reading.

**Safe claims and do-not-claim.** Safe: "in a controlled study, moving a node toward the centre
or between clusters changed how prominent or bridging viewers judged it, while the graph stayed
the same". Do not claim: that viewers always read centrality from position (top nodes resisted),
or effect sizes for large graphs (12 nodes only).

**Citation leads.** Blythe et al. GD'95 (earlier version); Krackhardt's KrackPlot work; later
layout-bias studies on social networks (e.g. Huang, Hong, Eades on layout effects on sociogram
perception, 2005–2007) — see leads file.

**Decision proposed.** adopt (as evidence for the m5-12 caption and for keeping exact rankings
beside the map); no product change by itself.
