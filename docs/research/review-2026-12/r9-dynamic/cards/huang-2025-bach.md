---
id: huang-2025-bach
title: "BACH: Bridging Adjacency List and CSR Format using LSM-Trees for HGTAP Workloads"
authors: Jianfeng Huang, Yihao Cao, Shubing Ren, Baohua Wu, Dongjing Miao
year: 2025
venue: PVLDB 18(5) 2025, pp. 1509–1521
doi: 10.14778/3718057.3718076
record: crossref:10.14778/3718057.3718076
fulltext: https://www.vldb.org/pvldb/vol18/p1509-miao.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2025-miao-bach.pdf sha256:eed1f7eb64c3296129427d113626909ed60d3c2201b0e4551cb14eef39f41a98
code: https://github.com/2600254/BACH [no licence file, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §2 LSM background (tiering vs leveling), §3 overview, §8 setup, §8.2–8.3 result text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [yu-2024-lsmgraph, macko-2015-llama, zhu-2020-livegraph]
cited_by: []
---
**Problem and contract.** A disk-based graph database for mixed transactional and
analytical work: fast edge writes with snapshot isolation, and analytics close to a
static CSR.

**How it works.** A "graph-aware real-time LSM-tree": the memory level holds
adjacency-list tables (writes); a frozen table is compacted into an immutable CSR table
and flushed; deeper levels hold CSR tables of growing size. The merge policy is
"elastic": tiering-like (lower write amplification) or leveling-like (better reads),
chosen from the workload and degree skew (§3, §6). Reads touch at most L runs (L < 5 in
all tests), plus T runs per level under tiering (§8.3).

**Results, with their conditions.** Xeon E7-8860, 384 GB, SATA SSD at 400 MB/s, every
system under a 16 GB cgroup, 32 threads (setup). Transactions: tiering-based BACH 1.08×
leveling, 34.12× LiveGraph, 5.15× LLAMA (without deletions), 12.73× RocksDB (§8.2).
Analytics: leveling-based BACH "comparable to static ChunkGraph" and better than the
others (§8.3 text).

**Limits.** "Comparable" is from figures, not a stated ratio; ChunkGraph is a static
disk-based baseline, not a compressed one.

**Takeaways for Everygraph.**
- *Leveling for reads, tiering for writes* is the standard LSM trade-off, and it holds
  for graph runs: with leveling and fewer than 5 levels, analytics stayed close to a
  static disk store. For a read-mostly engine, m9-04 should choose leveling (as LSMGraph,
  T = 10). Cheapest test: the m9-04 lab experiment with 1, 2, 4, 11 runs.
- The memory budget appears as the size of the in-memory level; a planner can size it
  from what is left of the budget (owner's concern on smooth use of memory).

**Safe claims and do-not-claim.** Safe: "With leveling and fewer than 5 levels, BACH's
analytics were comparable to a static disk CSR (ChunkGraph) under a 16 GB cgroup." Do
not quote a ratio for that comparison.

**Citation leads.** Dostoevsky / LSM design space (Dayan; Sarkar); ChunkGraph (r1);
Aster (SIGMOD 2025, LSM graph DB); LSM-Community (ICDE 2025).

**Decision proposed.** adopt leveling as m9-04's default merge policy (evidence).
