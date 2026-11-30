---
id: barik-2020-vertexreordering
title: "Vertex Reordering for Real-World Graphs and Applications: An Empirical Evaluation"
authors: Reet Barik, Marco Minutoli, Mahantesh Halappanavar, Nathan R. Tallent, Ananth Kalyanaraman
year: 2020
venue: IISWC 2020 (pp. 240–251)
doi: 10.1109/IISWC50251.2020.00031
record: openalex:W3106919645; crossref:10.1109/IISWC50251.2020.00031
fulltext: none (IEEE closed; OSTI 1755111, report PNNL-SA-154319, says "no digital full text"; not on the WSU or PNNL pages)
local: none
read: inaccessible
read_parts: [abstract from OSTI record 1755111]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, boldi-2004-webgraph]
cited_by: [zhang-2025-frontorder]
---
**Problem and contract.** Up to 11 orders, 34 real graphs, judged on linear-arrangement gap
measures and on two parallel applications: community detection (Grappolo, Louvain) and
influence maximization (OSTI abstract).

**How it works.** Not read.

**Results, with their conditions.** Not read. A citing paper (FuseIM, arXiv 2311.10201)
reports, from its own use of Barik's heuristics, that the clustering-based order (Grappolo)
was best for its traversals (search snippet; not checked).

**Limits.** Nothing checked at the primary source.

**Takeaways for Everygraph.** Its gap-measure tables would test m1-09's claim that log-gap
cost ranks orders for size, and its Louvain numbers relate to #146 (Leiden on reordered
graphs). Decision blocked: none directly; m1-09 measured both on our graphs.

**Safe claims and do-not-claim.** Citable only as the existence of an
empirical study of up to 11 orders on 34 graphs with Louvain and influence maximization
(OSTI abstract). Do not claim: any ranking of orders, any number, or that it supports or
contradicts m1-09; nothing was read at the primary source.

**Citation leads.** FuseIM (ICS 2024,
10.1145/3650200.3656621) uses its orders; Grappolo (clustering order). Full text: retry
the IEEE copy through the owner.

**Decision proposed.** monitor (low priority).
