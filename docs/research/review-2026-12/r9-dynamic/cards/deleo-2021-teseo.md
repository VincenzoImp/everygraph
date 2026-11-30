---
id: deleo-2021-teseo
title: "Teseo and the Analysis of Structural Dynamic Graphs"
authors: Dean De Leo, Peter Boncz
year: 2021
venue: PVLDB 14(6) 2021, pp. 1053–1066
doi: 10.14778/3447689.3447708
record: crossref:10.14778/3447689.3447708
fulltext: https://www.vldb.org/pvldb/vol14/p1053-leo.pdf
local: /home/tux/graphlab/papers/dynamic/2021-deleo-teseo.pdf sha256:2e73c812413df8a83b368d236f31a41eac667fb8a180a2cbc2595fcb20a661da
code: https://github.com/cwida/teseo [GPL-3.0, checked through the GitHub API]; GFE driver https://github.com/cwida/gfe_driver (not cloned)
read: partial
read_parts: [abstract, §1, design overview (sparse arrays in a fat tree, no vertex table)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [su-2025-revisiting, fuchs-2022-sortledton]
---
**Problem and contract.** Transactional storage and analysis of dynamic structural graphs
in main memory.

**How it works.** Edges are stored as (source, destination) keys in sparse arrays —
large arrays with gaps — inside a fat tree; there is no vertex table as primary index.
The authors argue that a vertex table "implies several constraints, often neglected"
on generality and robustness, such as dense ids (abstract).

**Results, with their conditions.** Comparable or better update throughput and scan
latency than other dynamic systems (abstract). Su et al.: 13.19 s vs CSR 4.66 s on lj
PageRank single-threaded (Table 5).

**Limits.** In memory; analytics gap to CSR (third-party measurement).

**Takeaways for Everygraph.** Teseo avoids a dense vertex table because external ids are
sparse and arbitrary. Everygraph keeps dense ids and pays for a dictionary, which is
what lets results and maps be arrays indexed by node; with appends the dictionary grows
by layers (ADR 0028 S5). Teseo's argument does not apply to an analytics engine, but it
names the constraint that matters: dense ids must never be reused or reassigned.

**Safe claims and do-not-claim.** Safe: "Teseo has no vertex table; edges are keyed by
(source, destination) in a fat tree of sparse arrays." No own numbers quoted.

**Citation leads.** GFE driver; Sortledton; Su et al.

**Decision proposed.** reject as a store.
