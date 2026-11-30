---
id: rigger-2020-tlp
title: Finding Bugs in Database Systems via Query Partitioning
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: OOPSLA 2020 (PACMPL 4, OOPSLA)
doi: 10.1145/3428279
record: crossref:10.1145/3428279
fulltext: https://www.manuelrigger.at/preprints/TLP.pdf (authors' preprint)
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-tlp.pdf sha256:f2451448da602b43a06e9d14ba7be5e30c01710ddba592fcd6c4349e5f2987c3
read: partial
read_parts: [abstract, §1, §3 (Table 1, the oracles), §5 (Tables 2–4)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-pqs, rigger-2020-norec]
cited_by: [mang-2025-graph-cutting, ba-2024-cert]
---
**Problem and contract.** Logic bugs: a query returns a wrong result set without crashing.
No reference engine is needed. Query Partitioning derives n queries whose results,
composed by a fixed operator, must equal the original result. Ternary Logic Partitioning
(TLP) splits on a predicate p: rows where p, NOT p, and p IS NULL hold; their union (or the
aggregate of the parts) must equal the unfiltered query.

**How it works.** SQLancer generates a database and a random query Q; for a random p it
issues Q with `WHERE p`, `WHERE NOT p`, `WHERE p IS NULL` and composes with UNION ALL, or
recombines aggregates (SUM of SUMs, MIN of MINs; Table 1). Different oracles test WHERE,
GROUP BY, HAVING, DISTINCT and aggregates.

**Results, with their conditions.** 175 previously unknown bugs in six DBMSs (SQLite,
MySQL, CockroachDB, TiDB, DuckDB, H2), 125 fixed; 77 logic bugs, the rest errors and crashes
(abstract, Table 3). By oracle: 60 bugs with WHERE, 10 aggregate, 3 HAVING (Table 4, the
rest by others). Campaign by the authors over months; bugs counted by developer response.

**Limits.** Composition must be exact; floating aggregates (AVG, SUM of doubles) need
care, and the authors restrict them. Partitioning misses bugs common to all partitions.

**Takeaways for Everygraph.**
1. The view layer (`everygraph-query`, ADR 0010) has an exact TLP analogue: for a node or
   edge predicate p, view(p) and view(NOT p) partition the parent's edges; per-node
   degrees add, edge counts add, and for kernels that sum over edges (degree, weighted
   degree, triangle count of an edge partition is not additive — use only additive ones)
   results compose. It needs no reference. Where: `crates/everygraph-query/tests/`, beside
   the model tests. Cost: tens of lines with the existing view generators. Test: seed a bug
   in the predicate evaluator (off-by-one on a range bound) and see that the relation
   catches it.
2. For graph kernels the partition idea is graph cutting (mang-2025-graph-cutting), from the
   same group; prefer it there.

**Safe claims and do-not-claim.** Safe: "partitioning oracles found many logic bugs in
mature DBMSs without a reference implementation." Do not claim they find bugs present in
every partition, or that bug counts compare across tools.

**Citation leads.** NoREC, PQS, GSlicer (graph cutting), "Testing database engines via
query plan guidance" (Ba & Rigger ICSE 2023), DuckDB's own sqllogictest suite.

**Decision proposed.** adopt (for views) — exact, cheap, no reference needed.
