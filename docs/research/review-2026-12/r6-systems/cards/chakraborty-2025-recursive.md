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
read: full
read_parts: [§1-7, Listings 1-4, Tables 1-6, Figs. 9-14 (full read by me, 2026-11-30; the first pass was a subagent's)]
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
when one frontier is sparse (abstract)". Corrected after the full read: "on LiveJournal path lengths from one source, Ligra (in RAM, direct lists) was 1.4× faster than Kùzu at 1 thread and 2.1× at 32 threads; from 64 sources only 1.2× at 32 threads; on Spotify and Graph500-28 Ligra was not faster at 1 thread (Table 3); the authors attribute the gap to the buffer manager (§ 5.2)". The "about 2×" figure holds only for one source at 32 threads. The in-memory DuckDB IFE pipeline (CSR build excluded) was 2-4× faster than Kùzu across Table 3.

**Citation leads.** MS-BFS (Then et al. VLDB 2015); Kùzu CIDR 2023.

**Decision proposed.** monitor.

**Full read, 2026-11-30 (additions).**
- Memory of multi-source morsels (§ 4.2, § 5.6): 64 lanes cost 24 B per node for the
  frontiers and visited sets, plus 1 B per lane for lengths (88 B per node) or 8 B per lane
  for parents (536 B per node), allocated up front. With paths, 128 sources on
  Graph500-28 (121 M nodes) ran out of 512 GB. The authors advise choosing MS-BFS by the
  return type and the number of sources. Where for us: #49 and #91 must size lanes from the
  budget, and refuse or split batches, not allocate per lane blindly. Cost: none now.
- The choice of k (concurrent sources) depends on average degree: for degree 100, 250 and
  500 on random graphs, performance falls beyond k = 16, 8 and 4 (Fig. 13), through lost
  L3 locality of the visited arrays (Tables 5-6).
- The Graph/edgeCompute interface was "very helpful" for adding recursive algorithms to a
  DBMS (footnote 2): evidence for the IFE-style kernel interface in r11's registry.
- Settings: warm buffer manager (first run dropped), mean of 3, 8% mean deviation;
  Neo4j's queries were changed to 1,024 destinations, so its numbers are not comparable.
