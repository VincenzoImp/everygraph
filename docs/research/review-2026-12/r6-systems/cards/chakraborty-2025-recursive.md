---
id: chakraborty-2025-recursive
title: Robust Recursive Query Parallelism in Graph Database Management Systems
authors: Anurag Chakraborty, Semih Salihoğlu
year: 2025
venue: PVLDB 18(11), 2025
doi: 10.14778/3749646.3749706
arxiv: 2508.19379
fulltext: https://arxiv.org/abs/2508.19379
record: arXiv:2508.19379
read: abstract
read_parts: [abstract and search summary]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [ladybugdb-2026]
---
Iterative frontier extensions (IFE) in Kùzu, parallelized by morsel dispatching
policies: source morsels, frontier morsels, and a hybrid (nTkS) that runs several IFEs at
once when one frontier gets sparse; 11.5-15.5× against 5.2× for frontier-only on LDBC.
This is the framework under LadybugDB's native kernels and its batch path queries.
Relevant to our batch-of-pairs API (#91) and MS-BFS (#49). Abstract only; queue: pending
full read (r2 or r12 may own it).

**Safe claims and do-not-claim.** Safe: "Kùzu's hybrid morsel policy keeps threads busy
when one frontier is sparse (abstract)". Do not claim the speed-ups without the table.

**Citation leads.** MS-BFS (Then et al. VLDB 2015); Kùzu CIDR 2023.

**Decision proposed.** monitor.
