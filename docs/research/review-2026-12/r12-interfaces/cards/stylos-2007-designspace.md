---
id: stylos-2007-designspace
title: "Mapping the Space of API Design Decisions"
authors: Jeffrey Stylos, Brad Myers
year: 2007
venue: VL/HCC 2007
doi: 10.1109/VLHCC.2007.44
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2007APIDesignDecisions.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-stylos-designspace.pdf sha256:d4d7db572194455ef65019c4668be614e29e3769ddacb6259fca7f6b4848baf4
read: partial
read_parts: [abstract, §1-2 terminology, §6 the space of design decisions (Fig. 1, 3)]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (linked to 9 seeds); DOI https://doi.org/10.1109/vlhcc.2007.44
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** A map of the decisions an API designer makes (architecture,
class and method level, naming, parameters, errors, documentation, tools) and the quality
attributes each affects: performance, power (expressiveness, extensibility,
evolvability) and usability (learnability, productivity, error prevention).

**Results, with their conditions.** A taxonomy built from expert guideline books and
language constructs; no measurements.

**Limits.** Java and C# focus; a framing paper.

**Takeaways for Everygraph.** The api-sketch already records each decision with its
reason (§ 9, DECISIONS.md), which is what the map recommends making explicit. The
quality-attribute split (performance, power, usability) is a useful column for the
pre-launch heuristic review (T12). No change.

**Safe claims and do-not-claim.** Safe: "API design decisions trade performance, power
and usability (Stylos and Myers 2007)". Nothing more.

**Citation leads.** Bloch 2006; Henning 2007 (API: Design Matters, ACM Queue).

**Decision proposed.** monitor.
