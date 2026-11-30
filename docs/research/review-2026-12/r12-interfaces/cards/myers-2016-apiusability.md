---
id: myers-2016-apiusability
title: "Improving API Usability"
authors: Brad A. Myers, Jeffrey Stylos
year: 2016
venue: Communications of the ACM 59(6), 62-69
doi: 10.1145/2896587
fulltext: http://www.cs.cmu.edu/~natprog/papers/p62-myers-CACM-API_Usability.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-myers-apiusability.pdf sha256:75dcf48b26b211903d5df4a3bc25e546aaa64d2b10563c02753da3cc733b8c8e
read: full
read_parts: [all sections, Fig. 1-2, code sections 1-2]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2896587
cites: [stylos-2008-placement, ellis-2007-factory, stylos-2007-constructors]
cited_by: []
---
**Problem and contract.** A review of API usability: what goes wrong, which design rules
have evidence, and which methods evaluate an API.

**How it works.** Quality attributes split into usability (learnability, productivity,
error prevention, simplicity, consistency, match with mental models) and power
(expressiveness, extensibility, evolvability, performance, robustness) (Fig. 1). Design
methods: "natural programming" elicitation (users write the API they expect on a blank
page). Evaluation: Nielsen's ten heuristics mapped to APIs, cognitive dimensions,
automated metrics (API Concepts Framework), think-aloud studies, A/B studies.
Mitigations when the API cannot change: documentation cross-references (Jadeite),
completion-menu entries for methods that live elsewhere (Calcite).

**Results, with their conditions.** Cited, not new: methods on the expected class 2.4-11.2×
faster (Stylos 2008); factories slower than constructors (Ellis 2007); professionals
prefer create-set-call to required constructor parameters (Stylos 2007); heuristic
evaluation by experts and lab observation of developers found "mostly independent sets
of problems" (Grill et al. 2012); no correlation between API size and usability when names
and organization are good (their own study).

**Limits.** A review by the main authors of the cited studies; Java and C# focus.

**Takeaways for Everygraph.**
- The pre-launch review of m8-08 uses agent-driven cognitive walkthroughs only. Grill's
  finding says two methods find different problems: add a heuristic evaluation of the
  public API (the ten heuristics, mapped as here) beside the walkthroughs. Where: m8-08.
  Cost: one agent-run checklist. Test: count overlapping findings between the two.
- "User control and freedom: abort or reset operations" and "visibility of system status"
  map to Everygraph's progress, stop and plan contract (ux-contract § 3-5): these are
  usability features with a basis, not decoration.
- Long runs of same-typed positional parameters are error-prone; the api-sketch's rule of
  at most two positional subjects (§ 2.1) and keyword-only parameters follows the advice.
- Natural-programming elicitation is cheap with agents (an agent writes the API it
  expects for each story before seeing ours); a formative check, not a usability claim.

**Safe claims and do-not-claim.** Safe: "heuristic evaluation and user observation find
largely different API problems (Grill et al. 2012, as reported by Myers and Stylos 2016)".
Do not present agent elicitation as a study with people.

**Citation leads.** Grill, Polacek and Tscheligi 2012 (HCSE); Clarke 2004 (cognitive
dimensions of APIs); Scheller and Kühn 2015 (API Concepts Framework); Robillard and DeLine
2011; Fahl et al. 2012.

**Decision proposed.** adopt (add a heuristic evaluation to m8-08).
