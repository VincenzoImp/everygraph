---
id: lam-2012-scenarios
title: "Empirical Studies in Information Visualization: Seven Scenarios"
authors: Heidi Lam, Enrico Bertini, Petra Isenberg, Catherine Plaisant, Sheelagh Carpendale
year: 2012
venue: IEEE Transactions on Visualization and Computer Graphics 18(9)
doi: 10.1109/TVCG.2011.279
record: crossref:10.1109/tvcg.2011.279
fulltext: https://petra.isenberg.cc/publications/papers/Lam_2012_ESI.pdf (author copy, headed "JOURNAL SUBMISSION", 20 pages; page numbers below are this copy's; the HAL copy hal-00932606 sits behind an anti-bot page)
local: /home/tux/graphlab/papers/r10-users/2012-lam-scenarios.pdf sha256:965a50e2de6460b551b934bcf8788bd3592c5ee9f7ecda915d6f26cd616b7b29
read: full
read_parts: [§1–8, Tables 1–4, Figs. 1–2, Appendix A; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: [plaisant-2004-challenge, shneiderman-2006-mils, greenberg-2008-harmful]
cited_by: [isenberg-2013-practice]
---
**Problem and contract.** A descriptive (not prescriptive) guide to choosing an evaluation
by its goal, not by its method (§5, §7.2.3). The authors coded the evaluations of
information-visualization papers and grouped them into seven "scenarios", each with goals,
questions, methods and examples. Pure SciVis papers were excluded (Table 2 note).

**How it works.** Corpus: 850 papers from EuroVis (2002–2011), InfoVis (1995–2010), IVS
(2002–2010) and VAST (2006–2010); 361 report at least one evaluation (Table 2, p. 5).
Three of the authors open-coded parts of the corpus, tags grew from 8 to 17 by consensus
(§5 step 2), then were grouped into 7 scenarios (Table 3, p. 14). No inter-coder
reliability is reported. The coded list was published (bit.ly link, §5).

The seven scenarios (§6, Table 4):
- Process: UWP (environments and work practices), VDAR (visual data analysis and
  reasoning), CTV (communication through visualization), CDA (collaborative data analysis).
- Visualization: UP (user performance: time, error, objective measures), UE (user
  experience: subjective feedback; methods include informal evaluation, usability test,
  field observation, questionnaire), VA (visualization algorithms: quality metrics and
  speed, no participants).
Heuristic evaluation appears only under CDA (§6.4.3). The text says "finding an
appropriate set of heuristics is the main challenge for visualization systems", citing
Tory–Möller and Zuk et al.

**Results, with their conditions.**
- Skew: UP 33%, UE 34%, VA 22% of coded evaluations; the text says these "contribute to
  85%" and the process scenarios 15% (§7.1, p. 12). 33 + 34 + 22 = 89, not 85: an
  internal inconsistency in this copy. Treat the shares as rough.
- Tag counts (Table 3, p. 14): "usability/effectiveness" 158 papers (UP and UE),
  "perception and cognition" 62, "algorithm performance" 69, "data analysis" 13,
  "collaboration" 9, "people's workflow" 7, "adoption" 5.
- VDAR "requires fairly well developed and reliable software" and is "typically field
  studies, mostly in the form of case studies" (§6.2, §6.2.3). Insight-based and MILC
  studies are its long-term methods (§6.2.3).
- UP needs many participants, so studies abstract tasks and recruit non-experts; "both
  types of task abstractions may sacrifice realism" (§6.5.3).
- UE asks "is the tool understandable and can it be learned?" (§6.6.2 Q5). The usability
  test's goal is "to perfect the design by spotting major flaws" (§6.6.3); example: 8
  participants for Similan.
- The same method (a timed lab study) can be summative or formative (§4.1); the scenario
  sets the claim, not the method (§7.2.2).

**Limits.** A narrative review of published papers, so it describes what gets published,
not what works. One coding pass per paper by one of three coders; no reliability figure.
The 85%/89% mismatch above. InfoVis-only scope (SciVis excluded). No graph-specific
analysis. The copy read is the submitted version; the published wording may differ.

**Takeaways for Everygraph.**
1. *Label each check by scenario, and let the label limit the claim* (DECISIONS row
   "Usability, accessibility and hardware checks"; m5-06, m7-10, m8-08). Mapping:
   - m5-06 "find a node" and "find what connects two regions" with success and time: the
     question is UP; with agents instead of people it is not UP at all. It is an
     inspection, the predictive/inspection class of Table 1 (Hilbert–Redmiles; Andrews),
     like a cognitive walkthrough.
   - m5-06 "describe its community": a VDAR question (does the map support reasoning about
     data?). Pass/fail on it measures little; VDAR needs case studies or insight counting
     (§6.2.3).
   - Nielsen's ten heuristics: a UE-side inspection. The paper itself says vis-specific
     heuristics are the open problem (§6.4.3); see forsell-2010-heuristics,
     wall-2019-value.
   - m7-10 "first map in under five minutes": UP (time) and UE Q5 (learnability).
   - m8-08 walkthrough of ten user stories: inspection; formative only.
   - Hardware and frame-rate checks: VA. These are the only checks the agent setup
     can fully answer.
   Cost: one column in the DECISIONS row. Test: every published sentence names its
   scenario and its evidence source (people or agents); a reviewer can check this.
2. *The post-0.1 study with people should not only be n ≥ 20 UP.* Everygraph's promise is
   exploration of a community map, which is VDAR. A small VDAR case study (3–5 analysts on
   their own graphs, see shneiderman-2006-mils) answers the question the product poses;
   20 people on locate tasks answer a narrower one. Alternative: do both, UP first only if
   a speed or success claim is wanted for the launch post.

**Safe claims and do-not-claim.**
- Safe: "Visualization evaluation goals fall into seven scenarios (Lam et al. 2012); our
  agent sessions are formative inspections and support no UP, UE or VDAR claim."
- Safe: "Process evaluations (UWP, VDAR, CTV, CDA) are rare in the vis literature (§7.1)."
- Do not claim exact shares ("85%") without noting the paper's own sum mismatch.
- Do not cite it as prescribing a method for a scenario: it says it does not (§7.2.3).

**Citation leads.** Tory–Möller 2005 "Do expert reviews work?" (CG&A); Zuk et al. 2006
heuristics (BELIV); Saraiya et al. 2006 longitudinal insight study (TVCG 12(6)); Seo and
Shneiderman 2006 rank-by-feature case studies; Hilbert–Redmiles on predictive evaluation;
Munzner 2009 nested model; Heer–Bostock 2010 crowdsourcing graphical perception; forward:
Isenberg 2013 (carded), later BELIV reviews.

**Decision proposed.** adopt — as the vocabulary for the DECISIONS row: name the
scenario of each check and limit its claim to that scenario. It costs only a column.
