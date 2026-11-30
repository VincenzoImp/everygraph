---
id: zimmerle-2024-uax
title: "UAX: Measuring the Usability of TypeScript APIs"
authors: Carlos Zimmerle, Kiev Gama
year: 2024
venue: SBES 2024 (Brazilian Symposium on Software Engineering)
doi: 10.5753/sbes.2024.3658
fulltext: https://sol.sbc.org.br/index.php/sbes/article/download/30429/30235
local: /home/tux/graphlab/papers/r12-interfaces/2024-uax-typescript.pdf sha256:add22776e176ca17c8aa01190e690caad9ccb9e83ade1f9e921fc8aaf21b4f06
read: full
read_parts: [all sections, Tables 1-2, Fig. 1-4]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 263); DOI 10.5753/sbes.2024.3658
cites: [myers-2016-apiusability, robillard-2009-hardtolearn]
cited_by: []
---
**Problem and contract.** Structural API usability metrics exist (Rama and Kak; Scheller
and Kühn) but their tools are unavailable. UAX implements six of Rama and Kak's eight
metrics for TypeScript (overload return types, confusing names, grouping of similar
functions, parameter-order consistency, parameter-list complexity with a threshold of
four, documentation length with a threshold of 50 words) and a dashboard.

**Results, with their conditions.** Applied to three reactive-programming libraries:
RxJS 0.87, Bacon.js 0.81, xstream 0.73; the ranking follows GitHub stars. No user study,
no validation of the metrics against task performance; n = 3 libraries.

**Limits.** The metrics are formalized "common beliefs"; thresholds are borrowed; the
correlation with stars rests on three points.

**Takeaways for Everygraph.**
- This is the anti-echo-chamber check on T12's alternative: an automated usability score
  in CI. The metrics it computes are either already enforced by review rules
  (parameter-order consistency, short parameter lists, one return type per call:
  api-sketch § 3) or are proxies (word counts of docs). None is validated against users.
  Decision: do not add a usability metric to CI; keep the API *diff* (T11) and the
  heuristic review (T12). This settles missing.md #5 (Scheller and Kühn) as low priority.

**Safe claims and do-not-claim.** Safe: "public tools for structural API usability metrics
exist for TypeScript (UAX), unvalidated against users". Do not claim the scores measure
usability.

**Citation leads.** Rama and Kak 2015 (the metric definitions); Venigalla and
Chimalakonda 2021 (game engines).

**Decision proposed.** reject (automated usability metric in CI).
