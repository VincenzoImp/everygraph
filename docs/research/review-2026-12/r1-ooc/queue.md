# r1-ooc: queue

## Scope

- **Question.** How should a single-machine graph engine run its kernels when the graph,
  or the state, or the intermediates do not fit the memory it is given: which regimes,
  which I/O, how to use the whole budget smoothly, how to arbitrate memory among its
  holders, how to adapt during a run, and how to avoid work, without changing results
  (D14) and without running out of memory (DESIGN § 2)?
- **Plan issues in this area.** #46 (m3-03 semi-external), #45 (m3-02 planner), #296
  (m3-30 thrashing refusal), #240 (m3-22 performance pass, out-of-core items), #60 (m4-04
  out-of-core Leiden, shared with r3), #178 (m2-23 block cache, closed; its leftovers in
  #240), #22 (m1-08 memory bandwidth, shared with r2), #167 (m2-19 allocator policy), m2-04
  (accountant), m3-25 (headroom), m3-32 (kernel memory bounds), m7-03 (out-of-core
  queries), #114 (m9-07 server scale, fully external), m1-21 (drive state); #29 (m2-02 I/O
  layer) and #263 (m2-35 random-read probe) are closed.
- **Terms.** out-of-core, external memory, semi-external, fully external, SSD, NVMe,
  graph processing, streaming partitions, edge-centric, vertex-centric, grid, on-demand
  I/O, selective scheduling, asynchronous I/O, io_uring, direct I/O, page cache, buffer
  pool, buffer manager, block cache, edge cache, static cache, hotness, partial
  residency, spilling, external aggregation, external hash join, memory arbitration,
  memory pool, reservation, performance cliff, graceful degradation, future value,
  cross-iteration, work avoidance, pruning, monotonic.
- **Inclusion.** Systems and algorithms for graph kernels beyond memory on one machine;
  buffer managers, I/O stacks and memory managers of data systems where they bear on our
  regimes; works from 1999 to 2026 that state their machine and their workload.
- **Exclusion.** GPU-only out-of-core works (r2 or r8 when relevant); distributed systems
  (unless a technique transfers to one machine); vector search and GNN training on SSDs
  (I/O ideas only, not cards); dynamic graph stores (r9); works without an evaluation.
