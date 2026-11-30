---
id: plaisant-2004-challenge
title: "The challenge of information visualization evaluation"
authors: Catherine Plaisant
year: 2004
venue: AVI 2004 (Proceedings of the working conference on Advanced Visual Interfaces), 109–116
doi: 10.1145/989863.989880
record: crossref:10.1145/989863.989880
fulltext: http://web.archive.org/web/20250507052831/http://www.cs.umd.edu/hcil/trs/2004-19/2004-19.pdf (the author's UMD HCIL tech report 2004-19, preprint headed "To appear in IEEE Proc. of AVI 2004"; the live URL now returns 404, so the Wayback copy was read)
local: /home/tux/graphlab/papers/r10-users/2004-plaisant-challenge.pdf sha256:d85517b9cdb2ed2867f65a9e17fec0bd80a74147ce5f0e025aa4c205a6e3c90f
read: full
read_parts: [§1–6, Figs. 1–8; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [lam-2012-scenarios, isenberg-2013-practice, shneiderman-2006-mils]
---
**Problem and contract.** A position paper. Lab usability tests and controlled experiments
show faster task times and fewer errors, but adopters need evidence of utility in real
settings. Infovis is hard to evaluate because use is long, exploratory, and discovery is
rare. No new study; one anecdotal field report (DataMap).

**How it works.** Reviews practice through a survey of about fifty infovis user studies
(Komlodi et al. 2004, [4]): four kinds of evaluation (controlled experiments on design
elements; usability evaluation of a tool; controlled comparisons of tools; case studies in
realistic settings, the least common) (§2). Lists challenges (§3), next steps (§4:
benchmark data and tasks, case studies and success stories, toolkits), and three
technology-transfer stories (§5: FilmFinder to Spotfire, treemaps, DataMap).

**Results, with their conditions.**
- Lab tasks are mostly "locate and identify"; compare, associate, rank, cluster, correlate
  are rarely tested ([4], §3.1). Report results per task, not pooled: "in all our
  visualization experiments, tools performed differently for different tasks" (§3.1).
- Short studies with novices measure learning of syntax, not meaning; longitudinal studies
  help but are harder (§3.2.1). Free exploration in a lab "is likely to fail with the
  subjects of typical studies using subject pools" (§3.2.2).
- **DataMap (§5, Example 3, pp. 6–7):** the designers' "numerous demonstrations and tests
  ... in the lab had made us confident that average users could understand and use it
  after a minute or two of demonstration". Census Bureau usability tests with untrained
  "off-the-street" novices showed many could not get started; problems with zooming,
  multi-selection, sliders, and reading the scattergram (dots as areas). Fixes: a simpler
  initial interface, a zoom that cannot go to empty areas, "sticky note" help. No counts
  are given.
- InfoVis 2003 contest: 8 entries; comparing systems was hard even with fixed data and
  about 40 tasks in 11 categories; entries described features, not results (§4.1).
- Universal usability: public tools need text alternatives (tables beside maps), colour-
  safe palettes, low-end devices (§3.4).
- Peet's treemap figure: 92% vs 12% "shopping online was easy" (Fig. 1 caption), a
  marketing survey with no n or method; not evidence.

**Limits.** Opinion and experience; no data of its own. The DataMap story has no numbers
and no method beyond "usability tests". The four kinds of study come from a second-hand
tech report. Preprint, not the published text.

**Takeaways for Everygraph.**
1. *The DataMap story is the failure mode of the agent-session gate.* Designers and their
   demos predicted that people would manage; untrained novices did not. An agent briefed
   by the designers, reading the accessibility tree, is closer to the designers than to an
   off-the-street analyst. Where: DECISIONS row "Usability, accessibility and hardware
   checks" (its italic reason already says sessions "do not certify absence"); m5-06.
   Cheapest falsifiable test: before the 0.1 freeze, 3 untrained people (any colleagues
   who have not seen the viewer) do the m5-06 tasks once, thinking aloud, 20 minutes each;
   compare their blocking problems with the agents' list. If people hit a blocking problem
   the agents did not report, the agent gate is shown to miss what matters. This needs the
   owner's hands; it is the smallest human check that can falsify the current design.
2. *Per-task reporting* (§3.1) is already in m5-06 ("≥ 4 of 5 on each task"); keep it, and
   never pool the three tasks into one rate.
3. *Tasks beyond locate.* m5-06's three tasks include "find what connects two regions"
   (associate) and "describe its community" (summarize), which is good; Plaisant's point
   is that such tasks are hard to score. Define the scoring rubric for "describe its
   community" in advance (what counts as correct), or the success rate is arbitrary.
4. Text alternatives beside the map (§3.4) supports m5-16; not in this cluster's scope.

**Safe claims and do-not-claim.**
- Safe: "Lab demonstrations can mislead designers about novices' first use (Plaisant 2004,
  DataMap)."
- Safe: "Infovis evaluations rarely test tasks beyond locate and identify (as reported in
  Plaisant 2004 from Komlodi et al.)."
- Do not cite the 92% / 12% treemap figure as evidence of anything.
- Do not cite DataMap as a measured result; it is an anecdote without counts.

**Citation leads.** Komlodi, Sears, Stanziola 2004, Information Visualization Evaluation
Review (UMBC tech report); Plaisant 2004 "Information visualization and the challenge of
universal access" (Exploring Geovisualization); North et al. DataMap usability revision
[38]; InfoVis 2003 contest and benchmark repository; Chen–Czerwinski 2000 IJHCS special
issue on empirical evaluation of infovis.

**Decision proposed.** experiment — run the 3-person untrained check once before the 0.1
freeze if the owner can; otherwise record in the DECISIONS row that the agent gate is
unvalidated against people, with DataMap as the reason.
