---
id: gupta-2021-columnar
title: "Columnar Storage and List-based Processing for Graph Database Management Systems"
authors: Pranjal Gupta, Amine Mhedhbi, Semih Salihoğlu
year: 2021
venue: PVLDB 14(11)
arxiv: 2103.02284
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2103.02284.pdf sha256:75e5e9d316a4a7c5b1150a9291a57dd32382a78c2296bdb543664bae9c0be883
record: arXiv:2103.02284
read: partial
read_parts: [§ 8.1-8.2, Tables 2-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** GraphflowDB (Kùzu's predecessor): columnar storage of adjacency and properties for read-heavy graph queries.

**Results.** 2× E5-2670, one core, JVM. Leading-zero suppression of adjacency ids cuts forward lists 1.81× and backward lists 1.90× (2.96× and 2.74× overall on LDBC100, Table 2a). Edge properties stored in adjacency order make forward 1-hop and 2-hop queries 1.9-4.7× faster; backward plans gain nothing (Table 3; LDBC100, WIKI, FLICKR).

**Takeaways.** Pair columns read by entry offset in list order (already planned in m7-01) have published evidence for forward hops; a backward list gets no locality, so the reverse direction needs its own column order or accepts the cost.

**Safe claims and do-not-claim.** Safe: "properties in adjacency order sped forward 1- and 2-hop queries 1.9-4.7× in GraphflowDB (Table 3)". Do not extend it to backward traversals.

**Citation leads.** Kùzu CIDR 2023.

**Decision proposed.** adopt as evidence for m7-01's pair columns (no change).