- **Review scale.** Full survey (50 or more full reads where the literature exists).
- **Stopping rule.** Two search passes of different query families, plus one hop of
  citations in both directions from the 5 most relevant works, find no new technique that
  matters for a decision of the plan; the anti-echo-chamber checks pass (not only one
  author group, venue, or the survey's own taxonomy).
- **State at checkpoint 1.** Pass 1 done; the citation-graph pass is pending (OpenAlex
  budget spent); pass 2 not done; full reads in this checkpoint: 0 new complete reads, 9 partial
  reads of named sections, plus the earlier review's full reads (cards say which).

## Candidates

| Title | Id | Found via | Decision |
|---|---|---|---|
| Gem (PACMMOD 2025) | 10.1145/3769795 | seed (AREAS.md) | missing (card `huan-2025-gem`) |
| ChunkGraph TOS 2026 | 10.1145/3829357 | seed | missing (card `wang-2026-chunkgraph`) |
| A Survey of Large-Scale Out-of-Core Graph Processing (CSUR 2026) | 10.1145/3838595 | seed | missing (card `xu-2026-survey`) |
| KedaGraph (J. Supercomputing 2026) | 10.1007/s11227-026-08638-8 | seed | missing, tables (card `liao-2026-kedagraph`) |
| Seraph (FAST'24) | USENIX | seed | accepted (card, secondary) |
| Seraph TOS 2025 | 10.1145/3701037 | web search for Seraph | missing (card `yang-2025-seraph`) |
| Grafu (ASPLOS'24) | 10.1145/3620665.3640409 | seed | missing (card `yang-2024-grafu`) |
| ACGraph (PACMMOD 2025) | 10.1145/3769755, arXiv 2511.07886 | seed | accepted (card) |
| LUMOS (ATC'19) | USENIX | seed | accepted (card) |
| FlashGraph (FAST'15) | USENIX | seed | accepted (card) |
| GridGraph (ATC'15) | USENIX | seed | accepted (card) |
| Graphene (FAST'17) | USENIX | earlier review | accepted (card) |
| GraphMP (arXiv 1810.04334) | arXiv | earlier review; owner's "smooth budget" ask | accepted (card) |
| Blaze (SC'22) | 10.1109/SC41404.2022.00049 | seed | accepted (card `kim-2022-blaze`, secondary); full read of the dissertation chapter pending |
| CAVE (SIGMOD'24) | 10.1145/3654928 | seed | accepted (card `papon-2024-cave`, partial: § 6 cache and concurrency) |
| X-Stream (SOSP'13) | 10.1145/2517349.2522740 | seed | accepted (card `roy-2013-xstream`, secondary); full read pending |
| Mosaic (EuroSys'17) | 10.1145/3064176.3064191 | seed | accepted (card `maass-2017-mosaic`, secondary); full read pending |
| GraphChi (OSDI'12) | USENIX | seed | pending: local copy (rejected technique; a short card is enough) |
| CLIP (ATC'17) | USENIX | earlier review | pending: local copy |
| Load the Edges You Need (ATC'16) | USENIX | earlier review | pending: local copy |
| LOSC (JPDC 2023) | 10.1016/j.jpdc.2022.10.005 | earlier review | accepted (card `xu-2023-losc`) |
| GraphSD (ICPP'22) | to resolve | earlier review | pending: local copy; cost model, cross-iteration updates |
| HUS-Graph (TPDS 2020) | to resolve | earlier review | pending: local copy |
| IOE-Order (FAST'22) | USENIX | earlier review | accepted (card `yang-2022-ioeorder`) |
| Basc (ATC'19) | USENIX | earlier review | accepted (card `lee-2019-basc`) |
| LAC (PVLDB 18(9), 2025) | VLDB | earlier review | pending: cache policy |
| Graphago (SC'25) | to resolve | earlier review | pending: no full text found before |
| GoCache (ICDE'26) | to resolve | earlier review | pending |
| GraFBoost (ISCA'18) | to resolve | earlier review | pending: fully external, #114 |
| Elyasi et al. (FAST'19) | USENIX | earlier review | pending: fully external, #114 |
| MOSAIC-flash / mosaicflash (FAST'19) | USENIX | earlier review (local text) | pending |
| Oasis (FAST'25) | USENIX | earlier review | rejected: approximate all-distance sketches, out of scope for our exact kernels |
| DMG (arXiv 2607.20881) | arXiv | earlier review | rejected: RDMA disaggregated memory, not one machine |
| Robust External Hash Aggregation (ICDE'24) | 10.1109/ICDE60146.2024.00288 | seed | accepted (card) |
| Saving Private Hash Join (PVLDB 18(8)) | 10.14778/3742728.3742762 | seed | accepted (card `kuiper-2025-hashjoin`) |
| DuckDB code | software | seed | accepted (card `duckdb-2026`) |
| DuckDB sorting (ICDE'23) | to resolve | earlier review | pending |
| Velox (PVLDB'22) | S2:9e21453ffc3ef4567a2358c2a27f6b42fefbd0c9 | seed | pending: memory sections read by the earlier review; card in checkpoint 2 |
| DataFusion memory pool (code) | software | seed | accepted: `pool.rs` read (synthesis § 3); a card in checkpoint 2 |
| Polars streaming engine (code) | software | seed | pending: not read |
| LeanStore (ICDE'18), LeanStore retrospective (PVLDB'24) | to resolve | seed | pending |
| Umbra (CIDR'20) | CIDR | seed | pending |
| vmcache (SIGMOD'23) | 10.1145/3588687 | seed | accepted (card `leis-2023-vmcache`, secondary) |
| TriCache (OSDI'22) | USENIX | seed | pending |
| uCache (2026), Calico (2026), StreamCache, ScalaCache (2024) | to resolve | seed | pending (local copies in papers/io-memory) |
| AnyBlob (PVLDB'23) | VLDB | seed | pending |
| ExtMem (2024) | to resolve | seed | pending |
| TMO (ASPLOS'22) | to resolve | seed | pending: PSI and memory.high as control signals for #296 |
| Lightswap | to resolve | seed | pending: not yet located |
| STXXL | to resolve | seed | pending |
| High-Performance DBMSs with io_uring (Jasny et al., PVLDB 19) | arXiv 2512.04859 | seed | accepted (card `jasny-2026-iouring`, secondary) |
| Didona et al., storage APIs (SYSTOR'22) | to resolve | earlier review | pending |
| Haas and Leis, modern NVMe (2023) | to resolve | earlier review | pending |
| Crotty et al., mmap in DBMSs (CIDR'22) | CIDR | earlier review | pending: supports regime choice |
| Pang et al., memory-adaptive sorting (1993); Zhang and Larson, dynamic memory mergesort (1997) | to resolve | earlier review (local copies) | pending: classic memory-adaptive operators, for § 4 |
| LOSC, GraphSD and HUS-Graph authors' group | – | anti-echo-chamber note | the survey (xu-2026) comes from the same group: check its taxonomy against others |
| citation-graph pass (2 hops from `citegraph/seeds.txt`) | – | citation graph | pending: not run; OpenAlex's daily budget was spent on 2026-11-30, and the coordinator runs the passes area by area once a key is in place |
