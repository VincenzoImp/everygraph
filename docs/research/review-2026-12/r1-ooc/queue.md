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
- **State at checkpoint 2.** The coordinator's 2-hop citation graph is triaged below
  (`/home/tux/graphlab/review-2026-12/citegraph/r1-ooc-seeds.tsv`, 400 candidates).
  Full reads: 6 (GraphMP, FlashGraph, Kuiper'24, Crotty'22, Didona'22 new or upgraded to
  full; P1/P3 experiment folded in). Pass 2 is still not done. Saturation is not reached;
  the frontier is the `accepted: to read` rows below and the pending rows above them.

- **State at checkpoint 3.** Full reads in the area: 27 (5 before; 22 in this round: the
  six partial cards behind decisions, nine from the queue, and the seven PDFs the owner
  downloaded). Pass 2 (a second query family) was run as a citation-and-survey pass instead
  of keyword searches: the CSUR survey's taxonomy and reference tables, plus the reference
  lists of the 22 works read. Saturation is declared for the decisions of this area (see
  "Saturation" below); the frontier rows say what was not read and why.

## Candidates

| Title | Id | Found via | Decision |
|---|---|---|---|
| Gem (PACMMOD 2025) | 10.1145/3769795 | seed (AREAS.md) | read in full, checkpoint 3 (owner download; card `huan-2025-gem`): point-to-point queries only, routed to m7-03 |
| ChunkGraph TOS 2026 | 10.1145/3829357 | seed | read in full, checkpoint 3 (owner download; card `wang-2026-chunkgraph`) |
| A Survey of Large-Scale Out-of-Core Graph Processing (CSUR 2026) | 10.1145/3838595 | seed | read in full, checkpoint 3 (owner download; card `xu-2026-survey`); used for the saturation check |
| KedaGraph (J. Supercomputing 2026) | 10.1007/s11227-026-08638-8 | seed | read in full, checkpoint 3 (owner download; card `liao-2026-kedagraph`); handoff numbers verified |
| Seraph (FAST'24) | USENIX | seed | read in full, checkpoint 3 (card `yang-2024-seraph`) |
| Seraph TOS 2025 | 10.1145/3701037 | web search for Seraph | read in full 2026-12-01 (owner download; card `yang-2025-seraph`) |
| Grafu (ASPLOS'24) | 10.1145/3620665.3640409 | seed | read in full, checkpoint 3 (owner download; card `yang-2024-grafu`) |
| ACGraph (PACMMOD 2025) | 10.1145/3769755, arXiv 2511.07886 | seed | read in full, checkpoint 3 (card `chen-2025-acgraph`) |
| LUMOS (ATC'19) | USENIX | seed | read in full, checkpoint 3 (card `vora-2019-lumos`) |
| FlashGraph (FAST'15) | USENIX | seed | accepted (card) |
| GridGraph (ATC'15) | USENIX | seed | accepted (card) |
| Graphene (FAST'17) | USENIX | earlier review | read in full, checkpoint 3 (card `liu-2017-graphene`) |
| GraphMP (arXiv 1810.04334) | arXiv | earlier review; owner's "smooth budget" ask | accepted (card) |
| Blaze (SC'22) | 10.1109/SC41404.2022.00049 | seed | accepted (card `kim-2022-blaze`, secondary); full read of the dissertation chapter pending |
| CAVE (SIGMOD'24) | 10.1145/3654928 | seed | read in full, checkpoint 3 (card `papon-2024-cave`) |
| X-Stream (SOSP'13) | 10.1145/2517349.2522740 | seed | accepted (card `roy-2013-xstream`, secondary); full read pending |
| Mosaic (EuroSys'17) | 10.1145/3064176.3064191 | seed | accepted (card `maass-2017-mosaic`, secondary); full read pending |
| GraphChi (OSDI'12) | USENIX | seed | pending: local copy (rejected technique; a short card is enough) |
| CLIP (ATC'17) | USENIX | earlier review | pending: local copy |
| Load the Edges You Need (ATC'16) | USENIX | earlier review | pending: local copy |
| LOSC (JPDC 2023) | 10.1016/j.jpdc.2022.10.005 | earlier review | accepted (card `xu-2023-losc`) |
| GraphSD (ICPP'22) | to resolve | earlier review | pending: local copy; cost model, cross-iteration updates |
| HUS-Graph (TPDS 2020) | to resolve | earlier review | pending: local copy |
| IOE-Order (FAST'22) | USENIX | earlier review | accepted (card `yang-2022-ioeorder`) |
| Basc (ATC'19) | USENIX | earlier review | read in full, checkpoint 3 (card `lee-2019-basc`) |
| LAC (PVLDB 18(9), 2025) | VLDB | earlier review | pending: cache policy |
| Graphago (SC'25) | to resolve | earlier review | pending: no full text found before |
| GoCache (ICDE'26) | to resolve | earlier review | pending |
| GraFBoost (ISCA'18) | to resolve | earlier review | pending: fully external, #114 |
| Elyasi et al. (FAST'19) | USENIX | earlier review | pending: fully external, #114 |
| MOSAIC-flash / mosaicflash (FAST'19) | USENIX | earlier review (local text) | pending |
| Oasis (FAST'25) | USENIX | earlier review | rejected as a kernel (approximate ADS); TOS 2026 version read in full 2026-12-01 for m3-09 (card `yang-2026-oasis`) |
| DMG (arXiv 2607.20881) | arXiv | earlier review | rejected: RDMA disaggregated memory, not one machine |
| Robust External Hash Aggregation (ICDE'24) | 10.1109/ICDE60146.2024.00288 | seed | accepted (card `kuiper-2024-aggregation`, full read) |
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
| Didona et al., storage APIs (SYSTOR'22) | 10.1145/3534056.3534945 | earlier review | accepted (card `didona-2022-storageapis`, full read) |
| Haas and Leis, modern NVMe (2023) | to resolve | earlier review | pending |
| Crotty et al., mmap in DBMSs (CIDR'22) | CIDR | earlier review | accepted (card `crotty-2022-mmap`, full read) |
| Pang et al., memory-adaptive sorting (VLDB 1993) | VLDB | earlier review (local copy) | read in full, checkpoint 3 (card `pang-1993-sort`) |
| Zhang and Larson, dynamic memory mergesort (1997) | to resolve | earlier review (local copy) | deferred: same finding as Pang'93 (operator-driven adaptation); r11 owns operator memory |
| LOSC, GraphSD and HUS-Graph authors' group | – | anti-echo-chamber note | the survey (xu-2026) comes from the same group: check its taxonomy against others |
| citation-graph pass (2 hops from `citegraph/seeds.txt`) | – | citation graph | done by the coordinator on 2026-11-30 (`r1-ooc-seeds.tsv`); triaged below |

## Citation-graph triage (checkpoint 2)

Source: `/home/tux/graphlab/review-2026-12/citegraph/r1-ooc-seeds.tsv` (2 hops, OpenAlex,
run by the coordinator on 2026-11-30, 400 candidates ranked by seeds touched). "Found via"
is `citegraph` for every row, with the number of seeds touched in brackets. Rows already
in the table above (GraphChi, CLIP, GraFBoost, HUS-Graph, LOSC, GraphSD, Graphago, GoCache,
Basc, GraphMP, RealGraph+, Elyasi FAST'19, Oasis, DMG, KedaGraph, Seraph TOS, Grafu, Gem,
the survey) are not repeated.

### Accepted: single-machine out-of-core or memory techniques (to read; the frontier)

| Title | Id | Found via | Decision |
|---|---|---|---|
| Multithreaded Asynchronous Graph Traversal for In-Memory and Semi-External Memory (Pearce et al., SC'10) | 10.1109/SC.2010.34 (to check) | citegraph [12] | read in full, checkpoint 3 (card `pearce-2010-asyncsemiext`; Wayback copy of the authors' PDF) |
| TurboGraph (KDD'13) | 10.1145/2487575.2487581 (to check) | citegraph [13] | missing: no open copy (missing.md, priority 3); described second-hand by NXgraph and the survey |
| TurboGraph++ (SIGMOD'18) | 10.1145/3183713.3196915 | citegraph [5] | read in full, checkpoint 3 (owner download; card `ko-2018-turbographpp`) |
| VENUS (ICDE'15) | 10.1109/icde.2015.7113362 | citegraph [17] | frontier, not read: its I/O model is restated by NXgraph (read) and GraphMP; no decision depends on it |
| NXgraph (ICDE'16) | 10.1109/icde.2016.7498258 | citegraph [14] | read in full, checkpoint 3 (card `chi-2016-nxgraph`; arXiv version) |
| MultiLogVC (IPDPS'21) | 10.1109/ipdps49936.2021.00033 | citegraph [14] | frontier, not read: update logs for frontier kernels; same lever as on-demand reads (built) |
| Wonderland (ASPLOS'18) | to check | citegraph [11] | frontier, not read: point-query sketch; routed with Gem to m7-03 |
| Sage: semi-asymmetric algorithms for NVRAM (SIGMOD'20) | to check | citegraph [11] | frontier, not read (local copy in papers/r8-scale; r8 owns NVRAM) |
| Single machine graph analytics on Optane DC (Gill et al., VLDB'20) | to check | citegraph [7] | frontier, not read (local copy in papers/kernels; r2/r8) |
| Survey of external memory large-scale graph processing on a multi-core system (2019) | to check | citegraph [11] | frontier, not read: the CSUR 2026 survey (read) covers the same ground for the saturation check |
| Scalability! But at what COST? (HotOS'15) | USENIX | citegraph [11] | read in full, checkpoint 3 (card `mcsherry-2015-cost`) |
| The case against specialized graph analytics engines (CIDR'15) | CIDR | citegraph [5] | read in full, checkpoint 3 (card `fan-2015-caseagainst`) |
| Scaling down to scale up: benchmarking single-machine graph frameworks in a hardware-constrained environment (Computing 2025) | 10.1007/s00607-025-01510-2 | citegraph [4] | read in full, checkpoint 3 (owner download; card `loukil-2025-scalingdown`) |
| MMap: Fast billion-scale graph computation on a PC via memory mapping (2014) | to check | citegraph [6] | frontier, not read: the mapped regime is settled by Crotty'22, FastMap, Aquila (all read) |
| Optimizing memory-mapped I/O for fast storage devices (FastMap, ATC'20) | USENIX | citegraph [5] | read in full, checkpoint 3 (card `papagiannis-2020-fastmap`) |
| Memory-mapped I/O on steroids (Aquila, EuroSys'21) | to check | citegraph [4] | read in full as the thesis chapter, checkpoint 3 (card `papagiannis-2021-aquila`); the EuroSys paper's graph section is missing |
| G-Store (SC'16) | to check | citegraph [8] | read in full, checkpoint 3 (card `kumar-2016-gstore`) |
| GraphZ (ICS'18) | to check | citegraph [12] | frontier, not read: degree-ordered storage, routed to r5 |
| Graphyti: a semi-external memory graph library for FlashGraph (2019) | arXiv | citegraph [5] | frontier, not read: out-of-core Louvain, shared with r3 |
| PrefEdge: SSD prefetcher for large-scale graph traversal (2014) | to check | citegraph [5] | frontier, not read: prefetch by schedule; relevant to read-ahead after P2 |
| FastBFS (2016) and dynamic edge trimming BFS (2017) | to check | citegraph [5], [6] | frontier, not read: BFS-specific trimming (synthesis § 6 item 2 is already planned) |
| ReGraph: alternately shrinks and repartitions the graph (2018) | to check | citegraph [5] | frontier, not read: active-subgraph rewrite (§ 6 item 9, deferred) |
| Competition-based adaptive caching for out-of-core graph processing (2021) | to check | citegraph [5] | frontier, not read: cache policy; ChunkGraph and ACGraph (read) show policy does not matter for whole scans |
| Cacheap: portable and collaborative I/O optimization for graph processing (2019) | to check | citegraph [7] | frontier, not read: cache policy (same reason) |
| D2Graph (2021) | to check | citegraph [5] | frontier, not read: no decision depends on it |
| PartitionedVC (2019) | to check | citegraph [6] | frontier, not read (local copy in papers/r8-scale) |
| Persistency-driven parallelism: large chunk-based graph processing via async (2026) | to check | citegraph [4] | frontier, not read: ChunkGraph TOS (read) is the same lineage |
| Enhancing data systems performance by exploiting SSD concurrency and asymmetry (Papon, 2024) | to check | citegraph [5] | read in full, checkpoint 3 (card `papon-2024-phdsym`; ICDE'24 PhD symposium paper) |
| Approaching DRAM performance by using microsecond-latency flash memory (2021) | to check | citegraph [6] | frontier, not read: fast-flash regime, no decision now |
| Improving graph compression for efficient resource-constrained graph analytics (2024) | to check | citegraph [6] | frontier, not read: compression as a residency lever, routed to r5 |
| An evaluation of buffer management strategies for relational database systems (Chou and DeWitt, Algorithmica 1986) | 10.1007/BF01840450 | found.tsv (`papers/found/`) | not OCRed (scan, no tesseract); the VLDB'85 version was read in full by r11 (`chou-1985-dbmin`) |
| Partially preemptible hash joins (Pang, Carey, Livny, SIGMOD'93) | 10.1145/170035.170051 | found.tsv (`papers/found/`) | not OCRed (scan, no tesseract; missing.md); the same authors' memory-adaptive sort was read in full |
| Efficient disk-based directed graph processing: an SCC approach (2017) | to check | citegraph [6] | frontier, not read: SCC is not a 0.1 kernel |
| Redio (2018); AsyncStripe (2016); BiShard (2014); A hybrid update strategy (2020 conference version of HUS-Graph) | to check | citegraph [7], [7], [5], [7] | frontier, not read: older systems, superseded in the survey's taxonomy |

### Deferred or routed to another area

| Title | Found via | Decision |
|---|---|---|
| LLAMA (ICDE'15), GraphOne, LiveGraph, MBFGraph, XPGraph, DGAP, Bw-Graph, LSMGraph, Aster, Spruce and the other dynamic graph stores | citegraph [16] and below | routed to r9 (dynamic graphs): scope exclusion |
| GraphM (concurrent jobs), GraphCP, CGraph, Glign, Structure-aware storage for concurrent graph processing | citegraph [13]–[6] | deferred: concurrent jobs on one graph; Everygraph runs one job |
| MiniGraph (2023), A single machine system for querying big graphs with PRAM (2024) | citegraph [10], [9] | deferred: query systems; r12 or m7-03 when out-of-core queries start |
| Chaos (SOSP'15), GraphD, DFOGraph, ScaleG, Pregelix | citegraph [9]–[7] | deferred to #114: distributed out-of-core, only the sort-free streaming ideas transfer |
| Galois (SOSP'13), Ligra, Ligra+, GraphIt, GAP, Making caches work for graph analytics, Locality exists in graph processing, unequal caching (2023), CoroGraph | citegraph | routed to r2 (in-memory kernels and CPU caches) |
| Speedup graph processing by graph ordering (Gorder), When is graph reordering an optimization | citegraph | routed to r5 (storage and order) |

### Rejected (with reason)

| Group | Examples | Reason |
|---|---|---|
| Distributed in-memory engines | Pregel, PowerGraph, PowerLyra, Gemini, Gluon, GraphX, Trinity, GraphLab, Blogel, Mizan, Naiad, ShenTu, GraM, LFGraph, Giraph unchained | exclusion: distributed systems; no technique for memory beyond one machine's RAM |
| GPU engines and GPU out-of-memory | Gunrock, CuSha, Medusa, GTS, Subway, HyTGraph, Scaph, SIMD-X, Tigr, Graphie, LightTraffic, GFlux, SGgraph | exclusion: GPU-only (r8 if ever relevant) |
| Accelerators, PIM, FPGA, computational storage | GraphQ, GraphR, GraphP, GraphH, Graphicionado, GraphPulse, DepGraph, ForeGraph, SISA, Taijigraph, SmartGraph, GraphSSD, TCAM-SSD, ANVIL | exclusion: hardware we do not target |
| GNN training and vector search on SSDs | Ginex, GNNLab, SmartSAGE, Dorylus, Starling, SPFresh, iQAN, PANNS, Celeritas | exclusion: GNN and vector search (I/O ideas only, not cards) |
| Random walks out of core | NosWalker, second-order random walk systems (2022, 2026), random walks on disk-resident graphs (2022), locality-aware random walk (2026) | rejected: random walks are not an Everygraph kernel in the plan |
| Graph mining and pattern matching | Arabesque, AutoMine, Peregrine, Pangolin, GraphPi, G-Miner, Graspan, Tesseract | rejected: not in scope of 0.1; in-memory |
| Datasets, models and general surveys | PageRank (1999), BSP (1990), R-MAT, Twitter dataset, small-world, power-law papers, generic big-graph surveys | rejected: background, no technique for this area |
| Disaggregated or far memory | DMG, FAM-Graph, Fargraph+, Grudon, disaggregated-memory survey (2026) | rejected: not one machine |


## Checkpoint 3: new candidates from the full reads (one hop, both directions)

| Title | Found via | Decision |
|---|---|---|
| GAC: adaptive CLOCK/LIFO graph cache | `xu-2026-survey` Table 3 | rejected: cache policy; ChunkGraph and ACGraph measured that policy does not matter for whole scans, and frontier residency is an experiment (§ 2.4) |
| KLA: K-level asynchrony | `xu-2026-survey` § 4.2.3 | rejected: bounded staleness changes results (D14) |
| PathGraph; TaijiGraph; V-Part; MultiLogVC | `xu-2026-survey` Tables 1–3 | routed: ordering and layout to r5; V-Part to #114 |
| DynamicShards (ATC'16) | `vora-2019-lumos`, survey | already in the earlier review (P6), deferred (§ 6 item 9) |
| HavoqGT; DI-MMAP | `pearce-2010-asyncsemiext` citers (LLNL page) | rejected: distributed (HavoqGT); DI-MMAP is a kernel mmap runtime, same verdict as FastMap |
| ACE bufferpool (ICDE'23); PIO model | `papon-2024-phdsym` | deferred: write concurrency matters only when #60 spills in production |
| PTE; nested windowed streaming for LCC | `ko-2018-turbographpp` | routed to #114 and r2 (Graphalytics LCC out of core) |
| Wonderland; GraphQ; SGraph; Tripoline | `huan-2025-gem` | routed to m7-03 (point queries) |
| GPOP | `loukil-2025-scalingdown` | routed to r2 (in-memory, cache-aware) |
| Zhang and Larson 1997 | `pang-1993-sort` | deferred (same finding) |

## Saturation (checkpoint 3)

Stopping rule (Scope): two query families, one hop of citations both ways from the most
relevant works, no new decision-relevant technique, anti-echo-chamber checks passed.

- **Query families:** pass 1 (named gaps, keyword and author queries) and the citation graph
  (400 candidates, 2 hops, OpenAlex). The keyword pass 2 planned in checkpoint 2 was not run;
  in its place, the CSUR survey's full taxonomy and tables, and the reference lists of the 22
  works read this round, served as the second family. It found no technique family that is
  not already carded, in the earlier review, or routed (table above).
- **Anti-echo-chamber checks:** (1) author groups: the survey (HUST/Nanjing) and the
  LOSC/HUS-Graph lineage are checked against independent groups: Seraph's NVMe test of LUMOS,
  ACGraph's critique of CAVE and Blaze, ChunkGraph's critique of Blaze, the "Scaling down"
  reproduction, and COST's single-thread baselines. (2) venues: systems (FAST, ATC, SOSP
  workshops), databases (SIGMOD, VLDB, CIDR, ICDE), HPC (SC) and journals. (3) taxonomy: the
  database view (CIDR'15, DuckDB, Kuiper'24, Pang'93) agrees with the graph-systems view on
  scan forms, and is the only source on smooth budget use, which the survey does not cover.
- **Verdict:** saturated for this area's decisions (#46 read mode and overlap, #45 residency
  and split, #296 adaptation, § 6 work avoidance). Not saturated as a *full survey* in the
  PROTOCOL sense (50+ full reads): the coordinator set 15–25 for this round. The frontier
  rows above ("frontier, not read") are what a later round would read first: PrefEdge (if
  P2 shows overlap matters), Sage and the Optane study (r8), Wonderland (m7-03).

## Late papers (owner downloads, 2026-12-01)

| Title | Id | Found via | Decision |
|---|---|---|---|
| Buffer management in relational database systems (Sacco, Schkolnick, TODS 1986) | 10.1145/7239.7336 | r11 missing.md (owner download) | accepted, read in full (card `sacco-1986-buffer`); supports r11 T4, no new rule |
| Enabling cost-effective and efficient all-distance sketching in out-of-core approximate graph system (Oasis, TOS 2026) | 10.1145/3813113 | owner download | accepted, read in full (card `yang-2026-oasis`); notes for m3-09 only |
