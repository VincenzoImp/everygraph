---
id: sariyuce-2013-streamingkcore
title: "Streaming Algorithms for k-core Decomposition"
authors: Ahmet Erdem Sarıyüce, Buğra Gedik, Gabriela Jacques-Silva, Kun-Lung Wu, Ümit V. Çatalyürek
year: 2013
venue: PVLDB 6(6) 2013
doi: 10.14778/2536336.2536344
record: crossref:10.14778/2536336.2536344
fulltext: https://www.vldb.org/pvldb/vol6/p433-sariyuce.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2013-sariyuce-streaming-kcore.pdf sha256:cdb8e7886d0ff3f664c7e99131fb7466f774a34ea78441ec51efdc891888354f
code: none
read: partial
read_parts: [abstract, §1, §3 theorems (K changes by at most 1 per inserted or removed edge), §4 subcore and purecore algorithms (Algorithms 3–4)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [liu-2022-batchkcore]
---
**Problem and contract.** Keep the exact core number of every vertex as edges are
inserted and removed, one at a time (including edges leaving a time window).

**How it works.** Inserting or removing one edge changes the core number K of any vertex
by at most 1, and only vertices with K equal to the smaller endpoint's K that are
connected to it through such vertices (the "subcore") can change (§3). Algorithms
traverse the subcore (or a smaller "purecore") and update K exactly (§4, Algorithms 3–4).

**Results, with their conditions.** Speedups up to orders of magnitude over
recomputation, reaching "a million times" on a graph of about 16 million vertices (§1).

**Limits.** One edge at a time, sequential; a batch is a sequence of single updates.

**Takeaways for Everygraph.** *Exact incremental core numbers exist and are exact*: the
core decomposition is a function of the graph, so applying the edges of an append in
any order gives the same result as recomputation. This places core numbers in the
"exactly incremental under appends" group with degrees and WCC (m9-04 "incremental where
cheap"), at the cost of a sequential traversal per edge; for large appends, recompute.
Deterministic by construction.

**Safe claims and do-not-claim.** Safe: "One edge insertion or removal changes any core
number by at most 1, and exact maintenance needs only the subcore (Sarıyüce et al.
2013)." Do not quote "a million times" without its graph and update rate.

**Citation leads.** Order-based core maintenance (Zhang et al. ICDE 2017); parallel
batch core maintenance (IPDPS 2021, pending); PLDS (approximate, `liu-2022-batchkcore`).

**Decision proposed.** adopt as evidence for the "exactly incremental" list.
