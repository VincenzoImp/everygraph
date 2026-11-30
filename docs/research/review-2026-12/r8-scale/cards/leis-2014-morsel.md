---
id: leis-2014-morsel
title: "Morsel-driven parallelism: A NUMA-aware query evaluation framework for the many-core age"
authors: Viktor Leis, Peter Boncz, Alfons Kemper, Thomas Neumann
year: 2014
venue: SIGMOD 2014, pp. 743–754
doi: 10.1145/2588555.2610507
record: crossref:10.1145/2588555.2610507
fulltext: https://db.in.tum.de/~leis/papers/morsels.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2014-leis-morsel.pdf sha256:4da8cc834cfa37165feaf8e1b68971790fd5389ecd8bb80f140062e96c8bbf52
read: partial
read_parts: [abstract, §1–3 (morsels, dispatcher, NUMA-local storage areas), §5 results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Parallel query execution on many cores and NUMA: load balance and
data locality without a fixed degree of parallelism in the plan.

**How it works.** Input is cut into morsels (about 100,000 tuples); worker threads pull
morsels, preferring NUMA-local ones, and run whole pipelines on them; outputs go to
NUMA-local storage areas; the degree of parallelism can change during the query.

**Results.** TPC-H and SSB: average speedup over 30 on 32 cores (abstract).

**Takeaways for Everygraph.** Our edge-map drivers already cut work into node blocks; the
morsel lesson for m9-13 is to make block ownership NUMA-aware (prefer blocks whose state
lives on the worker's socket, steal remote ones last) and to let the thread count change
between driver calls (engine.txt Q-adaptation item 1 says this is easy under D14). Because
our results do not depend on the schedule, NUMA-aware scheduling is free of correctness
risk.

**Safe claims and do-not-claim.** Safe: the morsel design and its reported speedup on
TPC-H/SSB. Do not claim a graph-kernel gain.

**Citation leads.** Umbra, DuckDB's morsel scheduler (r11-architecture).

**Decision proposed.** adopt (as the scheduling model for NUMA in m9-13).
