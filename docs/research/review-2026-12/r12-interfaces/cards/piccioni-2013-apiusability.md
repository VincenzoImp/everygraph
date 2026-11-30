---
id: piccioni-2013-apiusability
title: "An Empirical Study of API Usability"
authors: Marco Piccioni, Carlo A. Furia, Bertrand Meyer
year: 2013
venue: ESEM 2013
doi: 10.1109/ESEM.2013.14
fulltext: https://bugcounting.net/pubs/esem13.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2013-piccioni-apiusability.pdf sha256:e5c3c6dbf9fd61b30d059ab6741f462594067adc5b637b9711a84a25d9799e24
read: partial
read_parts: [abstract, §I, §II research questions, §III method (cognitive-dimensions interview and usability tokens), §VI summary of findings (A-C)]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (top candidate, linked to 14 seeds); DOI https://doi.org/10.1109/esem.2013.14
cites: [stylos-2007-constructors]
cited_by: []
---
**Problem and contract.** A study design for API usability that combines Clarke's
cognitive-dimensions interview with "usability tokens" tallied from screen recordings,
applied to a persistence library (Eiffel); 25 programmers (students, researchers,
professionals).

**Results, with their conditions.** Finding good, unambiguous names is hard because
programmers bring different terminologies; discovering relations between types costs
effort, so simple designs help, especially novices; all major usability flaws traced back
to documentation (signatures, comments, contracts); flexibility helps experts and
confuses novices; the one confusing argumentless constructor was confusing because its
documentation did not state the default behaviour. Contrary to Stylos and Clarke 2007,
constructors with arguments caused no particular difficulty here (§VI).

**Limits.** One library, one language, 25 participants; tokens coded by the authors.

**Takeaways for Everygraph.**
- Independent of the CMU group, it confirms naming and documentation as the main levers
  (with `horvath-2019-longtail`, `robillard-2009-hardtolearn`), and that the effect of
  required parameters is not settled (`stylos-2007-constructors`). Keep `reveal=` required.
- "Document every default": Everygraph's defaults that depend on the machine (`memory`
  half of free RAM, `threads` physical cores) and the † placeholders are documented in
  api-sketch § 2.4; the docstrings and the printed plan (the `budget` line says where the
  value came from) carry them. Keep the plan's "default:" wording.
- The method (cognitive-dimensions questions plus observed tokens) is a ready protocol for
  the agent-driven sessions of m8-08; r10 owns the evaluation-method question.

**Safe claims and do-not-claim.** Safe: "in a 25-programmer study, every major API
usability flaw traced to documentation". Do not generalize beyond one Eiffel library.

**Citation leads.** Clarke's questionnaire; Scheller and Kühn 2013/2015 (structural
measures); Zibran et al. 2011 (WCRE).

**Decision proposed.** adopt (supporting evidence for docs and defaults).
