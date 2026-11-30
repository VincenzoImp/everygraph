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
| PartitionedVC: partitioned external memory graph analytics for SSDs | arXiv:1905.04264 | web search "GraFBoost" (citer) | accepted: card matam-2019-partitionedvc (abstract) |
| Algorithms and data structures for external memory (Vitter) | 10.1561/0400000014 | seed (theory) | accepted: card vitter-2008-emalgorithms |
| TurboGraph++: a scalable and fast graph analytics system | 10.1145/3183713.3196915 | seed | missing (ACM DL; ResearchGate only) |
| Seraph: fully-external graph computation via on-demand processing | FAST 2024 | seed | carded by r1-ooc as yang-2024-seraph; §3.2–3.3 and Tables 2–3 read here for the m9-07 check |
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
| TrillionG: trillion-scale synthetic graph generator | 10.1145/3035918.3064014 | seed | missing (ACM DL) |
| An in-depth analysis of stochastic Kronecker graphs (Seshadhri et al.) | JACM 2013 | citation lead of chakrabarti-2004-rmat | pending (failure-mode query) |
| The ubiquity of large graphs and surprising challenges of graph processing | 10.14778/3164135.3164139 | seed | accepted: card sahu-2017-ubiquity |
| Scalability! But at what COST? | HotOS 2015 | seed | accepted: card mcsherry-2015-cost |
| Four degrees of separation | 10.1145/2380718.2380723 | seed | accepted: card backstrom-2012-fourdegrees |
| GBBS source (id width) | github ParAlg/gbbs @ dbd1dca | code reading | accepted: card gbbs-2026 |
| GAP source (id width) | github sbeamer/gapbs @ 941462c | code reading | accepted: card gapbs-2026 |
| Ligra source (id width) | github jshun/ligra @ 8763202 | code reading | rejected as a separate card: same macros as GBBS, cited in gbbs-2026 |
| webgraph-rs (id width) | crates.io webgraph 0.7.0 | code reading | carded by r5-storage as webgraph-rs-2026; `usize` ids noted in synthesis §4 |
| Everything you always wanted to know about multicore graph processing | ATC 2017 | seed | accepted: card malicevic-2017-multicore |
| NUMA-aware graph-structured analytics (Polymer) | 10.1145/2688500.2688507 | seed | missing (author host does not resolve; ACM DL) |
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
| Pregel | 10.1145/1807167.1807184 | seed | missing (ACM DL); checkpoint scheme known from citers |
| Build systems à la carte | 10.1145/3236774 | adjacent community (build systems) | accepted: card mokhov-2018-buildsystems |
| A higher order estimate of the optimum checkpoint interval (Daly) | 10.1016/j.future.2004.11.016 | seed (HPC) | accepted: card daly-2006-checkpoint (secondary); missing |
| A first order approximation to the optimum checkpoint interval (Young) | 10.1145/361147.361115 | backward from Daly | missing (ACM DL) |
| DMTCP: transparent checkpointing | 10.1109/IPDPS.2009.5161063 | adjacent community (HPC) | accepted: card ansel-2009-dmtcp (abstract; rejected technique) |
| TeraHAC: HAC of trillion-edge graphs | 10.1145/3617341 | seed | accepted: card dhulipala-2024-terahac |
| ParHAC / HAC in poly-logarithmic depth | NeurIPS 2022 | backward from TeraHAC | pending (frontier) |
| Distributed Louvain (Vite), IPDPS 2018 | 10.1109/IPDPS.2018.00098 | seed | rejected: distributed MPI; the HPEC preprint read in part runs Graph Challenge graphs far below our scale |
| Multilevel layouts at billion-edge scale; maps of web-scale graphs | — | m9-14 | pending (r4-maps covers layout; no web-scale map found in one search) |
| Citation-graph pass 1 (OpenAlex, 25 seeds, 2 hops) | citegraph/seeds.txt | tool | pending: OpenAlex budget spent (HTTP 429) |
