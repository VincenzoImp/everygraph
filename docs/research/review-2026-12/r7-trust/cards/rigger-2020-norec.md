---
id: rigger-2020-norec
title: Detecting Optimization Bugs in Database Engines via Non-Optimizing Reference Engine Construction
authors: Manuel Rigger, Zhendong Su
year: 2020
venue: ESEC/FSE 2020
doi: 10.1145/3368089.3409710
arxiv: 2007.08292
record: arxiv:2007.08292
fulltext: https://arxiv.org/pdf/2007.08292
local: /home/tux/graphlab/papers/r7-trust/2020-rigger-norec.pdf sha256:d8ab4346ac1dad11371f98232ecf8d3639991e6d3a28d932043a1a7a345a4f2a
read: partial
read_parts: [abstract, §1, §3 (approach), §4.4 (comparison to PQS)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-pqs]
cited_by: [rigger-2020-tlp, ba-2024-cert]
---
**Problem and contract.** Optimization bugs: the optimizer changes a query's result. NoREC
rewrites an optimizable query (`SELECT … WHERE p`) into one the DBMS cannot optimize
(`SELECT p FROM …`, then count TRUE values), so the DBMS itself becomes the non-optimizing
reference. The two row counts must agree.

**How it works.** One rewrite rule; the oracle is under 200 lines (§ 4.4), against PQS's
"more than 200 LOC" for one comparison operator alone.

**Results, with their conditions.** 159 previously unknown bugs in PostgreSQL, MariaDB,
SQLite and CockroachDB, 141 fixed; 51 optimization bugs, the rest errors and crashes
(abstract). By manual comparison, NoREC could have found 52.7% of the bugs PQS found
(§ 4.4; reported as stated, not rechecked case by case).

**Limits.** Only predicates in WHERE; bugs that hit both forms pass.

**Takeaways for Everygraph.** The idea "the system against itself with the optimization
switched off" is what our determinism grid already does for physical choices: the
planner's regimes, the four edge-map sources, mask vs materialized views
(`crates/everygraph-determinism`, `views.rs`). Status: **level**. One gap: a forced
"naive" path for each kernel (no frontier switching, no direction optimization, no
pruning) compared against the optimized one; where a kernel has a work-avoidance path
(r1-ooc's pruning proposals), the forced naive path is the cheapest oracle for it.
Cost: a `Force` flag already exists in the planner (`planner/mod.rs` `Force`); test code
only.

**Safe claims and do-not-claim.** Safe: "rewriting a query so the optimizer cannot act
gives a cheap reference." Do not claim it finds logic bugs outside the optimizer.

**Citation leads.** TLP, PQS, CERT; "differential testing" (McKeeman 1998).

**Decision proposed.** adopt — require every work-avoidance or pruning path to have a
forced non-pruned twin in the determinism grid.
