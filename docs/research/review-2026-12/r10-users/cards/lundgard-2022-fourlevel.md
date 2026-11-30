---
id: lundgard-2022-fourlevel
title: "Accessible Visualization via Natural Language Descriptions: A Four-Level Model of Semantic Content"
authors: Alan Lundgard, Arvind Satyanarayan
year: 2022
venue: IEEE TVCG 28(1):1073-1083 (IEEE VIS 2021)
doi: 10.1109/TVCG.2021.3114770
record: crossref:10.1109/TVCG.2021.3114770 (also openalex:W3202687543, arxiv:2110.04406)
fulltext: https://arxiv.org/pdf/2110.04406
local: /home/tux/graphlab/papers/r10-users/2022-lundgard-fourlevel.pdf sha256:7766404835a44963462000fefeb6031dee60640f3ca1a5f533830531df99f416
read: full
read_parts: [§1-6, Tables 1-4 (Table 4 heatmap cells read from the rendered page 8), Figs. 1-2, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [sharif-2022-voxlens]
---
**Problem and contract.** Which content should a natural language description of a chart
carry, and do blind and sighted readers value the same content? The work builds a model
of description content and uses it to compare the two reader groups. Scope: English text,
static bar, line and scatter charts. No networks, no maps, no interaction.

**How it works.** Two parts.
- Model (§3). Grounded theory. Open coding of 330 student descriptions (over 100
  students, minimal prompt) plus 20 descriptions by the authors (§3.1). Then a corpus: 50
  charts (Table 1: 15 bar, 18 line, 17 scatter; 21 easy, 20 medium, 9 hard), 120 Prolific
  workers, 5 charts each, 582 descriptions, 2,147 sentences (§3.2.2). Workers got
  pre-written L1 sentences and were told to add other content; they were not told that
  blind people would read the text (§3.2.1). Two authors coded every sentence and resolved
  disagreements by discussion. No inter-rater agreement statistic is reported.
- The four levels (Table 2, §4):
  - L1 elemental and encoded: chart type, title, encodings, axis ranges, labels, colors.
    Needs the spec or the image. "Perceiver-independent".
  - L2 statistical and relational: descriptive statistics, extrema, outliers,
    correlations, point-wise comparisons. Needs the spec or the backing data.
    Perceiver-independent.
  - L3 perceptual and cognitive: complex trends, pattern synthesis, exceptions, in
    commonplace words ("fluctuate", "visible gap"). Perceiver-dependent.
  - L4 contextual and domain-specific: causes, current events, social context, "insight".
    Perceiver-dependent "in a stronger sense": "at-present a uniquely human endeavor"
    (§4.4), with narrow-domain systems as a possible exception.
  - Corpus share (§3.2.2, Fig. 2): L1 9.1% (low because L1 was given as the prompt),
    L2 35.1%, L3 42.9%, L4 12.9%.
- Evaluation (§5). 15 charts (5 per type, topic, difficulty). For each chart the reader
  ranked 4 descriptions, one per level, unlabeled, random order, 1 = least useful to 4 =
  most useful; "useful" left undefined on purpose (§5.1). The descriptions were curated by
  the authors from corpus sentences so that each chunk holds one level only (Table 3.C).
  A fifth, irrelevant sentence served as attention check; failers were dropped (count of
  dropped responses not reported). 30 blind readers (screen-reader users, recruited
  through contacts and Twitter, each ranked all 15 charts, about 1 h, $50/h) and 90
  sighted Prolific readers (5 charts each, about 20 min) (§5.2.1). Each chart was ranked
  30 times per group. Blind readers used VoiceOver 10, JAWS 10, NVDA 9, other 1 (§5.2.2).
  Analysis: Friedman test per group, Nemenyi post-hoc pairs (§5.3); then a questionnaire
  with 7-point Likert items and open answers (§5.4).

**Results, with their conditions.**
- Rank counts (Table 4 upper, 450 rankings per level per group; columns rank 1..4):
  - Blind: L1 196/107/46/101; L2 42/107/170/131; L3 35/81/161/173; L4 177/155/73/45.
  - Sighted: L1 223/98/42/87; L2 92/179/116/63; L3 43/87/170/150; L4 92/86/122/150.
- Friedman p < 0.001 in both groups (§5.3). Nemenyi pairs (Table 4 lower): blind, L1 vs L4
  p < 0.321 and L2 vs L3 p < 0.148 are not significant, all other pairs p < 0.001;
  sighted, only L3 vs L4 (p < 0.059) is not significant.
- Reading: blind readers put L2 and L3 on top and L1 and L4 at the bottom (Regions 4.C,
  4.A, 4.B). Sighted readers put L3 and L4 on top (Region 4.F). L3 is top or near top for
  both groups.
- L1 is bimodal: ranked "most useful" 101 times by blind and 87 times by sighted readers
  (§5.3). The text explains it: 40% (n=12) of blind readers said the best description
  combines levels; L1 alone is "almost useless" (BR9) but fine with L2 or L3 (§5.4.4).
- L4: 63% (n=19) of blind readers said descriptions must not hold subjective
  interpretation, context or editorializing; 41% (n=37) of sighted readers wanted a story;
  4% (n=4) of sighted readers wanted L4 excluded (§5.4.2).
- Some blind readers preferred L3 over L2: "summary of the overall trends and
  distributions ... rather than just ... extreme values or means" (BR26, §5.4.3).
- About 12% of both groups wanted descriptions as short as possible (§5.4.4).
- Faceting by chart type, topic or difficulty showed no significant differences (§5.3,
  no statistic given).
- Blind readers distrust automatic description: Facebook and Apple auto-descriptions are
  "more of a timewaster than useful" (§5.4.5).

**Limits.**
- No test between the groups. The paper says the groups "differ significantly", but it
  only runs Friedman within each group (§5.3). The difference is descriptive.
- The 1,800 rankings per group are not independent: 30 blind people gave 15 rankings each,
  90 sighted people gave 5 each. Friedman treats rankings as blocks; the per-person
  clustering is ignored. No effect sizes (Kendall's W) are given. "p < 0.321" is odd
  notation for a p-value.
- The level is confounded with the specific text. Each level was one curated chunk per
  chart, written by different crowd workers, with different length and style. A reader
  may rank a chunk for its wording, not its level.
- Isolated levels are an artificial choice: 40% of blind readers said they want a mix.
  The study does not test mixes or ordering.
- "Useful" is undefined and no task was done with the text. Preference, not
  comprehension or accuracy, was measured.
- Recruitment: blind readers via the authors' network and Twitter, mostly 20-40 years old,
  60% with a Bachelor's degree (§5.2.2). Self-rated statistical skill is high in both groups.
- Simple charts only. Graphs, hierarchies, maps and interactive exploration are out of scope.

**Takeaways for Everygraph.**
1. Coverage of the m5-16 description template (`plan/issues/m5-16-nonvisual-navigation.md`).
   Kind = L1. "Shown X of Y" = L1 (what is rendered, plus truncation). Exact count = L2.
   Position among siblings ("3 of 64", ordered by size) = L2 (a rank, a comparison). Strongest
   connection with its weight = L2 (an extremum). So the template is L1 + L2 and has no L3
   or L4. That is a combination of levels, which blind readers asked for (§5.4.4), and it
   avoids the bottom-ranked L1-only description. Where: m5-16 scope, template line. Cost: none.
2. L3 is the gap. Blind readers rank it top (L3 rank 4 count 173, Table 4) and ask for
   "overall trends and distributions" (§5.4.3). For a region, a computed shape statement
   can play this role without a human: e.g. "the largest child holds N% of the nodes", "most
   edges stay inside the region" or "links go mainly to one sibling". In the paper's terms
   such computed facts are L2 told in plain words; the paper allows plain wording for L1/L2
   (§4.3: "natural"-sounding articulation is "necessary but insufficient for Level 3
   membership").
   Proposal: add one optional "shape" sentence, deterministic, from the hierarchy artifact,
   at a verbose setting; keep the default short (12% want brevity, §5.4.4). Where: an
   issue note on m5-16, after the tree works. Risk: longer announcements per keystroke;
   the paper measures static descriptions, not per-step announcements in a tree.
3. L4 must not be generated by Everygraph. Blind readers rank it last (L4 rank 1 count 177,
   Table 4; 63% against, §5.4.2), and the authors say L4 is "a uniquely human endeavor"
   (§4.4). The paper's own path: auto-generate L1 and L2 (e.g. via ARIA), let human authors
   write L3 (§6). For Everygraph: a map author may attach a note to a region in the
   `.egmap` (human L4), shown as authored text, separate from the computed lines.
4. MCP agent (`plan/issues/m9-02-mcp-server.md`). The "region card" tool returns L1/L2
   exact numbers, which is the perceiver-independent part, the part that does not depend
   on the reader. An LLM that narrates a map will add L3/L4 on its own. The paper suggests
   this suits sighted readers (L4 rank 4 count 150, Table 4) but not blind readers, and
   blind readers distrust auto-descriptions (§5.4.5). So: tools return facts; any agent
   narrative should keep facts and interpretation apart, and the agent's prompt or docs
   should say "numbers come from the tool, interpretation is the agent's". Cheap test: in
   the m9-02 evaluation set, check that every number in an agent answer appears in a tool
   result.
- Cheapest falsifiable test for 1-2: in the formative agent session of m5-16, and later
  with screen-reader users, compare the template with and without the shape sentence on the
  same tasks; record task success and steps, not only preference.

**Safe claims and do-not-claim.**
- Safe: "Descriptions can be classified into four levels: encoding, statistics,
  perceived trends, context (Lundgard and Satyanarayan 2022, Table 2)." "In their ranking
  study on bar, line and scatter charts, 30 blind readers ranked statistics and trends
  above encoding-only and context descriptions (Table 4)." "Most blind participants (19 of
  30) did not want subjective context in descriptions (§5.4.2)."
- Do not claim: that the study shows the levels help comprehension or task accuracy (it
  measured preference only); that it applies to network maps or tree navigation; that blind
  and sighted groups differ significantly in a tested sense (no between-group test); that
  L1 is useless (it is bimodal, ranked top 101 times by blind readers).

**Citation leads.** Backward: Lundgard, Lee, Satyanarayan 2019 "Sociotechnical
Considerations for Accessible Visualization Design" (VIS) [67]; Morash et al. 2015
templates for novice describers (TACCESS) [72]; Moraes et al. 2014 textual summaries of
line graphs for blind users (ASSETS) [71]; Demir, Carberry, McCoy 2012 (Computational
Linguistics) [27]; Kim et al. 2021 accessible visualization design space (CGF) [53];
Obeid and Hoque Chart-to-Text [78]; Srinivasan et al. Voder data facts [92]; Hearst and
Tory 2019 charts in chatbots [42]; MacLeod et al. CHI 2017 blind users and generated
captions [69]. Forward: work that uses the four levels for chart captioning benchmarks and
LLM captions (search "four-level model" "semantic content" citing this DOI). Corpus:
http://vis.csail.mit.edu/pubs/vis-text-model/data/.

**Decision proposed.** adopt (as a vocabulary and a guard), experiment (for L3). Adopt the
levels to label each line of the m5-16 template and the m9-02 region card, keep both at
L1+L2 computed facts, and never auto-generate L4. Experiment with one optional computed
"shape" sentence. The evidence is preference on simple charts, not performance on maps, so
nothing here is a gate.
