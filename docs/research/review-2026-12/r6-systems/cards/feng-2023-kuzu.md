---
id: feng-2023-kuzu
title: "KÙZU Graph Database Management System"
authors: Xiyang Feng, Guodong Jin, Ziyi Chen, Chang Liu, Semih Salihoğlu
year: 2023
venue: CIDR 2023
fulltext: https://www.cidrdb.org/cidr2023/papers/p48-jin.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/kuzu-cidr23.pdf sha256:01dc584f203c4a183431beab17d956ee5fcefabd2b834f0b90e505a4d0c1a1b6
record: CIDR 2023 proceedings PDF (CC BY 4.0); not found in OpenAlex by title on 2026-11-30
read: full
read_parts: [§1-6, Tables 1-3, Figs. 1-6]
retrieved: 2026-11-30
area: r6-systems
cites: [gupta-2021-columnar]
cited_by: [chakraborty-2025-recursive, gross-2025-factorization]
---
**Problem and contract.** The design paper of Kùzu, the system that LadybugDB forked. A
single-node, disk-based, transactional, read-optimized property-graph DBMS with Cypher,
embedded as a library (§2). The paper centres on the query processor: m-n joins must stay
factorized, and scans must stay sequential and skip blocks that do not join (§1).

**How it works.**
- Storage (§2): columnar node properties; edges double-indexed in CSR adjacency indices
  with edge properties in "parallel" CSRs; a hash index on the primary key; a buffer
  manager with 4 KB pages and GClock eviction. One writer, many readers, WAL.
- Factorized vectors (§3.1): intermediate tuples are groups of vectors, each flat (one
  tuple) or unflat (many); the tuples are the Cartesian product of the groups.
- S-Join (§3.3): a hash join that sends a semijoin filter from the build side to the
  probe scan. ASP-Join (§3.4): three pipelines, accumulate the factorized probe side,
  build a semijoin filter from it, build the hash table scanning only the filtered
  nodes, then probe. Multiway ASP-Join (§3.5): the worst-case-optimal join for cycles,
  with the adjacency lists scanned sequentially, hashed by the bound variable, and
  intersected.
- Optimizer (§3.6): dynamic programming on the number of factorized tuples; selectivity
  by "magic constants" except primary keys. Morsel-driven parallelism.

**Results, with their conditions.** 2× E5-2670 (16 cores), 256 GB, 8 threads, 64 GB
buffer managers, best of 3; DuckDB 0.4.0 and Umbra; Neo4j community "not competitive"
and dropped (§4). LDBC SNB SF100 IS queries: Kùzu 1-17 ms, DuckDB up to 5,496 ms
(a bad join order), Umbra up to 189 ms (Table 1). Acyclic microbenchmarks: Kùzu ahead
at low selectivity by more than 10×, behind Umbra and DuckDB at 10-100% selectivity but
within 3.3× (§4.2, Table 2). Cyclic queries on web-BerkStan and LiveJournal: Kùzu
faster than its INLJ variant at all selectivities; Umbra faster at 100% on some
(Table 3).

**Limits.** A vision paper with microbenchmarks; numbers on a 2023 prototype; magic
selectivity constants; no graph-analytics kernels; a buffer manager on every adjacency
read. Kùzu itself was archived in 2025; LadybugDB continues the code.

**Takeaways for Everygraph.**
- It explains the cost seen in `chakraborty-2025-recursive`: every adjacency read goes
  through a page cache. It is the design that our mmap store avoids.
- Factorization and worst-case-optimal joins are what a query engine needs for
  cyclic graph patterns. We do not build a query language (ADR 0021); the m9-03 bridge
  should target an engine that has them (LadybugDB has, DuckDB since 2025 partly; see
  `gross-2025-factorization`). No change.

**Safe claims and do-not-claim.** Safe: "Kùzu reads adjacency through a 4 KB-page buffer
manager with GClock (Feng et al. CIDR 2023, §2)". Do not claim its 2023 numbers for
LadybugDB 0.23.

**Citation leads.** GraphflowDB papers; Gupta, Mhedhbi, Salihoğlu (columnar storage, VLDB 2021,
carded as `gupta-2021-columnar`); Mhedhbi and Salihoğlu (WCO joins).

**Decision proposed.** monitor.
