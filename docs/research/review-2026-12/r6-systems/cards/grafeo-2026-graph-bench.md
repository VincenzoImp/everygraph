---
id: grafeo-2026-graph-bench
title: graph-bench, a head-to-head comparison of embedded graph databases (GrafeoDB)
authors: GrafeoDB contributors
year: 2026
venue: software and results page
code: https://github.com/GrafeoDB/graph-bench (not cloned; commit not recorded)
fulltext: https://github.com/GrafeoDB/graph-bench (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool; results/local/results.json and docs/results.md not read]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** Ten embedded databases (Grafeo 0.6.3, DuckDB 2.0.0 + DuckPGQ,
LadybugDB 0.22.3, NeuG 0.3.1, Oxigraph, TuringDB, ArcadeDB 26.10.2, FalkorDB 0.11,
HelixDB, Neo4j Community 2026.10.1), each in its own process, single-threaded, on the
same synthetic LDBC SNB-shaped data at reduced scale; answers checked before timing.
Algorithms: BFS, WCC, PageRank (CDLP, LCC, SSSP, Louvain, betweenness planned).

**Results, with their conditions.** Medium scale (counts not given); CI column on AWS
aarch64 16 cores, local column on a Ryzen 7 7800X3D under WSL2, never ranked against each
other. LadybugDB 0.22.3: WCC "failed", PageRank "failed"; NeuG PageRank "too slow";
Grafeo BFS 29.0 ms, WCC 92.3 ms, PageRank 83.8 ms.

**Limits.** Maintained by the vendor of one compared system (Grafeo); single-threaded;
small graphs; I did not read the results files.

**Takeaways.** A fourth independent harness where LadybugDB's algorithms did not run
(0.22.3). Its "answers checked before timing" rule is the one m3-26 already applies.

**Safe claims and do-not-claim.** Safe: "in graph-bench, LadybugDB 0.22.3 failed WCC and
PageRank (README table)". Do not claim Grafeo is fastest: its own harness, one thread.

**Citation leads.** docs/results.md; Grafeo's GraphStore trait (m9-03 spike B).

**Decision proposed.** monitor.
