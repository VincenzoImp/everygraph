---
id: deutsch-2022-gpml
title: "Graph Pattern Matching in GQL and SQL/PGQ"
authors: Alin Deutsch, Nadime Francis, Alastair Green, Keith Hare, Bei Li, Leonid Libkin, and others
year: 2022
venue: SIGMOD 2022
arxiv: 2112.06217
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2112.06217.pdf sha256:7858f7f6ed28f63f872f3b9b0aa59921553b2d99d9048269ac3b3cefab8055f2
record: arXiv:2112.06217
read: partial
read_parts: [§ 5.1-5.2, Figs. 7-8]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Every unbounded quantifier must sit under a restrictor (TRAIL, ACYCLIC, SIMPLE; applied during matching) or a selector (applied after). Fig. 8: ANY SHORTEST, ANY, ANY k and SHORTEST k are nondeterministic by definition; ALL SHORTEST and SHORTEST k GROUP are deterministic.

**Takeaways.** A read-only subset that keeps D14 needs: node and edge patterns with label and property filters, bounded quantifiers, WALK or TRAIL, ALL SHORTEST, and ANY SHORTEST only with a documented tie rule (m7-02's). Inference for m9-03.

**Safe claims and do-not-claim.** Safe: "GQL defines ANY SHORTEST as nondeterministic (Fig. 8)".

**Citation leads.** Francis et al., GPC (PODS 2023, arXiv 2210.16580); the LDBC GQL digest.

**Decision proposed.** adopt as the frame for m9-03's "what the language does not promise".
