---
id: greenberg-2008-harmful
title: "Usability Evaluation Considered Harmful (Some of the Time)"
authors: Saul Greenberg, Bill Buxton
year: 2008
venue: CHI 2008 (Proceedings of the SIGCHI Conference on Human Factors in Computing Systems), pp. 111–120
doi: 10.1145/1357054.1357074
record: crossref:10.1145/1357054.1357074
fulltext: https://www.billbuxton.com/usabilityHarmful.pdf (second author's site; published layout)
local: /home/tux/graphlab/papers/r10-users/2008-greenberg-harmful.pdf sha256:3c01b22d7337877b3a0fbfb52cfa11906af69b22a4942c4a00b3bad6c0cb279d
read: full
read_parts: [abstract, all sections pp. 111–119, Figs. 1–2, footnotes]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [ledo-2018-toolkits]
---
**Problem and contract.** An essay, not a study. Claim: "the choice of evaluation
methodology – if any – must arise from and be appropriate for the actual problem or
research question under consideration" (p. 112, p. 119). It has no data of its own; the
numbers it cites are secondary.

**How it works.** Argument by cases. (a) Usability evaluation as weak science: studies are
existence proofs set up to favour the new technique; replications are rarely published
(p. 113). (b) Early designs are sketches; testing them as prototypes kills ideas and
leads to local hill climbing ("getting the design right" before "getting the right
design", Figs. 1–2, pp. 114–115). (c) Usability is not usefulness; methods such as
think-aloud, walkthroughs and heuristic evaluation look for problems, not benefits
(p. 115). (d) Innovations are adopted by a culture over time; a lab test with today's
users and tasks cannot predict that (Marconi, Memex, Sketchpad, NLS; pp. 116–117).

**Results, with their conditions.** Secondary figures only: Barkhuus and Rode's count of
CHI papers, about 70% quantitative and 25% qualitative empirical evaluations (p. 113);
Pinelle and Gutwin, about 1/3 of CSCW systems 1990–1998 not formally evaluated and about
1/4 evaluated in a real setting (p. 119). What to do (p. 118): use usability evaluation
only when the stage and question warrant it; use design critique, design rationale,
alternatives, case studies; for novel ideas existence proofs are fine, for modest
variations prefer risky hypothesis tests and publish data for replication. Footnote
(p. 119): dropping usability testing altogether would be just as wrong.

**Limits.** Opinion and historical anecdote; no evidence that critique or sketching leads
to better outcomes. The historical cases are survivors. Written for research culture at
CHI, not for a product team.

**Takeaways for Everygraph.**
- Two of its points apply to the plan: (1) heuristic evaluation and task sessions find
  problems and say nothing about usefulness (p. 115); m5-06 measures findability of a node,
  not whether the map helps an analyst understand a graph. Pair it with an open,
  usefulness-oriented check (`saraiya-2005-insight`, `wall-2019-value`). (2) Tests should be
  risky: the m5-06 tasks are chosen by the designers of the viewer. Add tasks the designers
  expect to be hard (e.g. two nodes in distant regions; a region whose label misleads).
  Where: m5-06 task list. Cost: a few task scripts.
- The essay supports treating agent sessions as formative critique of a still-changing
  viewer rather than as a gate with a pass rate: a pass/fail threshold on an early viewer
  measures problems, not value.
- The viewer is a modest variation of known designs (zoomable map, breadcrumbs, search),
  not a radical innovation, so the "usability evaluation is harmful" case is weak for it:
  usability testing with people is appropriate here, and the plan's post-0.1 study is the
  right kind.

**Safe claims and do-not-claim.** Safe: "usability evaluation measures problems, not
usefulness, and should match the question (Greenberg & Buxton 2008)". Do not cite it as
evidence that usability tests are unnecessary for a product viewer.

**Citation leads.** Olsen 2007 "Evaluating user interface systems research" (UIST; the
"usability trap"); Lieberman "The tyranny of evaluation"; Zhai's reply; Barkhuus & Rode
2007 (CHI evaluation counts); Tohidi et al. 2006 "Getting the right design and the design
right".

**Decision proposed.** adopt (as framing: keep agent sessions formative, add risky tasks
and a usefulness check; keep the study with people after 0.1).
