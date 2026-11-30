# r8-scale: queue

## Scope

**Question.** What does Everygraph need, and what must it decide early, to run well from
one workstation up to a single large server (hundreds of cores, several NUMA nodes,
terabytes of RAM, several NVMe drives), on graphs past 2^32 nodes, including when even the
O(n) node state does not fit in RAM? Which limits in our code block that today, and how
should each be lifted?

**Sub-questions.**
1. Many cores and NUMA: data placement, scheduling, replication, interleaving; what scales
   past 32 threads, and what measured gain each technique gives.
2. Memory system: memory bandwidth as the roofline, huge pages (THP, 2 MiB, 1 GiB),
   TLB reach, page tables of large maps, CXL and persistent-memory tiers.
3. Several NVMe drives: striping, per-device queues, aggregate bandwidth.
4. The fully external regime (node state on storage): 2-D grids, vertex passing and spill
   buckets (Seraph), sort-reduce, block-nested PageRank, deterministic reductions. Compare
   with the design note in `plan/issues/m9-07-u64-ids-server-scale.md`.
5. Ids past 2^32: u64 cost, hybrid local ids, how other systems parametrize the id width.
6. Extreme public graphs and generators: Web Data Commons, Software Heritage, Common
   Crawl, ClueWeb, LAW crawls, Graph500/RMAT/Kronecker and scalable generators.
7. Checkpoint and resume of long computations and of the map pipeline (m2-13, m9-18).
8. The map pipeline at server scale (m9-13, m9-14): hierarchy and clustering at
   10^10–10^12 edges, serial phases, tile counts.

**Terms.** NUMA-aware, NUMA-oblivious, interleave, first-touch, page migration, replication,
huge page, THP, TLB, page table, memory bandwidth, roofline, scale-up, single machine,
large-memory, persistent memory, Optane, NVRAM, CXL, memory tiering, fully external,
external memory, I/O-efficient, out-of-core, vertex state on disk, sort-reduce, 2-D
partition, grid, tile, shard, interval, block-nested loop, vertex passing, 64-bit vertex
ids, billion-node, trillion-edge, hyperlink graph, web graph, Kronecker, R-MAT, Graph500,
synthetic generator, checkpoint, recovery, fault tolerance, lineage, restart, hierarchical
clustering at scale.
Adjacent communities: HPC (Graph500, checkpoint/restart), databases (NUMA-aware operators,
buffer managers), operating systems (memory management), web mining (crawl graphs),
software archives (Software Heritage).

**Inclusion.** Works with a technique, a measurement or a dataset that bears on the
sub-questions, at single-machine scale or transferable to it; primary sources (papers,
specifications, code). Systems for clusters are included only for a technique that
transfers to one machine (checkpointing, recovery, generators, hierarchy at scale).

**Exclusion.** GPU-only systems (Everygraph never needs a GPU); distributed systems whose
contribution is communication; works without results or code; marketing pages; works
already carded by another area of this review (listed by its card id instead).

**Shared with r1-ooc.** r1-ooc owns the semi-external and out-of-core systems: Seraph,
GridGraph, X-Stream, GraphChi, Mosaic, FlashGraph, Graphene, CAVE, Blaze, LUMOS, CLIP,
Gem, ChunkGraph, KedaGraph, ACGraph, Grafu, DuckDB/Velox/LeanStore/vmcache/TriCache and
the "Load the Edges You Need" work. This area cites their cards and reads only the parts
that bear on the fully external regime and on server scale. r2-kernels owns GBBS, Gemini,
GraphGrind, Galois, Ligra and GAP as kernels; this area reads only their scale and NUMA
parts and cites r2's cards.

**Scale.** Full survey: 50 or more works read in full where the literature exists, never
padded.

**Stopping rule.** Two search passes in a row with different query families and a
backward-and-forward snowball from the five most relevant works find no new technique
that matters for a decision; anti-echo-chamber checks of PROTOCOL.md done.

## Rows

