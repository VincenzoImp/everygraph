---
id: versari-2020-zuckerli
title: "Zuckerli: A New Compressed Representation for Graphs"
authors: Luca Versari, Iulia-Maria Comşa, Alessio Conte, Roberto Grossi
year: 2020
venue: IEEE Access
arxiv: 2009.01353
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2009.01353.pdf sha256:a1feedf0135f0eb7b17ff46906b9fb0d694d2bf20fea83afd8c13a077b70c81f
record: arXiv:2009.01353
read: partial
read_parts: [§ 4.5, Tables 7 and 9]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** BFS and DFS, mean µs per adjacency-list access (Table 9), raw / Zuckerli / WebGraph-Java: tw-2010 0.27 / 2.74 / 4.61; uk-2007-02 0.11 / 1.42 / 1.62; range 0.04-0.28 / 0.92-3.44 / 0.94-5.70. Machine not stated. WebGraph iterates lazily; Zuckerli decodes whole lists.

**Takeaways.** Dense codecs cost 10-20× raw per random list; our 2.1-2.5× (exploratory, ADR 0004) is small by that standard. Density bought with point-query latency is a bad trade for m7.

**Safe claims and do-not-claim.** Safe: "Zuckerli's random list access was 10-20× slower than raw in its own Table 9". Do not quote absolute times: machine unknown.

**Citation leads.** Cologni-Vigna 2026.

**Decision proposed.** monitor.
