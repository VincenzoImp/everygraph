---
id: elavsky-2022-chartability
title: "How accessible is my visualization? Evaluating visualization accessibility with Chartability"
authors: Frank Elavsky, Cynthia Bennett, Dominik Moritz
year: 2022
venue: EuroVis 2022 (Computer Graphics Forum 41(3), pp. 57-70)
doi: 10.1111/cgf.14522
record: crossref:10.1111/cgf.14522
fulltext: https://www.domoritz.de/papers/2022-Chartability.pdf
local: /home/tux/graphlab/papers/r10-users/2022-elavsky-chartability.pdf sha256:22d124a29459d6d637d675ad663c02c5e1a7e775e456d39fe31c3f7bc193f612
read: full
read_parts: [Abstract, §1-9, Table 1, Figs. 1-8 (captions), references checked for Deq21a, PFPS12, SHZA16, MLB21]
retrieved: 2026-11-30
area: r10-users
cites: [deque-2021-coverage, szpiro-2016-lowvision, kim-2021-designspace, wu-2021-idd, sharif-2021-screenreader, lundgard-2022-fourlevel, chundury-2022-sensory]
cited_by: [fan-2023-covid, wang-2024-lowvision, sechayk-2026-oncursor]
---
**Problem and contract.** Practitioners cannot answer "how accessible is my
visualization?" because WCAG is general, research is scattered, and community
guidance is tied to one tool. Chartability is a set of testable heuristics for
data visualizations and data interfaces. It covers visual, motor, vestibular,
neurological and cognitive access, not only blindness (§1). It is a design-process
contribution with a light, practitioner-run evaluation, not a validated instrument.

**How it works.** One author (a practitioner at the time) collected WCAG criteria,
research, library documentation, government and community guidance; coded the
segments with 29 codes; grouped them into 45 groups; rewrote each group as a
verifiable heuristic with test procedures and tools (§3, steps 1-4). 26 heuristics
fit WCAG's POUR principles; 19 did not and became three new principles (§3, steps
5-6): Compromising (alternative, transparent, tolerant information flows: tables
and summaries, state of complex interactions, navigation by data structure),
Assistive (reduce the user's cognitive and functional labour; multi-sensory), and
Flexible (respect user and system settings; user control). Ten heuristics are
marked "Critical" (Table 1): low contrast, small text, content only visual,
interaction has only one input, no interaction cues/instructions, no explanation
of how to read, no title/summary/caption, no table, data density inappropriate,
user style change not respected. The audit is a workbook (§4): visual testing
(contrast with dropper and calculator; no text below 12 px/9 pt; colour not
alone), keyboard probing (every interactive function by keyboard; navigation by
data structure, Fig. 2), screen reader inspection, cognitive checks (reading
level; a visible takeaway text, Fig. 4), context checks (high-contrast mode,
Fig. 8; system settings respected). Time per audit: about 30 minutes for a
trained auditor, 2-8 hours for a novice (§4).

**Results, with their conditions.** Pre-validation: email to 4 experts and 6
disabled people; a workshop with 50 attendees; two 2-hour sessions with 14
experts, 5 of them disabled (§5.1). Evaluation: 24 people contacted, 16
interested, 8 environments selected, 19 participants; only 6 interviews and 4
audits are publishable (§5.3). Audit outcomes, out of 45 tests: a Tableau
dashboard failed 7 of 10 Critical tests (full audit: 26 failures, 11 not
applicable); a Pudding essay failed 22 (6 Critical, 6 n/a); an infographic for
disabled users failed 21 (5 Critical, 10 n/a); a Highcharts demo failed 13 (3
Critical, 10 n/a) (§5.3). Contrast failed in 7 of 8 audits that tested it,
87.5% (§4.1). Likert questions (§6): the 3 novice data practitioners all rated
auditing easier and themselves more confident after use; the 3 accessibility
experts did not change. All 6 said they would keep using it. No numbers per
participant are given. v2 has 50 heuristics (§7). The paper cites Deque's
57% automated coverage and Power et al. (CHI 2012) for "standards may only
account for up to half of the needs" (§1).

**Limits.** Six publishable participants, self-report only, no comparison with
another method, no measure of whether audits find real barriers, no
inter-auditor agreement. The authors state that novices' audits were "reasonably
comparable" to theirs but give no figure (§8). A blind expert notes that a
screen-reader user cannot audit colour and does not know what they miss (§6.7).
The heuristics were written for charts and dashboards; zoomable maps, canvas
rendering at million-mark scale and hierarchies are not discussed. Low vision,
motor and vestibular items rest on few studies; §2.1 states there is no research
on low vision (other than CVD) in visualization and none on motor or vestibular
access.

**Takeaways for Everygraph.**
- m5-11 (issue): the WCAG list there covers part of Chartability's Perceivable
  and Operable items. It has nothing for Compromising (a table for every region
  exists in m5-16, but the plan does not test it), Assistive (data density, a
  visible takeaway text: the caption strip is a candidate) or Flexible (system
  high-contrast and forced colours, user styles). Cheapest test: run the 10
  Critical heuristics by hand on `design/preview/style/viewer.html` once, and
  record which ones the axe-core plus Playwright list would not catch. Cost: a
  few hours. Risk: none.
- DECISIONS row "Usability, accessibility and hardware checks": name Chartability
  v2 as the checklist the agent session works through, so that the session has a
  fixed list and a run can be compared with the next. Conditions: the list is
  for charts; add the map-specific items (canvas, zoom, hierarchy) by hand.
- "User style change not respected" is Critical and concerns a canvas directly:
  Windows forced colours does not reach WebGL pixels. Test in Playwright with
  `forcedColors: 'active'` and look at the screenshot.

**Safe claims and do-not-claim.** Safe: "we audited the viewer with Chartability
v2; N of 50 heuristics fail; the list is in the repo." Safe: heuristics are a
cheap complement to standards. Do not claim Chartability is validated: its
evaluation is six self-reports. Do not say an audit with it makes the map
"accessible".

**Citation leads.** Power, Freire, Petrie, Swallow, "Guidelines are only half of
the story", CHI 2012, 10.1145/2207676.2207736 (problems blind users meet that
WCAG does not cover). Marriott et al., "Inclusive data visualization for people
with disabilities: a call to action", Interactions 2021, 10.1145/3457875.
Seizure-risk visualization work [SB20, SSB21]. WebAIM Million (contrast failures).
Chartability v2 workbook (chartability.github.io/POUR-CAF).

**Decision proposed.** adopt, as the checklist of the agent-driven session and of
one hand audit before the 0.1 release; it adds the non-WCAG items (Compromising,
Assistive, Flexible) the plan lacks. Not as evidence of accessibility.
