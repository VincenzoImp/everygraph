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
| Pang et al., memory-adaptive sorting (1993); Zhang and Larson, dynamic memory mergesort (1997) | to resolve | earlier review (local copies) | pending: classic memory-adaptive operators, for § 4 |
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
| Multithreaded Asynchronous Graph Traversal for In-Memory and Semi-External Memory (Pearce et al., SC'10) | 10.1109/SC.2010.34 (to check) | citegraph [12] | accepted: the seminal semi-external traversal on SSDs; cited by FlashGraph |
| TurboGraph (KDD'13) | 10.1145/2487575.2487581 (to check) | citegraph [13] | accepted: pin-and-slide, overlap of I/O and compute on SSD |
| TurboGraph++ (SIGMOD'18) | 10.1145/3183713.3196915 | citegraph [5] | accepted: fully external on one machine and a cluster; #114 |
| VENUS (ICDE'15) | 10.1109/icde.2015.7113362 | citegraph [17] | accepted: vertex-centric streamlined; I/O model compared in GraphMP § 3 |
| NXgraph (ICDE'16) | 10.1109/icde.2016.7498258 | citegraph [14] | accepted: chooses its update strategy from the memory available (smooth budget) |
| MultiLogVC (IPDPS'21) | 10.1109/ipdps49936.2021.00033 | citegraph [14] | accepted: out-of-core on flash with update logs |
| Wonderland (ASPLOS'18) | to check | citegraph [11] | accepted: abstraction-guided out-of-core; local copy in `sota-2026-11-26/papers/ooc/` |
| Sage: semi-asymmetric algorithms for NVRAM (SIGMOD'20) | to check | citegraph [11] | accepted: the semi-asymmetric model (graph read-only on slow memory, state in DRAM) is our semi-external contract stated formally |
| Single machine graph analytics on Optane DC (Gill et al., VLDB'20) | to check | citegraph [7] | accepted: Galois on 6 TB of Optane; regime of large slow memory |
| Survey of external memory large-scale graph processing on a multi-core system (2019) | to check | citegraph [11] | accepted: a second survey, for the anti-echo check against xu-2026 |
| Scalability! But at what COST? (HotOS'15) | USENIX | citegraph [11] | accepted: anti-echo check; single-thread baselines against out-of-core systems |
| The case against specialized graph analytics engines (CIDR'15) | CIDR | citegraph [5] | accepted: anti-echo check (relational engines on graphs) |
| Scaling down to scale up: benchmarking single-machine graph frameworks in a hardware-constrained environment (Computing 2025) | 10.1007/s00607-025-01510-2 | citegraph [4] | accepted: an independent reproduction under memory limits; in found.tsv as missing (Springer) |
| MMap: Fast billion-scale graph computation on a PC via memory mapping (2014) | to check | citegraph [6] | accepted: the mapped regime as a design; check against crotty-2022-mmap |
| Optimizing memory-mapped I/O for fast storage devices (FastMap, ATC'20) | USENIX | citegraph [5] | accepted: whether `mmap` scaling is fixable (#45's mapped regime) |
| Memory-mapped I/O on steroids (Aquila, EuroSys'21) | to check | citegraph [4] | accepted: same question as FastMap |
| G-Store (SC'16) | to check | citegraph [8] | accepted: tile-based semi-external with a slide-cache-rewind cache policy (cache for a resident fraction) |
| GraphZ (ICS'18) | to check | citegraph [12] | accepted: degree-ordered storage and its effect on I/O |
| Graphyti: a semi-external memory graph library for FlashGraph (2019) | arXiv | citegraph [5] | accepted: local copy in `papers/communities/2019-mhembere-graphyti.pdf`; out-of-core Louvain, shared with r3 |
| PrefEdge: SSD prefetcher for large-scale graph traversal (2014) | to check | citegraph [5] | accepted: prefetching by schedule (synthesis § 8) |
| FastBFS (2016) and dynamic edge trimming BFS (2017) | to check | citegraph [5], [6] | accepted: BFS-specific I/O avoidance (synthesis § 6 item 2) |
| ReGraph: alternately shrinks and repartitions the graph (2018) | to check | citegraph [5] | accepted: active-subgraph rewrite (synthesis § 6 item 9) |
| Competition-based adaptive caching for out-of-core graph processing (2021) | to check | citegraph [5] | accepted: cache policy for a resident fraction |
| Cacheap: portable and collaborative I/O optimization for graph processing (2019) | to check | citegraph [7] | accepted: cache policy |
| D2Graph (2021) | to check | citegraph [5] | accepted: unified out-of-core model |
| PartitionedVC (2019) | to check | citegraph [6] | accepted: partitioned external memory on SSD |
| Persistency-driven parallelism: large chunk-based graph processing via async (2026) | to check | citegraph [4] | accepted: the newest chunk-based work (ChunkGraph lineage) |
| Enhancing data systems performance by exploiting SSD concurrency and asymmetry (Papon, 2024) | to check | citegraph [5] | accepted: CAVE's device model, the concurrency probe for synthesis § 4 item 2 |
| Approaching DRAM performance by using microsecond-latency flash memory (2021) | to check | citegraph [6] | accepted: fast-flash regime |
| Improving graph compression for efficient resource-constrained graph analytics (2024) | to check | citegraph [6] | accepted: compression as a residency lever (GraphMP's cache modes) |
| An evaluation of buffer management strategies for relational database systems (Chou and DeWitt, Algorithmica 1986) | 10.1007/BF01840450 | found.tsv (`papers/found/`) | accepted: query-locality-set model, buffer allocation per query by access pattern; classic for § 3 |
| Partially preemptible hash joins (Pang, Carey, Livny, SIGMOD'93) | 10.1145/170035.170051 | found.tsv (`papers/found/`) | accepted: operators that give memory back during a run; classic for § 3 and § 4 |
| Efficient disk-based directed graph processing: an SCC approach (2017) | to check | citegraph [6] | accepted, low priority: SCC out of core |
| Redio (2018); AsyncStripe (2016); BiShard (2014); A hybrid update strategy (2020 conference version of HUS-Graph) | to check | citegraph [7], [7], [5], [7] | accepted, low priority: older out-of-core systems; one short card each at most |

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
