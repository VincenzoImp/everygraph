---
id: haritsa-2020-rqp
title: Robust Query Processing: Mission Possible
authors: Jayant R. Haritsa
year: 2020
venue: PVLDB 13(12), pp. 3425–3428 (tutorial)
doi: 10.14778/3415478.3415561
record: Semantic Scholar 61f92a36a8ad8f176a380d6540f77cb5598134d4
fulltext: https://www.vldb.org/pvldb/vol13/p3425-haritsa.pdf
local: /home/tux/graphlab/papers/r11-architecture/2020-haritsa-robust-qp-tutorial.pdf sha256:e9e2f72d9ebcebb595e2fb04f1937543a65869c91e7c1ccc35de683f390fee5f
read: full
read_parts: [whole tutorial abstract]
cites: [dutt-2014-bouquets]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. Robustness has competing meanings: "graceful degradation, as opposed to
performance cliffs", worst-case bounds, or theoretical guarantees. Robust operators
(SmoothScan morphs from index access to scan as selectivity grows), robust plans,
robust execution (bouquets, SpillBound). Example: TPC-DS Q19 on PostgreSQL is over 10^6
times slower than an oracle in the worst case. **For Everygraph:** two metrics for the
planner's tests: budget sub-optimality, T(plan(B), B) ÷ min over plans of T(p, B); and the
cliff ratio, T(B − 1 GiB) ÷ T(B). SmoothScan is the operator-level analogue of a resident
fraction: one operator whose behaviour morphs continuously. **Decision proposed.** adopt
both metrics as benchmark gates (E1, E2).
