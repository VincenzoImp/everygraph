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
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2508.19379.pdf sha256:48f9a92e931006ca98f6008778b36f91c938da70a0a6b04342ed06ef97252d71
read: partial
read_parts: [subagent: § 4.3, § 5.1-5.3, Tables 2-4]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [ladybugdb-2026]
---
Iterative frontier extensions (IFE) in Kùzu, parallelized by morsel dispatching
policies: source morsels, frontier morsels, and a hybrid (nTkS) that runs several IFEs at
once when one frontier gets sparse; 11.5-15.5× against 5.2× for frontier-only on LDBC.
This is the framework under LadybugDB's native kernels and its batch path queries.
Relevant to our batch-of-pairs API (#91) and MS-BFS (#49).

Read by a subagent: 2× Xeon E5-2670 (16 cores, 32 threads), 512 GB, warm, mean of 3. Single
source to all destinations on LiveJournal (4.85 M nodes, 69 M edges), Table 3a, ms at 1 /
8 / 32 threads: Kùzu-nTkS 1975 / 440 / 296; Ligra 1411 / 190 / 140; DuckDB with the IFE
pipeline only 518 / 123 / 71. The authors found DuckPGQ's MS-BFS "very slow and also not
parallel" and replaced it (§ 4.3); DuckPGQ's per-query CSR build dominates its
end-to-end time (§ 5.2); Ligra beats Kùzu mainly because it reads lists directly, not
through a buffer manager (§ 5.2).

**Safe claims and do-not-claim.** Safe: "Kùzu's hybrid morsel policy keeps threads busy
when one frontier is sparse (abstract)". Safe: "in Kùzu, a buffer manager on the read path cost about 2× against Ligra's direct lists on LiveJournal paths (Table 3a, § 5.2)".

**Citation leads.** MS-BFS (Then et al. VLDB 2015); Kùzu CIDR 2023.

**Decision proposed.** monitor.
