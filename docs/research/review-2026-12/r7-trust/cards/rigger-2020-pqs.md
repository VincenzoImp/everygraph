---
id: rigger-2020-pqs
title: Testing Database Engines via Pivoted Query Synthesis
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: OSDI 2020
arxiv: 2001.04174
record: s2:26ca95a72994fdba1c1855eb6b699f98c992b5f4 (DBLP conf/osdi/RiggerS20; arXiv 2001.04174)
fulltext: https://www.usenix.org/system/files/osdi20-rigger.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-pqs.pdf sha256:c9fb56b3d545c929c129802fd0e7e0070a31f7d908e0ba5371693d133601b8be
read: abstract
read_parts: [abstract, §1 first page]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [rigger-2020-norec, rigger-2020-tlp]
---
**Problem and contract.** Pick a random "pivot" row; synthesize a query whose predicate is
true for that row (by evaluating the expression in the tester); the DBMS must return the
row. 121 unique bugs in SQLite, MySQL and PostgreSQL, 96 fixed or verified (abstract).

**Takeaways for Everygraph.** The pivot idea maps to point queries and traversal (m7):
pick a node, build a query that must contain it (its neighbours within k hops, a path
known to exist), check membership. It needs a tester-side evaluator, which is the cost
NoREC and TLP avoid (NoREC § 4.4). Lower priority than graph cutting and TLP for views.

**Safe claims and do-not-claim.** Safe: "a containment oracle found many logic bugs."
Do not claim more than one-row containment is checked.

**Citation leads.** NoREC, TLP.

**Decision proposed.** defer — only for the query layer (m7), after TLP-style view tests.
