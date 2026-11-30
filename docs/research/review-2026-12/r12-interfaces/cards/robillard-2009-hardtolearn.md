---
id: robillard-2009-hardtolearn
title: "What Makes APIs Hard to Learn? Answers from Developers"
authors: Martin P. Robillard
year: 2009
venue: IEEE Software 26(6), 27-34
doi: 10.1109/MS.2009.193
fulltext: https://www.cs.mcgill.ca/~martin/papers/software2009a.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2009-robillard-hardtolearn.pdf sha256:f2206f981e11caa55442dbdce89b118138924a192d69290dc62e1ee34666b3a6
read: full
read_parts: [all sections, Table 1, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (the query returned doi:10.1109/MS.2009.116 for the 2011 reprint; DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** What obstacles do professional developers meet when they learn
an API? Survey of 1,000 randomly sampled Microsoft developers (83 replied, 80 usable,
54 distinct APIs), then interviews.

**How it works.** Open questions, coded into categories (Table 1): resources, structure,
background, technical environment, process.

**Results, with their conditions.** 78% learn by reading documentation, 55% by code
examples, 34% by experimenting (respondents). Resources topped the obstacles: 50 of 74
respondents named at least one resource obstacle. Documentation must include good
examples, be complete, support many use cases, be in the desired format, and explain
the high-level design and its rationale. Examples hinder when their tacit purpose does
not match the reader's goal.

**Limits.** One company, 8% response, self-report, 2009.

**Takeaways for Everygraph.**
- Design intent belongs in user documentation: why the API refuses instead of degrading,
  why graphs are immutable, why results are cached in the file, why `reveal=` has no
  default. Today these reasons live in ADRs and `design/DECISIONS.md`, not in the user
  docs. Where: m8-02 docs site ("concepts" pages); m7-10 tutorials. Cost: writing.
- The ten user stories already serve as task-aligned examples; Robillard's mismatch
  warning argues for keeping each example tied to a stated goal.

**Safe claims and do-not-claim.** Safe: "in a Microsoft survey, documentation and
examples were the most cited obstacles to learning an API". Do not generalize the
percentages beyond that sample.

**Citation leads.** Robillard and DeLine 2011 (EMSE, follow-up field study); Uddin and
Robillard 2015 (documentation problems).

**Decision proposed.** adopt (concept pages that state design intent, in m8-02).