| Title | Id | Found via | Decision |
|---|---|---|---|
| I/O-efficient techniques for computing PageRank | 10.1145/584792.584882 | web search "I/O-efficient PageRank"; m9-07 design note | accepted: card chen-2002-iopagerank |
| Efficient computation of PageRank (Haveliwala) | Stanford TR 1999-31 | backward from chen-2002-iopagerank | accepted: card haveliwala-1999-pagerank (secondary); missing |
| GraFBoost: accelerated flash storage for external graph analytics | 10.1109/ISCA.2018.00042 | seed; web search "sort-reduce external graph" | accepted: card jun-2018-grafboost |
| NXgraph: efficient graph processing on a single machine | 10.1109/ICDE.2016.7498258 | seed list (cluster C) | accepted: card chi-2016-nxgraph |
| G-Store: graph store for trillion-edge processing | 10.1109/SC.2016.70 | seed list; web search | accepted: card kumar-2016-gstore |
| DFOGraph: distributed fully-out-of-core graph processing | 10.1145/3437801.3441622 | web search "TurboGraph++" (citer) | accepted: card yu-2021-dfograph |
| PartitionedVC: partitioned external memory graph analytics for SSDs | arXiv:1905.04264 | web search "GraFBoost" (citer); citegraph row 246 | accepted: card matam-2019-partitionedvc (abstract); not read in full: the § 2 comparison rests on Chen, NXgraph, DFOGraph and V-Part, read in full (frontier) |
| Algorithms and data structures for external memory (Vitter) | 10.1561/0400000014 | seed (theory) | accepted: card vitter-2008-emalgorithms |
| TurboGraph++: a scalable and fast graph analytics system | 10.1145/3183713.3196915 | seed | owner download 2026-11-30; read by r1-ooc (its card); cited from there, not duplicated |
| Seraph: fully-external graph computation via on-demand processing | FAST 2024 | seed | carded by r1-ooc as yang-2024-seraph; §1–4.3 read in full here (2026-11-30) for the m9-07 check |
| GridGraph: 2-level hierarchical partitioning | ATC 2015 | seed | carded by r1-ooc as zhu-2015-gridgraph |
| Mosaic: trillion-edge graph on a single machine | 10.1145/3064176.3064191 | seed | carded by r1-ooc as maass-2017-mosaic |
| External-memory graph algorithms (Chiang et al.) | SODA 1995 | backward from chen-2002-iopagerank and vitter | pending (frontier) |
| External-memory BFS (Mehlhorn, Meyer) | ESA 2002 | backward from vitter | pending (frontier) |
| VENUS; GraphZ; Wonderland; HUS-Graph; MultiLogVC | ICDE 2015; ICDE 2018; ASPLOS 2018; various | seed list cluster C; citers of GraFBoost | pending (frontier) |
| Chaos: scale-out graph processing from secondary storage | SOSP 2015 | backward from DFOGraph | rejected: distributed; its single-machine part is X-Stream (r1-ooc) |
| Single machine graph analytics on massive datasets using Optane DC PM | 10.14778/3389133.3389145 | seed | accepted: card gill-2020-optane |
| Theoretically efficient parallel graph algorithms can be fast and scalable (GBBS) | 10.1145/3210377.3210414 | seed | accepted: card dhulipala-2018-gbbs (scale parts only; algorithms are r2-kernels') |
| Sage: parallel semi-asymmetric graph algorithms for NVRAMs | 10.14778/3397230.3397251 | seed | accepted: card dhulipala-2020-sage |
| Ultra-large-scale repository analysis via graph compression | 10.1109/SANER48275.2020.9054827 | seed | accepted: card boldi-2020-swhgraph |
| Software Heritage graph dataset documentation (2024 exports) | web | web search "Software Heritage graph dataset 2024" | accepted: card swh-2024-graph (secondary; primary behind an anti-bot wall) |
| The Software Heritage graph dataset (Pietri et al., MSR 2019/2020) | arXiv:2011.07824 | web search | rejected: superseded for sizes by boldi-2020-swhgraph and the 2024 exports; read §1 only |
| The Software Heritage open science ecosystem (Di Cosmo, Zacchiroli) | arXiv:2310.10295 | web search | rejected as a card: used only for sizes in swh-2024-graph (§1.2 read) |
| Graph structure in the web — analyzed on different aggregation levels | 10.1561/106.00000003 | seed (WWW 2014 version closed) | accepted: card meusel-2015-webstructure |
| Graph structure in the web — revisited (WWW 2014) | 10.1145/2567948.2576928 | seed | rejected: the journal version above repeats its results |
| WDC hyperlink graph 2012 download page | web | m9-14 | accepted: card webdatacommons-2012-hyperlinkgraph |
| Graph 500 specification | web | seed | accepted: card graph500-2026-spec |
| Introducing the Graph 500 (Murphy et al., CUG 2010) | CUG 2010 | seed | pending (the specification page was read instead) |
| R-MAT: a recursive model for graph mining | 10.1137/1.9781611972740.43 | seed | accepted: card chakrabarti-2004-rmat |
| Kronecker graphs: an approach to modeling networks | JMLR 11 | seed | accepted: card leskovec-2010-kronecker (abstract) |
| Communication-free massively distributed graph generation (KaGen) | 10.1109/IPDPS.2018.00043 | seed | accepted: card funke-2019-kagen |
| TrillionG: trillion-scale synthetic graph generator | 10.1145/3035918.3064014 | seed; PDF in papers/found (coordinator) | pending (frontier): PDF stored as papers/r8-scale/2017-park-trilliong.pdf; no decision depends on it (KaGen-style seeding suffices for the > 2^32 test) |
| An in-depth analysis of stochastic Kronecker graphs (Seshadhri et al.) | JACM 2013 | citation lead of chakrabarti-2004-rmat | pending (failure-mode query) |
| The ubiquity of large graphs and surprising challenges of graph processing | 10.14778/3164135.3164139 | seed | accepted: card sahu-2017-ubiquity |
| Scalability! But at what COST? | HotOS 2015 | seed | accepted: card mcsherry-2015-cost |
| Four degrees of separation | 10.1145/2380718.2380723 | seed | accepted: card backstrom-2012-fourdegrees |
| GBBS source (id width) | github ParAlg/gbbs @ dbd1dca | code reading | accepted: card gbbs-2026 |
| GAP source (id width) | github sbeamer/gapbs @ 941462c | code reading | accepted: card gapbs-2026 |
| Ligra source (id width) | github jshun/ligra @ 8763202 | code reading | rejected as a separate card: same macros as GBBS, cited in gbbs-2026 |
| webgraph-rs (id width) | crates.io webgraph 0.7.0 | code reading | carded by r5-storage as webgraph-rs-2026; `usize` ids noted in synthesis §4 |
| Everything you always wanted to know about multicore graph processing | ATC 2017 | seed | accepted: card malicevic-2017-multicore |
| NUMA-aware graph-structured analytics (Polymer) | 10.1145/2688500.2688507 | seed; citegraph row 30; PDF in papers/found (coordinator) | accepted: card zhang-2015-polymer (full) |
| Shoal: smart allocation and replication of memory | ATC 2015 | seed | accepted: card kaestle-2015-shoal |
| Analytics with smart arrays | 10.1145/3190508.3190514 | seed | accepted: card psaroudakis-2018-smartarrays |
| Traffic management: memory placement on NUMA systems (Carrefour) | ASPLOS 2013 | seed | pending (frontier; cited via Shoal's comparison) |
| Mitosis: self-replicating page-tables | 10.1145/3373376.3378468 | seed | accepted: card achermann-2020-mitosis |
| The implications of page size management on graph analytics | 10.1109/IISWC55918.2022.00026 | seed | accepted: card manocha-2022-pagesize |
| Architectural support for optimizing huge page selection within the OS | 10.1145/3613424.3614296 | forward from manocha-2022 | accepted: card manocha-2023-hubs (abstract) |
| Coordinated and efficient huge page management with Ingens | OSDI 2016 | seed | accepted: card kwon-2016-ingens (abstract) |
| HawkEye (ASPLOS 2019); Trident 1 GB pages (ISCA 2021) | — | backward from manocha-2022 | pending (frontier) |
| Locality exists in graph processing (Ivy Bridge) | 10.1109/IISWC.2015.12 | seed | accepted: card beamer-2015-locality |
| TPP: transparent page placement for CXL tiered memory | 10.1145/3582016.3582063 | seed | accepted: card maruf-2023-tpp (abstract) |
| Graph analytics on CXL memory (2023–2026 studies) | — | seed list | pending (no search run yet) |
| Morsel-driven parallelism | 10.1145/2588555.2610507 | adjacent community (databases) | accepted: card leis-2014-morsel |
| Gemini; GraphGrind; Galois | — | NUMA sections | carded or owned by r2-kernels; NUMA parts not re-read here (pending) |
| All roads lead to Rome: optimistic recovery | 10.1145/2505515.2505753 | seed | accepted: card schelter-2013-optimistic |
| Fast failure recovery in distributed graph processing | 10.14778/2735496.2735506 | seed | accepted: card shen-2014-recovery (abstract; rejected technique) |
| Zorro: zero-cost reactive failure recovery | SoCC 2015 | seed | pending (frontier) |
| Pregel | 10.1145/1807167.1807184 | seed | accepted: card malewicz-2010-pregel, read in full (owner download, 2026-11-30) |
| Build systems à la carte | 10.1145/3236774 | adjacent community (build systems) | accepted: card mokhov-2018-buildsystems |
| A higher order estimate of the optimum checkpoint interval (Daly) | 10.1016/j.future.2004.11.016 | seed (HPC) | accepted: card daly-2006-checkpoint, read in full (owner download, 2026-11-30) |
| A first order approximation to the optimum checkpoint interval (Young) | 10.1145/361147.361115 | backward from Daly | accepted: card young-1974-checkpoint, read in full (owner download, 2026-11-30) |
| DMTCP: transparent checkpointing | 10.1109/IPDPS.2009.5161063 | adjacent community (HPC) | accepted: card ansel-2009-dmtcp (abstract; rejected technique) |
| TeraHAC: HAC of trillion-edge graphs | 10.1145/3617341 | seed | accepted: card dhulipala-2024-terahac |
| ParHAC / HAC in poly-logarithmic depth | NeurIPS 2022 | backward from TeraHAC | pending (frontier) |
| Distributed Louvain (Vite), IPDPS 2018 | 10.1109/IPDPS.2018.00098 | seed | rejected: distributed MPI; the HPEC preprint read in part runs Graph Challenge graphs far below our scale |
| Multilevel layouts at billion-edge scale; maps of web-scale graphs | — | m9-14 | pending (r4-maps covers layout; no web-scale map found in one search) |
| Citation-graph pass 1 (OpenAlex, 25 seeds, 2 hops) | citegraph/seeds.txt | tool | done by the coordinator: /home/tux/graphlab/review-2026-12/citegraph/r8-scale-seeds.tsv (400 rows); triaged below |

## Citation-graph triage (2026-11-30)

Source: `/home/tux/graphlab/review-2026-12/citegraph/r8-scale-seeds.tsv`, 400 candidates
ranked by seed links (run by the coordinator; "found via" below is "citegraph row N").
Every row was read by title, venue and year; rows that bear on this area's sub-questions
are listed one by one. The rest are rejected by class, with the reason.

| Title | Id | Found via | Decision |
|---|---|---|---|
| Large-scale graph processing on emerging storage devices (V-Part) | FAST 2019 | citegraph row 71 | accepted: card elyasi-2019-vpart (full); measured source-mirror factors for § 2 |
| NUMA-aware graph-structured analytics (Polymer) | 10.1145/2688500.2688507 | citegraph row 30 | accepted: card zhang-2015-polymer (full) |
| DFOGraph | 10.1145/3437801.3441622 | citegraph row 46 | already carded; read in full this round |
| G-Store | 10.1109/SC.2016.70 | citegraph row 102 | already carded; read in full this round |
| NXgraph | 10.1109/ICDE.2016.7498258 | citegraph row 139 | already carded; read in full this round |
| Locality exists in graph processing (Beamer) | 10.1109/IISWC.2015.12 | citegraph row 38 | already carded; read in full this round |
| A hybrid update strategy for I/O-efficient out-of-core graph processing (HUS-Graph) | 10.1109/TPDS.2020.2973143 | citegraph row 20 | pending (frontier): row/column update hybrid; semi-external, r1-ooc's scope first |
| MMap: fast billion-scale graph computation on a PC via memory mapping | IEEE BigData 2014 | citegraph row 398 | missing: the pro-mmap counter-view to DFOGraph's thrashing result; no open copy found (arXiv search, author pages) |
| The read-only semi-external model | 2021 | citegraph row 323 | pending (frontier): theory of the semi-external regime; may bound which kernels fit it |
| Analysis and optimization of the memory hierarchy for graph processing workloads | 10.1109/HPCA.2019.00051 | citegraph row 21 | pending (frontier): complements Beamer for E4/E5 |
| Heterogeneous memory subsystem for natural graph analytics | 10.1109/IISWC.2018.8573480 | citegraph row 75 | rejected: hardware proposal, no software technique for us |
| Hierarchical agglomerative graph clustering in poly-logarithmic depth (ParHAC) | NeurIPS 2022 | citegraph row 311 | pending (frontier, m9-13): already listed from TeraHAC |
| GraphCube: interconnection hierarchy-aware graph processing | 2024 | citegraph row 296 | pending (frontier): may bear on chiplet/NUMA hierarchy; abstract not read |
| Graphite: a NUMA-aware HPC system (MPI × X) | 2020 | citegraph row 239 | rejected: MPI-distributed; NUMA covered by Polymer, Malicevic |
| GraphGrind; Gemini | 10.1145/3079079.3079097; OSDI 2016 | citegraph row 100 (GraphGrind); Gemini is in the seed links | owned by r2-kernels; NUMA parts pending (frontier) |
| FAM-Graph; RDMA far memory; Survey of disaggregated memory (2026); GPU graph processing on CXL memory | rows 159, 215, 282, 87 | citegraph | pending (frontier): CXL/far memory, no decision before m9 |
| System evaluation of the Intel Optane byte-addressable NVM | 2019 | citegraph row 241 | rejected: discontinued hardware; gill-2020-optane covers the graph side |
| XPGraph; DGAP; NVGraph | rows 43, 302, 340 | citegraph | rejected: persistent-memory dynamic stores (r9-dynamic; Optane discontinued) |
| Replication-based fault-tolerance for large-scale graph processing (Imitator) | DSN 2014 | citegraph row 190 | rejected: distributed replication; our resume is one process |
| Pregel | 10.1145/1807167.1807184 | citegraph row 32 | accepted: card malewicz-2010-pregel (full; owner download 2026-11-30) |
| ShenTu; Scaling graph traversal to 281 trillion edges; XTree; 3-D partitioning | rows 4, 312, 219, 349 | citegraph | rejected: supercomputer communication; nothing transfers to one machine |
| One trillion edges (Facebook); GraM; Chaos; GraphD; ScaleG; Start late or finish early | rows 390, 389, 267, 53, 94, 50 | citegraph | rejected: distributed systems whose contribution is communication |
| Multithreaded asynchronous graph traversal for in-memory and semi-external memory | 10.1109/SC.2010.34 | citegraph row 25 | rejected here: semi-external traversal, r1-ooc's scope |
| Graphene; Load the edges you need; CLIP; Blaze; CAVE; LUMOS; Grafu; ACGraph; Gem; GraphSD; Redio; Wonderland; MultiLogVC; GraphMP; survey of out-of-core processing | rows 1, 2, 14, 10, 33, 351, 42, 203, 291, 315, 252, 363, 225, 49/80, 201 | citegraph | owned by r1-ooc (queue Scope); Wonderland, MultiLogVC, GraphSD stay in this area's frontier for the fully external regime |
| A large time-aware web graph (LAW) | 10.1145/1480506.1480511 | citegraph row 114 | pending (frontier, datasets) |
| What is Twitter; UF sparse matrix collection; WebGraph framework I | rows 85, 112, 40 | citegraph | rejected: datasets and codecs already used or owned by r5-storage |
| LDBC Graphalytics; GAP evaluation; Navigating the maze | rows 184, 121, 189 | citegraph | rejected here: benchmarking, owned by the measurement area |
| Big graphs: challenges and opportunities; Scalable graph processing frameworks taxonomy; Large-scale graph processing systems survey | rows 88, 22, 68 | citegraph | rejected: position papers and surveys with no new measurement |
| Making caches work; GPOP; propagation blocking; pull-based performant; reordering studies; Gorder | rows 7, 6, 101, 9, 27, 99, 186 | citegraph | rejected here: in-RAM kernel locality, owned by r2-kernels / r5-storage |
| Every GPU, FPGA, PIM, ReRAM and accelerator work (Gunrock, Graphicionado, GraphQ, GraphR, ScalaGraph, …) | many rows | citegraph | rejected: exclusion criterion (GPU-only or hardware) |
| Graph mining, GNN, dynamic and streaming systems (AutoMine, Dorylus, Terrace, Aspen, RisGraph, …) | many rows | citegraph | rejected: other areas' scope (r2, r9) |
| Distributed frameworks and partitioners (PowerLyra, PowerGraph, Mizan, Trinity, Gluon, HDRF, FENNEL, …) | many rows | citegraph | rejected: distributed; their single-machine parts are covered |
