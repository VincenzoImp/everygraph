---
id: eremeev-2026-pg19
title: "PostgreSQL 19 Matched Graph Patterns without a Graph Engine"
authors: Eremeev, Khramkov, Teplov (T-Technologies)
year: 2026
venue: LDBC (Graph Data Council) blog, 2026-09-22
fulltext: https://ldbcouncil.org/post/postgres-19-graph-pattern-matching/
record: none
read: secondary
read_parts: [subagent: fetched summary of ldbcouncil.org/post/postgres-19-graph-pattern-matching/; postgresql.org/docs/release/19.0/ (no GRAPH_TABLE)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** LSQB, 9 queries, PG19 betas 1-3, default settings, 10-minute timeout: GRAPH_TABLE rewritten into relational subqueries; the cyclic queries Q3, Q6, Q9 timed out in all 18 configurations; hand-written joins 1.25-2.90× faster except Q1; no quantifiers. PostgreSQL 19.0 (2026-11-19) release notes have no GRAPH_TABLE.

**Takeaways.** A PGQ front end over a relational planner without WCO or factorized joins fails on cyclic patterns: a reason the m9-03 bridge should target an engine with WCO joins.

**Safe claims and do-not-claim.** Safe: "PostgreSQL 19.0's release notes do not mention GRAPH_TABLE". Do not claim the revert details: blogs only.

**Citation leads.** LSQB.

**Decision proposed.** monitor.
