# r5-storage: queue

## Scope

- **Question.** For everything Everygraph is or plans to be in storage — the `.eg`
  container and its columns, the adjacency codec and compact tiers, vertex ids and
  orderings, ingest (decompression, parsing, id mapping, CSR build, transposition) and
  interop formats — what is the state of the art, and does it change a decision? The
  questions of AREAS.md § r5 and QUESTIONS.md apply, and the owner's emphasis on partial
  residency and gradual use of the memory budget.
- **Issues mapped to this area** (`plan/issues/`, labels `area:format`, `area:ingest`,
  `area:interop`): m1-09, m1-11, m1-13, m1-16, m1-17, m2-00, m2-01, m2-03, m2-05, m2-06,
  m2-07, m2-08, m2-09, m2-10, m2-11, m2-12, m2-13, m2-14, m2-15, m2-17, m2-20, m2-21,
  m2-22, m2-24, m2-25, m2-30, m2-32, m2-33, m2-34, m2-35, m2-36, m2-37, m3-28, m6-05,
  m7-06, m9-02, m9-04, m9-09. Not this area's literature: m2-30 (fuzzing, r7-trust), m9-02
  and m9-09 (integrations, r10-users), m9-04's dynamic structures (r9-dynamic; only the
  static-base-plus-segments format side is here), m2-35 (drive probe, r1-ooc).
- **Terms.** graph compression, adjacency list compression, compressed sparse row, integer
  compression, posting list compression, Stream VByte, VByte, Elias–Fano, bit packing,
  PFor, entropy coding, WebGraph, BV, Zuckerli, k²-tree, succinct graph, virtual nodes,
  grammar compression, rule-based graph compression, computing on compressed graphs,
  graph reordering, vertex ordering, locality, bisection, label propagation, degree
  sorting, graph loading, CSR construction, edge list parsing, CSV parsing, parallel
  gzip, minimal perfect hashing, id dictionary, transposition, columnar format, Parquet,
  Arrow, Lance, file format, graph container, dynamic graph storage, partial residency,
  hybrid representation. Adjacent communities: inverted-index compression (IR), sparse
  matrix storage (HPC), k-mer dictionaries (bioinformatics), columnar databases.
- **Inclusion.** Works with a technique and an evaluation that could change a storage,
  ordering, ingest or interop decision of Everygraph; specifications and code of formats
  and tools we interoperate with or compete against; reproductions and negative results.
- **Exclusion.** Distributed-only systems with nothing transferable; GPU-only formats
  (except for transferable ideas); lossy compression and graph summarization for
  visualization (r4-maps); learned graph embeddings; dynamic-graph structures beyond the
  segment design (r9-dynamic).
- **Scale.** Full survey (50+ works read in full where the literature exists).
- **Stopping rule.** Two search passes in a row with different query families and
  one-hop chasing from the five most relevant works find no new technique that matters
  for a decision, and the anti-echo-chamber checks of PROTOCOL.md pass; or the budget ends
  and the frontier below lists what was not expanded.
- **State at checkpoint 1.** 37 cards (16 papers read in full, the rest partial, code or
  docs). The second wave (bundles F–I below) is prepared but not run: the concurrent
  subagent limit of the session was reached when it was launched. The citation-graph pass
  is pending: the shared OpenAlex budget was spent; the coordinator runs it with a key.

## Candidates

Decisions: `accepted` (carded), `rejected: reason`, `pending`, `missing` (see missing.md).
"Found via": seed (AREAS.md or handoff), gap (earlier reviews), issue (plan), chase
(citation), search.

### Carded (accepted)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Laconic | 10.14778/3665844.3665852 | seed, gap | accepted (xu-2024-laconic) |
| CompressGraph | 10.1145/3588684 | seed, gap | accepted (chen-2023-compressgraph) |
| k²-trees, SPIRE 2009 | 10.1007/978-3-642-03784-9_3 | seed, gap | accepted (brisaboa-2009-k2trees) |
| Extended depth-first k²-trees | arXiv 2607.28136 | seed | accepted (carmona-2026-k2treedfs) |
| Besta–Hoefler survey | arXiv 1806.01799 | seed, gap | accepted (besta-2018-compressionsurvey) |
| WebGraph I | 10.1145/988672.988752 | seed, gap | accepted (boldi-2004-webgraph) |
| webgraph-rs code (for Cologni–Vigna) | github.com/vigna/webgraph-rs | seed | accepted (webgraph-rs-2026) |
| Roaring 2014/2016; run containers 2016; CRoaring 2018 | 10.1002/spe.2325; spe.2402; spe.2560 | seed, gap | accepted (chambi-2016-roaring, lemire-2016-roaring, lemire-2018-croaring) |
| Masked VByte | arXiv 1503.07387 | seed, gap | accepted (plaisance-2015-maskedvbyte) |
| SIMD compression and intersection | 10.1002/spe.2326 | seed, gap | accepted (lemire-2016-simdintersect) |
| FrontOrder | 10.1109/ICDE65448.2025.00258 | seed, gap | accepted, read in full 2026-12-01 (zhang-2025-frontorder; ICDE paper and PPoPP poster, one work) |
| Corder | 10.1109/TPDS.2021.3105323 | seed, gap | accepted, read in full 2026-12-01 (chen-2022-corder) |
| Rebo | 10.1109/IPDPS65963.2026.00088 | coverage gap | accepted, read in full 2026-12-01 (chen-2026-rebo) |
| GraphCSR | 10.14778/3749646.3749691 | coverage gap | accepted (gan-2025-graphcsr) |
| When is graph reordering an optimization? | 10.1109/IISWC.2018.8573478 | gap | accepted, read in full 2026-12-01 from the owner copy (balaji-2018-reordering) |
| Amortized cost in graph reordering | 10.1145/3733723.3733730 | gap | accepted, read in full 2026-12-01 (li-2025-amortized) |
| Vertex reordering empirical evaluation | 10.1109/IISWC50251.2020.00031 | gap | missing (barik-2020-vertexreordering, abstract card) |
| SoK: the faults in our graph benchmarks | arXiv 2404.00766 | chase (Balaji citers) | accepted (mehrotra-2024-graphbenchsok) |
| ParaGrapher; PG-Fuse | arXiv 2404.19735; 2507.00716 | seed, gap | accepted |
| PoTra | arXiv 2501.06872 | seed, gap | accepted (koohiesfahani-2025-potra) |
| rapidgzip | 10.1145/3588195.3592992 | seed, gap | accepted (knespel-2023-rapidgzip) |
| rapidgzip-core (Rust) | github.com/COMBINE-lab/rapidgzip-rust | search | accepted |
| pugz | arXiv 1905.07224 | search | accepted (kerbiriou-2019-pugz) |
| libdeflate; zlib-rs; ruzstd; zstd seekable; gzippy | code and docs | seed, search | accepted |
| GraphAr | arXiv 2312.09577 | seed | accepted (li-2025-graphar) |
| Icebug; icebug-format; LadybugDB icebug-disk reader | code | seed (handoff) | accepted |
| Arrow format; Parquet format | specs | seed | accepted |

### Second wave, prepared (pending; bundles in `/home/tux/graphlab/scratch/r5-storage-work/`)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Stream VByte | arXiv 1709.08990 | seed | pending (bundle F) |
| Ligra+ | 10.1109/DCC.2015.8 | seed | accepted (bundle F) |
| Zuckerli | arXiv 2009.01353 | seed | accepted (bundle F) |
| WebGraph: the next generation (is in Rust) | WWW'24 companion | seed | accepted (bundle F) |
| Pibiri–Venturini, inverted index compression | arXiv 1908.10598 | earlier report | accepted (bundle F) |
| Partitioned Elias–Fano | SIGIR 2014 | earlier report | accepted (bundle F) |
| SIMD-BP128 | arXiv 1209.2137 | earlier report | accepted (bundle F) |
| Log(Graph) | arXiv 2010.15879 | earlier report | accepted (bundle F) |
| GBBS compressed graphs | arXiv 1805.05208 | earlier report | accepted (bundle F) |
| Copy, predict, code the rest | arXiv 2605.21510 | earlier report | accepted (bundle F) |
| HNSW graph compression (CIKM'26) | arXiv 2610.37176 | earlier report | accepted (bundle F) |
| Graph compression by BFS (Apostolico–Drovandi) | Algorithms 2009 | chase (reader B) | accepted (bundle F) |
| TurboPFor | github.com/powturbo/TurboPFor-Integer-Compression | seed | accepted (bundle F) |
| BP, recursive graph bisection | arXiv 1602.08820 | seed | accepted (bundle G) |
| Faster BP; BP trade-offs; BP reproducibility | SIGIR 2021; TKDE 2022; ECIR 2019 | earlier report | accepted (bundle G) |
| LLP | arXiv 1011.5425 | seed | accepted (bundle G) |
| Rabbit Order | 10.1109/IPDPS.2016.110 | seed | accepted (bundle G) |
| Gorder; [Re] Gorder | 10.1145/2882903.2915220; ReScience C 2021 | seed | accepted (bundle G) |
| DBG | arXiv 2001.08448 | seed | accepted (bundle G) |
| Locality analysis of graph reordering | IISWC 2021 | earlier report | accepted (bundle G) |
| BOBA | arXiv 2306.10410 | seed | accepted (bundle G) |
| SlashBurn | TKDE 2014 | seed | accepted (bundle G) |
| Cagra | arXiv 1608.01362 | handoff | accepted (bundle G) |
| GoGraph; GraphBrew | arXiv 2407.14544; code | earlier report | accepted (bundle G) |
| csveee | PVLDB 19 | earlier report | accepted (bundle H) |
| simdjson; ParPaRaw; speculative CSV; Instant Loading | VLDB J. 2019; PVLDB 13; SIGMOD 2019; PVLDB 6 | earlier report | accepted (bundle H) |
| PIGO; GVEL; Ringo | IPDPSW 2021; arXiv 2311.14650; SIGMOD 2015 | earlier report | accepted (bundle H) |
| IPS4o; DovetailSort; parallel semisort | TOPC 2022; PPoPP 2024; SPAA 2023 | earlier report | accepted (bundle H) |
| PtrHash; PHast; PHastR; MPHF survey; PTHash-HEM | SEA 2025; arXiv 2504.17918; 2610.17833; 2506.06536; TKDE | earlier report, issue m2-07 | accepted (bundle H) |
| Lance encodings; columnar evaluation; F3; AnyBlox; BtrBlocks; FastLanes | arXiv 2504.15247; PVLDB 2024; SIGMOD 2025; PVLDB 18; SIGMOD 2023; PVLDB 16 | earlier report, issue m2-01, m2-10 | accepted (bundle I) |
| Vortex; Nimble | docs, code | earlier report | accepted (bundle I) |
| Kùzu | CIDR 2023 | earlier report | accepted (bundle I) |
| BYO; Terrace; Aspen; CPAM; GraphTango | PVLDB 17; SIGMOD 2021; PLDI 2019; PLDI 2022; arXiv 2212.11935 | seed | accepted (bundle I) |
| Revisiting in-memory dynamic graph storage; Sortledton; LSMGraph | SIGMOD 2025; PVLDB 2022; SIGMOD 2024 | coverage gap (m9-04 format side) | accepted (bundle I) |
| BLAKE3/Bao; PMTiles v3 | specs | issue m2-14 | accepted (bundle I) |

### Leads from the chases (pending unless stated)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Par-RCP, parallel randomized clique partitioning | 10.1109/tpds.2026.3743036 | chase (CompressGraph citers) | accepted, read in full 2026-12-01 (chavan-2026-parrcp); rejected for us: dense graphs, O(n²) input |
| Space-efficient compact representations for graph analytics | 10.1109/icde65448.2025.00255 | chase (CompressGraph citers) | accepted, read in full 2026-12-01 (yang-2025-compactrep) |
| Enabling efficient update on rule-based compressed graph | 10.1145/3786646 | chase | accepted, read in full 2026-12-01 (feng-2026-ruleupdate) |
| CompressGNN | 10.1145/3711896.3736888 | chase | rejected: GNN training, outside scope |
| C²graph | ICDE 2026 | chase | pending |
| Karande et al., speeding up algorithms on compressed web graphs | – | chase (Besta survey) | pending |
| Buehrer, Chellapilla, virtual-node compression | WSDM 2008 | chase (Besta survey) | pending |
| Hernández, Navarro, dense-subgraph compression | – | chase (Besta survey) | pending |
| Maneth, Peternek, grammar-based graph compression | – | chase (Besta survey) | pending |
| Culpepper, Moffat, HYB+M2 | TOIS 2010 | chase (reader B) | pending |
| Fariña et al., DFUDS k²-tree; Arroyuelo et al., parallel k²-tree RPQ | – | chase (Carmona refs) | pending |
| HisOrder | 10.1145/3711708.3723445 | chase (FrontOrder authors) | accepted, read in full 2026-12-01 (zhang-2025-hisorder); rejected for us |
| Graphago (SC'25); activity-aware preprocessing on SSD (TPDS 2026) | 10.1145/3712285.3759851 | chase | pending (r1-ooc overlap) |
| UWaterloo thesis 2026, locality for storage hierarchies of graph databases | uwspace | chase | pending (download returned HTML) |
| Hauck, High-performance graph processing, Heidelberg 2026 | archiv.ub.uni-heidelberg.de/volltextserver/38128 | chase | pending |
| Merkel et al., reordering for GNN training | arXiv 2409.11129 | chase | rejected: GNN training, outside scope |
| GVEL, Euro-Par 2024 Workshops version | 10.1007/978-3-031-90200-0_22 | chase | accepted (bundle H) |
| Sahu, arXiv 2502.13862 | arXiv 2502.13862 | search | rejected: abstract gives no load rates; revisit with H |
| Then et al., parallel graph loading | 10.1145/2960414.2960418 | chase | accepted, read in full 2026-12-01 (then-2016-loading) |
| WebGraph: the next generation (Rust load rates) | WWW'24 | chase (reader D) | pending (F) |
| LaganLighter random-memory benchmark | github | chase (reader D) | pending (as a method for a probe) |

### Leads from the card upgrade (reader E)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| ParaGrapher: A Parallel and Distributed Graph Loading Library for Large-Scale Compressed Graphs (IEEE BigData 2025, published short version of koohiesfahani-2024-paragrapher) | 10.1109/BigData66926.2025.11401782 | search (Crossref, published-version check) | pending (compare with arXiv v4) |
| Depth First Representations of k²-trees (SPIRE 2025, conference version of carmona-2026-k2treedfs) | 10.1007/978-3-032-05228-5_4 | search (Crossref, published-version check) | rejected: superseded by the carded journal extension |
| POSTER: Corder: cache-aware reordering for optimizing graph analytics (PPoPP 2021) | 10.1145/3437801.3441606 | search (Crossref) | rejected: 2-page poster; the TPDS paper was read in full (chen-2022-corder) |
| An Unequal Caching Strategy for Shared-Memory Graph Analytics (Syze, TPDS 2023) | 10.1109/TPDS.2022.3218885 | chase (chen-2026-rebo code, divide.hpp) | pending |
| Efficient document analytics on compressed data (TADOC, PVLDB 2018) | 10.14778/3236187.3236203 | chase (chen-2023-compressgraph §5) | pending |
| Compact representation of Web graphs with extended functionality (Brisaboa, Ladra, Navarro, Inf. Syst. 2014) | 10.1016/j.is.2013.08.003 | chase (journal version of brisaboa-2009-k2trees) | pending |
| Fast and Compact Web Graph Representations (Claude, Navarro, TWEB 2010) | 10.1145/1841909.1841913 | chase (carmona-2026-k2treedfs ref. [39]; brisaboa-2009 baseline) | pending |
| Codes for the World Wide Web (Boldi, Vigna, Internet Math. 2005) | 10.1080/15427951.2005.10129113 | chase (boldi-2004-webgraph, ζ codes) | pending (low) |
| The WebGraph framework II: codes for the World-Wide Web (DCC 2004) | 10.1109/DCC.2004.1281504 | chase (boldi-2004-webgraph) | pending (low) |
| A comparison of search times on compressed and uncompressed graphs (Granskog, Strigér) | none found (Crossref) | chase (besta-2018-compressionsurvey ref. [207]) | pending |
| Toward Greener Matrix Operations by Lossless Compressed Formats (Tosoni et al., IEEE Access 2025) | 10.1109/ACCESS.2025.3555119 | search (Crossref, Carmona co-authors) | pending |
| Parallel Transposition of Sparse Data Structures (Wang et al., ICS 2016) | 10.1145/2925426.2926291 | chase (koohiesfahani-2025-potra baselines) | pending |
| Exploiting in-Hub Temporal Locality in SpMV-based Graph Processing (ICPP 2021) | 10.1145/3472456.3472462 | search (Crossref, PoTra authors) | pending (low) |
| LOTUS (PPoPP 2022, triangle counting) | 10.1145/3503221.3508402 | search (Crossref, PoTra authors) | pending (low) |
| Dataset Announcement: MS-BioGraphs (IISWC 2023) | 10.1109/IISWC59245.2023.00029 | search (Crossref, ParaGrapher authors) | pending (low; datasets) |
| Traversing Large Compressed Graphs on GPUs (Gera, Kim, IPDPS 2023) | 10.1109/IPDPS54959.2023.00013 | search (Crossref, ParaGrapher query) | pending (low; GPU) |
| FuseIM: Fusing Probabilistic Traversals for Influence Maximization on Exascale Systems (ICS 2024) | 10.1145/3650200.3656621 | chase (barik-2020-vertexreordering citer) | pending (low) |
| Smooth Kronecker (GRADES-NDA 2020) | 10.1145/3398682.3399161 | search (Crossref, Mehrotra authors) | pending (low) |

### Leads from bundle F (codecs)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Stream VByte: Faster byte-oriented integer compression | 10.1016/j.ipl.2017.09.011 | seed (bundle F) | accepted |
| Decoding billions of integers per second through vectorization (SIMD-BP128) | 10.1002/spe.2203 | seed (bundle F) | accepted |
| TurboPFor (code) | github powturbo/TurboPFor-Integer-Compression | seed (bundle F) | accepted |
| Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+ | 10.1109/DCC.2015.8 | seed (bundle F) | accepted |
| Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable (GBBS) | 10.1145/3210377.3210414 | seed (bundle F) | accepted |
| Log(Graph): A Near-Optimal High-Performance Graph Representation | 10.1145/3243176.3243198 | seed (bundle F) | accepted |
| Zuckerli: A New Compressed Representation for Graphs | 10.1109/ACCESS.2020.3040673 | seed (bundle F) | accepted |
| WebGraph: The Next Generation (Is in Rust) | 10.1145/3589335.3651581 | seed (bundle F) | accepted |
| Copy, Predict, Code the Rest (Dubuisson) | arXiv:2605.21510 | seed (bundle F) | accepted |
| Graph Compression by BFS | 10.3390/a2031031 | seed (bundle F) | accepted |
| Techniques for Inverted Index Compression | 10.1145/3415148 | seed (bundle F) | accepted |
| Partitioned Elias-Fano Indexes | 10.1145/2600428.2609615 | seed (bundle F) | accepted |
| Lossless Compression of Proximity Graph Indexes for Efficient ANN Search | 10.1145/3799682.3840116 | seed (bundle F) | accepted |
| RISE: A Rust Library for Inverted Index Search Engines (CIKM 2026) | 10.1145/3799682.3840184 / arXiv:2606.07187 | chase (Stream VByte citers, S2) | pending (high: Rust codecs for sorted lists) |
| GPU-Native Compressed Neighbor Lists with a Space-Filling-Curve Data Layout (IPDPS 2026) | arXiv:2602.19873 | chase (Stream VByte citers, S2) | pending (medium; GPU, but neighbor-list codec) |
| LICO: SIMD-Aware Learned Inverted Index Compression (PACMMOD 2026) | 10.1145/3802079 | chase (Stream VByte citers, S2) | pending (medium) |
| SFVInt: Simple, Fast and Generic Variable-Length Integer Decoding using BMI (DaMoN 2024) | arXiv:2403.06898 | chase (Stream VByte citers, S2) | pending (low; scalar varint) |
| Apic: A Precomputation-Based Integer Compressor for OLTP Databases (DCC 2025) | 10.1109/DCC62719.2025.00038 | chase (Stream VByte citers, S2) | pending (low) |
| Forward Index Compression for Learned Sparse Retrieval (ECIR 2026) | arXiv:2602.05445 | chase (Stream VByte citers, S2) | rejected: sparse-vector forward index, not sorted id lists |
| GINGER: Spicing Up Graph-Based Vector Search | arXiv:2611.08306 | chase (Stream VByte and Ligra+ citers) | pending (low) |
| Vertex Encoding for Edge Nonexistence Determination With SIMD Acceleration (TKDE 2024) | 10.1109/TKDE.2024.3350919 | chase (Stream VByte citers) | pending (low; edge-test filter) |
| Efficient Immediate-Access Dynamic Indexing (IPM 2022) | arXiv:2211.06030 | chase (Stream VByte citers) | rejected: dynamic text index |
| SLOW5, Echtvar, nanopore signal compression, RapidGKC, BurstZ+, NFVDC, PIM-CACHE, STC (Stream VByte citers) | various | chase (Stream VByte citers) | rejected: other domains (genomics, networking, FPGA, text) |
| The FastLanes Compression Layout (PVLDB 16(9) 2023) | 10.14778/3598581.3598587 | search (Crossref, BP128 title query) | pending (medium; 1,024-value interleaved layout, portable without intrinsics) |
| PaC-trees: supporting parallel and compressed purely-functional collections (CPAM, PLDI 2022) | 10.1145/3519939.3523733 | chase (Ligra+ citers); local PDF read in part (abstract, §graph processing) | pending (r9-dynamic; byte-coded blocks of B=64–128 in trees; 1.3–2.6× smaller than Aspen) |
| CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers (PPoPP 2024) | 10.1145/3627535.3638492 | chase (Ligra+ citers) | pending (r9-dynamic) |
| Traversing Large Compressed Graphs on GPUs (IPDPS 2023) | 10.1109/IPDPS54959.2023.00013 | chase (Ligra+ citers) | pending (low; GPU) |
| Compressed In-memory Graphs for Accelerating GPU-based Analytics (IA3 2022) | 10.1109/IA356718.2022.00011 | chase (Ligra+ citers) | pending (low; GPU) |
| Computation-Friendly Compression of Matrices: Speeding up Linear and Boolean Algebra | arXiv:2610.35362 | chase (Ligra+ citers) | pending (medium) |
| Spruce (SIGMOD 2024), RapidStore (PVLDB 2025), Revisiting In-Memory Dynamic Graph Storage (SIGMOD 2025), DCSR (EDBT 2026) | 10.1145/3639282; 10.14778/3748191.3748217; 10.1145/3709720; 10.48786/edbt.2026.29 | chase (Ligra+ citers) | rejected: dynamic graph stores, area r9-dynamic |
| Graph Summarization: Compactness Meets Efficiency (SIGMOD 2024) | 10.1145/3654943 | chase (Ligra+ citers) | pending (low; lossy/lossless summaries) |
| Parallel Techniques for Compressing and Querying Massive Social Networks (IPDPSW 2023) | 10.1109/IPDPSW59300.2023.00140 | chase (Ligra+ citers) | pending (medium) |
| Speeding-Up Graph Algorithms via Parallel Randomized Clique Partitioning (TPDS 2026) | 10.1109/TPDS.2026.3743036 | chase (Ligra+ citers) | duplicate of the row above (chavan-2026-parrcp) |
| Lossless Compression of Vector IDs for Approximate Nearest Neighbor Search (Severo et al.) | arXiv:2501.10479 | chase (Zuckerli citers); PDF fetched to papers/r5-storage/2025-severo-vectorids.pdf, skimmed | pending (medium; ROC/REC orderless coding, offline graph setting) |
| Random Edge Coding: One-Shot Bits-Back Coding of Large Labeled Graphs | arXiv:2305.09705 | chase (Zuckerli citers) | pending (low; sequential archive only) |
| Compressing bipartite graphs with a dual reordering scheme | arXiv:2209.12062 | chase (Zuckerli citers) | pending (medium; bipartite graph in m1-16 census) |
| A k-Way Partitioning Framework for Compression on Social Networks (CSCI 2022) | 10.1109/CSCI58124.2022.00141 | chase (Zuckerli citers) | pending (low) |
| Pool Compression for Undirected Graphs (IEEE Access 2022) | 10.1109/ACCESS.2022.3179505 | chase (Zuckerli citers) | pending (low) |
| Space-Efficient Representation of Citation Datasets (JCDL 2024) | 10.1145/3677389.3702546 | chase (Zuckerli citers) | pending (low) |
| Streaming Right Multiplication over Grammar-Compressed Matrices (GPU) | arXiv:2607.24971 | chase (Zuckerli citers) | rejected: genotype matrices on GPU |
| On optimally partitioning variable-byte codes (Opt-VByte, Pibiri–Venturini, TKDE) | not resolved (search not run) | chase (pibiri-2020 §3) | pending (high; candidate row for the m1-16 census) |
| Clustered Elias-Fano Indexes (TOIS 2017) | 10.1145/3052773 | search (Crossref, PEF title query) | pending (low) |
| HyperFast (hyperbolic-embedding graph compression) | not resolved | chase (dubuisson-2026 baselines) | pending (low) |

### Leads from bundle G (orderings)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Rabbit Order: Just-in-Time Parallel Reordering for Fast Graph Analysis | 10.1109/IPDPS.2016.110 | seed (bundle G) | accepted (arai-2016-rabbitorder) |
| Layered Label Propagation | 10.1145/1963405.1963488 | seed (bundle G) | accepted (boldi-2011-llp) |
| SlashBurn: Graph Compression and Mining beyond Caveman Communities | 10.1109/TKDE.2014.2320716 | seed (bundle G) | accepted (lim-2014-slashburn) |
| Making Caches Work for Graph Analytics (Cagra) | 10.1109/BigData.2017.8257937 | seed (bundle G) | accepted (zhang-2017-cagra) |
| BOBA: A Parallel Lightweight Graph Reordering Algorithm | arXiv:2306.10410 | seed (bundle G) | accepted (drescher-2023-boba) |
| Fast Iterative Graph Computing with Updated Neighbor States (GoGraph) | 10.1109/ICDE60146.2024.00193 | seed (bundle G) | accepted (zhou-2024-gograph) |
| GraphBrew (code) | github UVA-LavaLab/GraphBrew | seed (bundle G) | accepted, code only (graphbrew-2026) |
| GoGraph: Accelerating Graph Processing Through Incremental Reordering (TKDE 2026) | 10.1109/TKDE.2025.3623928 | chase (Gorder citers, S2) | pending (medium; journal extension, incremental reorder for evolving graphs) |
| Algebraic Vertex Ordering of a Sparse Graph for Adjacency Access Locality and Graph Compression (HPEC 2024) | 10.1109/HPEC62836.2024.10938496 | chase (BP citers, S2) | pending (high; ordering for locality and compression together) |
| Space-Efficient Compact Representations for Graph Analytics (ICDE 2025) | 10.1109/ICDE65448.2025.00255 | chase (BP and Gorder citers, S2) | duplicate (yang-2025-compactrep, read in full) |
| Hyperbolic embeddings for graph compression | arXiv:2607.11379 | chase (BP citers, S2) | pending (medium) |
| Traversing Large Compressed Graphs on GPUs (IPDPS 2023) | 10.1109/IPDPS54959.2023.00013 | chase (BP citers, S2) | pending (medium; compressed traversal, reorder interplay) |
| C2graph: compression-collaboration for CPU-GPU weighted graph traversals (ICDE 2026) | 10.1109/ICDE65706.2026.00225 | chase (BP citers, S2) | pending (low; GPU) |
| On the Complexity of Fundamental Problems for DAG-Compressed Graphs | arXiv:2603.22063 | chase (BP citers, S2) | pending (low; theory) |
| Compact Representations of Geometric Bipartite Graphs via Weighted Biclique Covers (CIKM 2026) | 10.1145/3799682.3841049 | chase (BP citers, S2) | pending (low) |
| Graph Summarization: Compactness Meets Efficiency (SIGMOD 2024) | 10.1145/3654943 | chase (BP citers, S2) | pending (medium) |
| Tera-Scale Multilevel Graph Partitioning (IPDPS 2025) | 10.1109/IPDPS64566.2025.00033 | chase (BP citers, S2) | pending (low; partitioning, possible BP substrate) |
| A powerful reducing framework for accelerating set intersections over graphs (VLDBJ 2024) | 10.1007/s00778-024-00881-w | chase (BP and Gorder citers, S2) | pending (medium; triangles kernel and order) |
| HERO: hierarchical set partitioning and join for set intersection over graphs (SIGMOD 2024) | 10.1145/3639284 | chase (BP citers, S2) | pending (medium; triangles kernel) |
| Vertex Ordering for Exact Triangle Listing: Concave Geometry and Certified Rounding | arXiv:2610.24314 | chase (Gorder citers, S2) | pending (medium; triangles kernel order) |
| Bw-Graph: topology-aware tree with paged CSR (SIGMOD 2026) | 10.1145/3802025 | chase (Gorder citers, S2) | pending (medium; storage layout) |
| I/O-Efficient Graph Analytics on SSD via Activity-Aware Preprocessing (TPDS 2026); Graphago (SC 2025) | 10.1109/TPDS.2026.3732293; 10.1145/3712285.3759851 | chase (Gorder citers, S2) | pending (medium; reorder for out-of-core, area r1-ooc) |
| High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation (TOS 2026); ATC 2024 version | 10.1145/3829357 | chase (Gorder citers, S2) | pending (low here; route to r1-ooc) |
| Locality-Aware Cache Replacement Policy for Graph Traversals (PVLDB 2025) | 10.14778/3746405.3746413 | chase (Gorder citers, S2) | pending (medium) |
| Practically Tackling Memory Bottlenecks of Graph-Processing Workloads (IPDPS 2024) | 10.1109/IPDPS57955.2024.00096 | chase (Rabbit and Gorder citers, S2) | pending (medium) |
| HisOrder: A Historical Frontier-Aware Graph Reordering for Efficient BFS | 10.1145/3711708.3723445 | chase (Rabbit and Gorder citers, S2) | duplicate (zhang-2025-hisorder) |
| Amortized Cost in Graph Reordering: Why BFS Ordering Deserves More Attention | 10.1145/3733723.3733730 | chase (Gorder citers, S2) | duplicate (li-2025-amortized, read in full) |
| A Survey of Graph Pre-processing Methods: From Algorithmic to Hardware Perspectives | arXiv:2309.07581 | chase (Rabbit and Gorder citers, S2); arXiv negative query | pending (medium; survey for anti-echo check) |
| Community-based Matrix Reordering for Sparse Linear Algebra Optimization (ISPASS 2023) | 10.1109/ISPASS57527.2023.00029 | chase (Rabbit and Gorder citers, S2) | pending (medium; Rabbit evaluated on SpMV) |
| Groot: Graph-Centric Row Reordering with Tree for SpMM on Tensor Cores (EuroSys 2025) | 10.1145/3689031.3717460 | chase (Rabbit and Gorder citers, S2) | rejected: GPU tensor-core SpMM |
| Can Graph Reordering Speed Up Graph Neural Network Training? (PVLDB 2024) | 10.14778/3705829.3705846 | chase (Rabbit and Gorder citers); arXiv negative query | rejected: GNN training, outside scope (also arXiv 2409.11129, already rejected) |
| CR2: Community-aware Compressed Regular Representation for GPU graph processing (ICPP 2024) | 10.1145/3673038.3673056 | chase (Rabbit and Gorder citers, S2) | pending (low; GPU, but community order plus compression) |
| Hypergraph-based locality-enhancing methods for graph operations (IJHPCA 2023) | 10.1177/10943420231214532 | chase (Rabbit and Gorder citers, S2) | pending (low) |
| Visually Comparing Graph Vertex Ordering Algorithms (JBCS 2025) | arXiv:2510.19009 | chase (Gorder citers, S2) | rejected: visual comparison, no size or kernel data expected |
| Clustering-based Graph Numbering using Execution Traces (ARIMA 2025, 2026) | 10.46298/arima.13538 | chase (Rabbit and Gorder citers, S2) | pending (low) |
| Topology Survives Shuffling: Memory Access Prediction for Graph Analytics | arXiv:2610.39477 | chase (Gorder citers, S2) | rejected: hardware prefetching |
| On Optimizing Locality of Graph Transposition on Modern Architectures | arXiv:2501.06872 | chase (Rabbit citers, S2) | pending (local copy papers/storage/2025-esfahani-transposition.pdf; ingest area) |
| Locality-based Graph Reordering for Processing Speed-Ups and Impact of Diameter (Satav et al.) | arXiv:2111.12281 | arXiv negative query | pending (medium; not the IISWC 2021 locality paper) |
| Fast and Efficient Parallel BFS with Power-law Graph Transformation | arXiv:2012.10026 | arXiv negative query | pending (low) |
| Learned-sparse-retrieval and inverted-index BP citers (2023–2026, ~25 works: superblock pruning, Seismic, abc index, RISE, etc.) | various | chase (BP citers, S2) | rejected: inverted-index retrieval, outside r5-storage except as BP speed evidence |
| GNN, SpMM/SpMV-on-GPU, accelerator and ANN-index citers of Rabbit and Gorder (2023–2026, ~80 works) | various | chase (Rabbit and Gorder citers, S2) | rejected: GPU kernels, GNN, hardware or ANN indexes, outside scope |
| Forward chase of BP, Rabbit and Gorder in OpenAlex | n/a | OpenAlex budget spent | pending (OpenAlex not run, budget rule 2026-11-30; S2 used instead) |
| Compressing Graphs and Indexes with Recursive Graph Bisection (KDD 2016) | 10.1145/2939672.2939862 | seed (bundle G) | accepted (dhulipala-2016-bp) |
| Compressing Inverted Indexes with Recursive Graph Bisection: A Reproducibility Study (ECIR 2019) | 10.1007/978-3-030-15712-8_22 | seed (bundle G) | accepted (mackenzie-2019-bpreproducibility) |
| Faster Index Reordering with Bipartite Graph Partitioning (SIGIR 2021) | 10.1145/3404835.3462991 | seed (bundle G) | accepted (mackenzie-2021-fasterbp) |
| Tradeoff Options for Bipartite Graph Partitioning (TKDE 2022) | 10.1109/TKDE.2022.3208902 | seed (bundle G) | accepted (mackenzie-2022-bptradeoffs) |
| Document reordering for faster intersection (Wang, Suel; PVLDB 12(5) 2019) | PVLDB 12(5):475–487 | backward (BP ECIR/SIGIR/TKDE refs) | pending (medium; BP-family objective for intersection speed, swap cycles) |
| On compressing social networks (Chierichetti et al.; KDD 2009) | KDD 2009 pp. 219–228 | backward (dhulipala-2016-bp ref [13]) | pending (medium; MLogA model, shingle order) |
| Multiscale approach for the network compression-friendly ordering (Safro, Temkin; J. Discrete Algorithms 9(2) 2011) | JDA 9(2):190–202 | backward (dhulipala-2016-bp Table 2: beats BP on web-Google) | pending (low) |
| Computing an optimal orientation of a balanced decomposition tree for linear arrangement problems (Bar-Yehuda et al.; JGAA 5(4) 2001) | JGAA 5(4) | backward (dhulipala-2016-bp §6, open post-pass) | pending (low) |
| Social Hash: an assignment framework for optimizing distributed systems operations on social networks (Shalita et al.; NSDI 2016) | NSDI 2016 | backward (dhulipala-2016-bp ref [1]) | pending (low; distributed BP framework) |
| Local modeling for WebGraph compression (Anh, Moffat; DCC 2010) | DCC 2010 p. 519 | backward (mackenzie-2022-bptradeoffs ref [27]) | pending (low) |
| Hybrid compression of inverted lists for reordered document collections (Arroyuelo et al.; IP&M 54(6) 2018) | IP&M 54(6):1308–1324 | backward (mackenzie-2021-fasterbp ref [1]) | pending (low; codec choice after reordering) |
| Practically efficient array initialization (Fredriksson, Kilpeläinen; SPE 46(4) 2016) | SPE 46(4):435–467 | backward (mackenzie-2019-bpreproducibility ref [13]) | pending (low; O(1)-clear arrays for BP memory) |
| Citers 2023–2026 of BP / Mackenzie BP papers | — | forward chase | pending (parent G runs the chase; OpenAlex budget spent) |
| Speedup Graph Processing by Graph Ordering (Gorder, SIGMOD 2016) | 10.1145/2882903.2915220 | seed (bundle G) | accepted (wei-2016-gorder) |
| [Re] Speedup Graph Processing by Graph Ordering (ReScience C 7(1) 2021) | 10.5281/zenodo.4836230 | seed (bundle G) | accepted (lecuyer-2021-gorderreplication) |
| A Closer Look at Lightweight Graph Reordering (DBG, IISWC 2019) | 10.1109/IISWC47752.2019.9041948 | seed (bundle G) | accepted (faldu-2019-dbg) |
| Locality Analysis of Graph Reordering Algorithms (IISWC 2021) | 10.1109/IISWC53511.2021.00020 | seed (bundle G) | accepted (koohiesfahani-2021-localityanalysis) |
| How do graph relabeling algorithms improve memory locality? (Koohi Esfahani et al., ISPASS 2021, pp. 84–86) | ISPASS 2021 | backward (koohiesfahani-2021-localityanalysis ref [31]) | pending (low; 3-page precursor) |
| Domain-specialized cache management for graph analytics (GRASP; Faldu, Diamond, Grot; HPCA 2020) | HPCA 2020 | backward (faldu-2019-dbg ref [44]) | pending (low; hardware) |
| Exploiting locality in graph analytics through hardware-accelerated traversal scheduling (BDFS; Mukkara et al.; MICRO 2018) | MICRO 2018 | backward (faldu-2019-dbg ref [37]; locality analysis) | pending (medium; traversal order instead of relabelling) |
| The More the Merrier: Efficient Multi-Source Graph Traversal (Then et al.; PVLDB 2014) | 10.14778/2735496.2735507 | backward (wei-2016-gorder; lecuyer) | rejected: kernel technique (MS-BFS), r2/r3 area not storage |
| Streaming graph partitioning for large distributed graphs (LDG; Stanton, Kliot; KDD 2012) | KDD 2012 | backward (wei-2016-gorder) | rejected: distributed partitioning; poor as an order in both Gorder papers |
| Locality-based Graph Reordering for Processing Speed-Ups and Impact of Diameter (Satav et al.) | arXiv:2111.12281 | id given in the task for the locality paper; resolves to this work | pending (low; found by error, not read) |
| Citers 2023–2026 of Gorder / DBG / locality analysis | — | forward chase | pending (parent G; OpenAlex budget spent) |

### Leads from bundle I (containers, columns, graph stores)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Lance: Efficient Random Access in Columnar Storage through Adaptive Structural Encodings | arXiv:2504.15247 | assigned | accepted (pace-2025-lance) |
| An Empirical Evaluation of Columnar Storage Formats | 10.14778/3626292.3626298 | assigned | accepted (zeng-2023-columnar) |
| F3: The Open-Source Data File Format for the Future | 10.1145/3749163 | assigned | accepted (zeng-2025-f3) |
| AnyBlox: A Framework for Self-Decoding Datasets | 10.14778/3749646.3749672 | assigned | accepted (gienieczko-2025-anyblox) |
| Towards Functional Decomposition of Storage Formats (Prammer et al., CIDR 2025) | https://db.cs.cmu.edu/papers/2025/p19-prammer.pdf | Lance ref [26]; F3 ref [72] | pending |
| Rottnest: Indexing Data Lakes for Search (Wang et al. 2025) | none (submitted) | Lance ref [31] | rejected: search indexes over data lakes, not container or columns |
| Bullion: A Column Store for Machine Learning | arXiv:2404.08901 | Lance ref [21]; F3 ref [64] | rejected: ML wide-table/sparse-feature encodings; no bearing on .eg |
| The Five-Minute Rule for the Cloud: Caching in Analytics Systems (Duwe et al., CIDR 2025) | none | Lance ref [10] | rejected: cloud caching economics |
| Procella: unifying serving and analytical data at YouTube | 10.14778/3352063.3352121 | Lance ref [6] | pending |
| Exploiting Cloud Object Storage for High-Performance Analytics | 10.14778/3611479.3611486 | Lance ref [9] | rejected: S3 I/O; Everygraph is local-first |
| BtrBlocks: Efficient Columnar Compression for Data Lakes | 10.1145/3589263 | Lance ref [17] | pending (other part fetched records: I-api/cr-btrblocks.json) |
| The FastLanes Compression Layout | 10.14778/3598581.3598587 | Lance ref [2] | pending (other part) |
| ALP: Adaptive Lossless floating-Point Compression | 10.1145/3626717 | Lance ref [3] | pending |
| Querying Parquet with Millisecond Latency (Lamb, Taylor-Davies 2022, blog) | https://arrow.apache.org/blog/2022/12/26/querying-parquet-with-millisecond-latency/ | Lance ref [19] | rejected: blog on page index, covered by parquet-2026-format |
| Lance v2: A columnar container format for modern data (blog 2024) | https://blog.lancedb.com/lance-v2/ | Lance ref [20] | pending |
| Nimble file format (code) | https://github.com/facebookincubator/nimble | Lance ref [25] | rejected: code only, C++ |
| Vortex (code) | https://github.com/spiraldb/vortex | Lance ref [29]; F3; AnyBlox | pending |
| Hybrid Product Search Without the Copy: ... Served Directly from a Data Lake | arXiv:2611.11031 | S2 citers of Lance | rejected: retrieval application |
| Rethinking Video Storage for AI Training: Breaking Cross-Frame Dependencies for Efficient Random Access | arXiv:2610.33079 | S2 citers of Lance | rejected: video data |
| OptFSST: Optimized FSST String Compression | arXiv:2607.11271 | S2 citers of Lance | rejected: string compression; .eg strings are dictionary + raw |
| LayoutBench: Performance Benchmarking of Cloud Storage Layouts for Multimedia Data | 10.1145/3805621.3807610 | S2 citers of Lance | rejected: multimedia on cloud storage |
| RAGPerf: An End-to-End Benchmarking Framework for RAG Systems | arXiv:2603.10765 | S2 citers of Lance | rejected: off topic |
| PystachIO: Efficient Distributed GPU Query Processing with PyTorch | arXiv:2512.02862 | S2 citers of Lance | rejected: distributed GPU |
| Magnus: A Holistic Approach to Data Management for Large-Scale ML Workloads | 10.14778/3750601.3750620 | S2 citers of Lance | pending (ML data lake; might discuss file layout) |
| QStore: Quantization-Aware Compressed Model Storage | arXiv:2505.04081 | S2 citers of Lance | rejected: model weights |
| Research on storage optimization for efficient training of large language models | 10.1007/s11280-025-01367-7 | S2 citers of Lance | rejected: LLM training I/O |
| SilverTorch; rerankers; stable-worldmodel; Hyrax; weather workbench; stellar spectra; CytoTable | see A-s2-lance-citations.json | S2 citers of Lance | rejected: application users of Lance |
| An Analysis of Data Corruption in the Storage Stack | 10.1145/1416944.1416947 (FAST '08 copy) | failure query (Crossref) | accepted (bairavasundaram-2008-corruption) |
| Understanding Silent Data Corruptions in a Large Production CPU Population | 10.1145/3600006.3613149 | failure query (Crossref) | pending (CPU SDC corrupts data before hashing) |
| Silent Data Corruptions at Scale (Dixit et al., Meta) | arXiv:2102.11245 | known lead, cited in bairavasundaram card (not fetched) | pending |
| Revisiting CPU Silent Data Corruptions in Modern Datacenters | 10.1145/3799406 | failure query (Crossref) | pending |
| Veritas - Demystifying Silent Data Corruptions (HPCA 2025) | 10.1109/hpca61900.2025.00012 | failure query (Crossref) | rejected: microarchitecture modelling |
| SENTRY: Silent Data Corruption Detection in Deterministic Database Systems | 10.2139/ssrn.6018559 | failure query (Crossref) | pending (preprint; deterministic DB angle) |
| A STUDY ON CONFIGURATION BUGS AND DEPENDENCIES IN FILE SYSTEMS | 10.31274/cc-20240624-91 | failure query (Crossref, parquet terms) | rejected: config bugs, not format |
| Spatial parquet | 10.1145/3557915.3561038 | failure query (Crossref, parquet terms) | rejected: geometry encoding |
| FlipBack; PEPPA-X; nZDC; MPI SDC detection; GPU SDC; CNN SDC recovery | see A-crossref-search-sdc.json | failure query (Crossref) | rejected: HPC/CPU fault tolerance, not storage formats |
| BamHash: a checksum program for verifying the integrity of sequence data | 10.1101/015867 | failure query (Crossref) | rejected: whole-file checksum tool |
| IRON File Systems (Prabhakaran et al., SOSP 2005) | not fetched | Bairavasundaram ref [15] | pending |
| End-to-end Data Integrity for File Systems: A ZFS Case Study (FAST 2010) | not fetched | known lead | pending |
| Semantic Scholar search "silent data corruption file format" | - | failure query | pending (429) |
| arXiv search abs:"silent data corruption" AND storage/file/checksum | - | failure query | pending (429) |
| Parquet implementation bug studies (format bugs) | - | failure query | missing: no study found via Crossref; S2/arXiv searches pending |
| BtrBlocks: Efficient Columnar Compression for Data Lakes | 10.1145/3589263 | seed (bundle I) | accepted (kuschewski-2023-btrblocks) |
| The FastLanes Compression Layout | 10.14778/3598581.3598587 | seed (bundle I) | accepted (afroozeh-2023-fastlanes) |
| Vortex (software) | github.com/vortex-data/vortex | seed (bundle I) | accepted (vortex-2026) |
| Nimble (software) | github.com/facebookincubator/nimble | seed (bundle I) | accepted (nimble-2026) |
| The FastLanes File Format | 10.14778/3749646.3749718 | S2 citers of BtrBlocks | accepted (afroozeh-2025-fastlanesfile) |
| ALP: Adaptive Lossless floating-Point Compression | 10.1145/3626717 | S2 citers of BtrBlocks | pending |
| Data formats in analytical DBMSs: performance trade-offs and future directions | 10.1007/s00778-025-00911-1 | S2 citers of BtrBlocks | pending |
| Pcodec: Better Compression for Numerical Sequences | arXiv:2502.06112 | S2 citers of BtrBlocks | pending |
| Can Delta Compete with Frame-of-Reference for Lightweight Integer Compression? | VLDB workshops 2024 | S2 citers of BtrBlocks | pending |
| Towards Functional Decomposition of Storage Formats | CIDR 2025 | S2 citers of BtrBlocks | pending |
| Virtual: Compressing Data Lake Files | 10.48786/edbt.2025.90 | S2 citers of BtrBlocks | pending |
| Bullion: A Column Store for Machine Learning | arXiv:2404.08901 | S2 citers of BtrBlocks | pending |
| NULLS!: Revisiting Null Representation in Modern Columnar Formats | 10.1145/3662010.3663452 | S2 citers of BtrBlocks | rejected: null layout for SQL engines; .eg columns follow Arrow validity |
| Accelerating GPU Data Processing using FastLanes Compression | 10.1145/3662010.3663450 | S2 citers of BtrBlocks | rejected: GPU not required by Everygraph |
| G-ALP: Rethinking Light-weight Encodings for GPUs | 10.1145/3736227.3736242 | S2 citers of BtrBlocks | rejected: GPU |
| When Is a Columnar Scan Bandwidth-Bound? A Decode-Throughput Law | arXiv:2606.22423 | S2 citers of BtrBlocks | pending |
| Beyond Compression: A Comprehensive Evaluation of Lossless Floating-Point Compression | 10.14778/3749646.3749701 | S2 citers of BtrBlocks | pending |
| Storage-Level Pitfalls in Time-Series Database Engines: When Compression Hurts and Why | no id in S2 | S2 citers of BtrBlocks | pending |
| Corra / Lightweight Correlation-Aware Table Compression | arXiv:2403.17229, arXiv:2410.14066 | S2 citers of BtrBlocks | rejected: multi-column correlation of relational tables; graph columns are few |
| Remaining 70 BtrBlocks citers (floating-point time series, LLM storage, GPU, HTAP engines) | s2-btrblocks-citers.json | S2 citers of BtrBlocks | rejected: off-topic for .eg (floats in time series, GPU, ML model storage) |
| CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers | 10.1145/3627535.3638492 | BYO reference [83] (Crossref) | accepted (wheatman-2024-cpma) |
| Batch-Parallel Compressed Sparse Row: A Locality-Optimized Dynamic-Graph Representation | 10.1109/HPEC62836.2024.10938461 | BYO citer (Semantic Scholar) | missing: S2 status CLOSED, IEEE paywall; no arXiv found (arXiv API 429) |
| Enabling Efficient Update on Rule-Based Compressed Graph | 10.1145/3786646 | BYO citer (Semantic Scholar) | duplicate (feng-2026-ruleupdate, read in full 2026-12-01) |
| DCSR: A Fast Data Structure with Leaf-Oriented Locks for Streaming Graph Processing | 10.48786/edbt.2026.29 | BYO citer (Semantic Scholar) | pending (EDBT open proceedings; mutable in-memory store, lower priority) |
| A Comprehensive Survey on Dynamic Graph Processing: Storage and Analytics | 10.1109/TKDE.2026.3667713 | BYO citer (Semantic Scholar) | pending (IEEE, likely closed) |
| Evaluating Hash Tables for Complex Graph Algorithms (SSCAD 2026) | 10.5753/sscad.2026.34993 | BYO citer (Semantic Scholar) | rejected: hash tables for community detection, not storage format |
| Efficient discovery of arbitrary cycles in large-scale networks | 10.1007/s00778-026-00994-4 | BYO citer (Semantic Scholar) | rejected: algorithm, not format |
| X-Wim: Massive Parallelization of Weighted Matching in Bipartite Graphs | 10.14778/3828612.3828621 | BYO citer (Semantic Scholar) | rejected: algorithm |
| Scalable Graph Algorithms on Distributed UpDown Accelerators | 10.1109/HPEC67600.2025.11196373 | BYO citer (Semantic Scholar) | rejected: hardware, distributed |
| Fine-Grained Parallel Graph Algorithms Can Be Both Fast and Scalable | arXiv:2507.00949 | BYO citer (Semantic Scholar) | rejected for r5: kernels area |
| Parallel Contraction Hierarchies Can Be Efficient and Scalable | 10.1145/3721145.3725744 | BYO citer (Semantic Scholar) | rejected: algorithm |
| MV-IVF: Multi-Vector Retrieval via Multi-Vector Clustering | arXiv:2611.09040 | BYO citer (Semantic Scholar) | rejected: off topic |
| CommonGraph: Graph Analytics on Evolving Data | 10.1145/3575693.3575713 | BYO reference [9] (Crossref) | rejected: carded by r9-dynamic (afarin-2023-commongraph) |
| VCSR: Mutable CSR Graph Format Using Vertex-Centric Packed Memory Array | 10.1109/CCGrid54584.2022.00016 | BYO reference [10] | pending (gapped CSR; Terrace/CPMA already cover the space cost) |
| DGAP: Efficient Dynamic Graph Analysis on Persistent Memory | SC 2023 (no DOI in Crossref ref) | BYO reference [47] | pending (persistent mutable CSR; relevant to on-disk updates) |
| A fast data structure for dynamic graphs based on hash-indexed adjacency blocks (DHB) | SEA 2022 | BYO reference [79] | pending |
| Streaming sparse graphs using efficient dynamic sets (SSTGraph) | BigData 2021 | BYO reference [82] | pending |
| Columnar Storage and List-based Processing for Graph Database Management Systems | 10.14778/3476249.3476297 | Kùzu reference [12]; Crossref search | pending (decision-relevant for (b) property columns) |
| Kùzu: A Database Management System For "Beyond Relational" Workloads | 10.1145/3631504.3631514 | Crossref search for Kùzu | pending |
| A+ Indexes: Tunable and Space-Efficient Adjacency Lists in GDBMSs | 10.1109/ICDE51399.2021.00130 | Kùzu reference [18]; Crossref search | pending |
| LLAMA: Efficient graph analytics using large multiversioned arrays | ICDE 2015 | Aspen and BYO reference | pending (closest prior art to base + delta snapshots) |
| GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis | arXiv:2212.11935 / 10.1007/s10766-024-00768-x | task list | accepted (ahmed-2022-graphtango) |
| Revisiting the Design of In-Memory Dynamic Graph Storage | 10.1145/3709720 | task list | accepted (su-2025-revisiting) |
| Sortledton: a Universal, Transactional Graph Data Structure | 10.14778/3514061.3514065 | task list | accepted (fuchs-2022-sortledton) |
| LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR | 10.1145/3698818 | task list | accepted (yu-2024-lsmgraph) |
| BLAKE3: one function, fast everywhere (spec) | github BLAKE3-team/BLAKE3-specs @ ac784c9 | task list | accepted (oconnor-2021-blake3) |
| Bao verified streaming spec and crate | github oconnor663/bao @ 3466bb3 | task list | accepted (bao-2025) |
| PMTiles v3 specification | github protomaps/PMTiles @ aec8fa1 | task list | accepted (pmtiles-2026) |
| GraphTango journal version (IJPP 52(3) 2024) | 10.1007/s10766-024-00768-x | Semantic Scholar record | pending (not read; arXiv v1 carded) |
| bao-tree crate (chunk groups, iroh) | crates.io bao-tree | BLAKE3 hazmat / Bao leads | pending |
| Teseo and the Analysis of Structural Dynamic Graphs | PVLDB 14(6) 2021 | refs of su-2025, fuchs-2022 | pending |
| Low-latency graph streaming using compressed purely-functional trees (Aspen) | PLDI 2019 | refs of su-2025 | pending |
| LLAMA: Efficient graph analytics using large multiversioned arrays | ICDE 2015 | refs of yu-2024, fuchs-2022 | pending |
| Spruce (vertex-grained edge blocks) | SIGMOD 2024, ref [74] of yu-2024 | refs of yu-2024 | pending |
| Chucky / SlimDB level-locating filters | refs [30],[66] of yu-2024 | refs of yu-2024 | pending |
| SAGA-Bench | ISPASS 2020 | refs of ahmed-2022 | rejected: benchmark of in-memory formats; no format content |
| Sufficient conditions for sound tree and sequential hashing modes | ePrint 2009/210 | Bao spec | rejected: security theory, no format decision depends on it |
| Citers of su-2025, yu-2024, fuchs-2022 (2025-2026) | - | citation chase | pending (OpenAlex budget spent; arXiv API and S2 returned 429) |

### Leads from bundle H (ingest, ids, parsing)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| One Pass to Parse Them All: Fused Parallel CSV Processing | 10.14778/3836663.3836710 | assigned | accepted (ellmann-2026-csveee) |
| Parsing gigabytes of JSON per second | 10.1007/s00778-019-00578-5 | assigned | accepted (langdale-2019-simdjson) |
| ParPaRaw: Massively Parallel Parsing of Delimiter-Separated Raw Data | 10.14778/3377369.3377372 | assigned | accepted (stehle-2020-parparaw) |
| Speculative Distributed CSV Data Parsing for Big Data Analytics | 10.1145/3299869.3319898 | assigned | accepted (ge-2019-speculativecsv) |
| Instant loading for main memory databases | 10.14778/2556549.2556555 | assigned | accepted (muehlbauer-2013-instantloading) |
| Number parsing at a gigabyte per second (Lemire) | SPE 2021 | simdjson lineage | pending (medium: float weight columns in m2-05) |
| Data-parallel finite-state machines (Mytkowicz et al.) | ASPLOS 2014 | simdjson ref [22] | pending (medium: CPU enumerative FSM, exact chunk state) |
| Are you sure you want to use mmap in your DBMS? (Crotty, Leis, Pavlo) | CIDR 2022 | csveee ref [1] | pending (medium: ByteSource mmap vs read at many threads) |
| DBMS data loading: an analysis on modern hardware (Dziedzic et al.) | ADMS 2016 | ParPaRaw ref [14] | pending (medium: loading is CPU-bound) |
| ParaText (two-pass parallel CSV, code) | github wiseio/paratext | Ge §3.2 | pending (medium: reference two-pass implementation) |
| DuckDB CSV reader speculation (source) | duckdb/duckdb | csveee §3.1 fn 4 | pending (medium: schema-oracle speculation in practice) |
| Fast CSV loading using GPUs and RDMA (Kumaigorodski et al.) | BTW 2021 | csveee ref [5] | pending (low: GPU) |
| Wrangling messy CSV files (van den Burg et al.) | DMKD 33(6) 2019 | csveee ref [18] | pending (low: dialect detection for m2-05) |
| Multi-hypothesis CSV parsing (Döhmen et al.) | SSDBM 2017 | csveee ref [3] | pending (low: dialect detection) |
| Validating UTF-8 in less than one instruction per byte (Keiser, Lemire) | SPE 2021 | simdjson lineage | pending (low) |
| Mison: a fast JSON parser for data analytics | PVLDB 10(10) 2017 | simdjson/Ge refs | pending (low) |
| Sparser (Palkar et al.) | PVLDB 11(11) 2018 | simdjson/Ge refs | pending (low) |
| simd-json (Rust port) | crates.io simd-json 0.19.0 | crates.io | rejected: JSON only; noted in langdale-2019-simdjson |
| PIGO: A Parallel Graph Input/Output Library | 10.1109/IPDPSW52791.2021.00050 | assigned (bundle H) | accepted (gabert-2021-pigo) |
| GVEL: Fast Graph Loading in Edgelist and CSR Formats | 10.1007/978-3-031-90200-0_22 / arXiv:2311.14650 | assigned (bundle H) | accepted (sahu-2025-gvel) |
| Ringo: Interactive Graph Analytics on Big-Memory Machines | 10.1145/2723372.2735369 | assigned (bundle H) | accepted (perez-2015-ringo) |
| GVEL, published Euro-Par 2024 W chapter (Sahu, Kothapalli) | 10.1007/978-3-031-90200-0_22 | Crossref search | pending (low: check differences from arXiv v5 read) |
| Citers of PIGO (Crossref count 2) and GVEL | 10.1109/IPDPSW52791.2021.00050 | Crossref | pending (medium: S2 returned 429; look for 2022-2026 parallel text-to-CSR loaders) |
| GVE-Leiden (Sahu), mislabelled in graphbrew-2026 card as the GVEL PDF | arXiv:2312.13936 (not verified) | graphbrew-2026 card | pending (low: fix the card's pointer) |
| SNAP TTable::LoadSSPar parallel TSV loader | snap-core/table.cpp:507 | SNAP code | pending (low: only if a SNAP text-rate is needed) |
| Engineering In-place (Shared-memory) Sorting Algorithms (IPS4o/IPS2Ra) | 10.1145/3505286 | assigned | accepted (axtmann-2022-ips4o) |
| Parallel Integer Sort: Theory and Practice (DovetailSort) | 10.1145/3627535.3638483 | assigned | accepted (dong-2024-dovetailsort) |
| High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems | 10.1145/3558481.3591071 | assigned | accepted (dong-2023-semisort) |
| A Top-Down Parallel Semisort | 10.1145/2755573.2755597 | assigned | accepted (gu-2015-semisort) |
| Theoretically-Efficient and Practical Parallel In-Place Radix Sorting (RegionsSort), Obeya et al., SPAA 2019 | search by title | IPS4o ref [57]; DTSort ref [45]; voracious README | pending, medium: basis of voracious' multithread sort (only pure-Rust parallel radix found) |
| ipnsort / driftsort write-ups (Bergdoll, Peters), sort-research-rs | https://github.com/Voultapher/sort-research-rs | Rust core source comment (core/src/slice/sort/unstable/mod.rs:15) | pending, medium: Rust std sort_unstable is ipnsort, not pdqsort; baseline for the m2-08 radix A/B |
| ParlayLib (Blelloch, Anderson, Dhulipala), SPAA 2020 | search by title | DTSort ref [10]; semisort ref [13] | pending, low: PLIS is the stable integer-sort baseline |
| Low depth cache-oblivious algorithms (Blelloch, Gibbons, Simhadri), SPAA 2010 | 10.1145/1810479.1810519 | semisort ref [18]; IPS4o ref [11] | pending, low: origin of blocked distributing = our scatter table |
| Efficient sorting, duplicate removal, grouping, and aggregation (Do, Graefe, Naughton), TODS 2023 | search by title | semisort ref [35] | pending, medium: sort+dedup+group-by under memory limits |
| A comprehensive study of main-memory partitioning (Polychroniou, Ross), SIGMOD 2014 | search by title | IPS4o ref [61]; DTSort ref [46] | pending, low: partitioning and non-temporal writes |
| Parallel In-Place Algorithms: Theory and Practice (Gu, Obeya, Shun), APOCS 2021 | search by title | DTSort ref [31] | pending, low: in-place parallel primitives under a memory budget |
| Citers of DovetailSort (Crossref count 9) | 10.1145/3627535.3638483 | Crossref | pending, low: not chased |
| PtrHash: Minimal Perfect Hashing at RAM Throughput | 10.4230/LIPIcs.SEA.2025.21 | assigned (H4) | accepted (grootkoerkamp-2025-ptrhash) |
| PHast – Perfect Hashing made fast | 10.1137/1.9781611978957.1 | assigned (H4) | accepted (beling-2026-phast) |
| PHastR: Faster Minimal Perfect Hashing with Rotated Layouts | arXiv:2610.17833 | assigned (H4) | accepted (vigna-2026-phastr) |
| ε-cost sharding: scaling hypergraph-based static functions and filters to trillions of keys (Vigna) | arXiv:2503.18397 | PtrHash ref 39, eq. 4 | pending (high: part sizing vs oversubscription for fixed-slot parts) |
| Accelerating MPHF construction using GPU parallelization (Hermann, MSc thesis) | 10.5445/IR/1000164413 | PtrHash ref 18 | pending (medium: 8-bit pilots + cuckoo eviction, analysis §5) |
| PHOBIC: perfect hashing with optimized bucket sizes and interleaved coding | 10.4230/LIPIcs.ESA.2024.69 | PtrHash ref 19, PHast ref 37 | pending (medium: optimal bucket function behind our cubic γ) |
| Non-minimal k-perfect hashing: tight lower bounds and fast static hash tables (Groot Koerkamp et al.) | ESA 2026, LIPIcs 388, 20:1–20:23 | PHastR ref 18; local PDF 2026-grootkoerkamp-nonminimal-kperfect | pending (medium) |
| Fast succinct retrieval and approximate membership using ribbon (Dillinger et al.) | 10.4230/LIPIcs.SEA.2022.4 | PHast ref 13 | pending (low: origin of bumping) |
| Fast scalable construction of ([compressed] static \| minimal perfect hash) functions (Genuzio, Ottaviano, Vigna) | Information and Computation 273:104517 (2020) | PHastR ref 15 | pending (medium: offline bucketing by fixed-point multiply) |
| phastr-bench (Vigna) | https://github.com/vigna/phastr-bench | PHastR §5 | pending (medium: exact PtrHash settings used in PHastR tables) |
| Combined search and encoding for seeds (Consensus-RecSplit) | 10.4230/LIPIcs.ESA.2025.109 | PHast ref 30, PHastR ref 26 | pending (low for Everygraph) |
| Modern Minimal Perfect Hashing: A Survey | 10.1145/3797036 | bundle H | accepted (lehmann-2026-mphfsurvey) |
| Parallel and External-Memory Construction of MPHFs With PTHash | 10.1109/TKDE.2023.3303341 | bundle H | accepted (pibiri-2024-pthashem) |
| PaCHash: Packed and Compressed Hash Tables | 10.1137/1.9781611977561.CH14 | survey ref [107] | pending (medium: few external accesses; bears on the [key, id] slot layout of m2-07) |
| Fast and Space-Efficient Perfect Hashing (Lehmann thesis; FiPS) | 10.5445/IR/1000176432 | survey ref [112] | pending (low: sorting-based cache-friendly build) |
| PHOBIC: Perfect Hashing With Optimized Bucket Sizes and Interleaved Coding | 10.4230/LIPICS.ESA.2024.69 | survey ref [95] | pending (low: PDF already local, 2024-hermann-phobic; small partitions) |
| Is Perfect Hashing Practical for OLAP Systems? (Gaffney, Patel, CIDR 2024) | CIDR 2024, no DOI | survey ref [76] | pending (medium: MPHF inside a database engine, join/aggregate use) |
| Practical perfect hashing in nearly optimal space (Botelho, Pagh, Ziviani) | 10.1016/J.IS.2012.06.002 | PTHash-EM ref [16] | pending (low: origin of HEM and partition-cost figures) |
| External perfect hashing for very large key sets (Botelho, Ziviani) | 10.1145/1321440.1321532 | survey ref [28] | pending (low: early external-memory MPHF) |
| Brief Announcement: Parallel Construction of Bumped Ribbon Retrieval | arXiv 2411.12365 | survey ref [7] | pending (low: parallel retrieval structure) |
| Fast Scalable Construction of ([Compressed] Static, Minimal Perfect Hash) Functions (GOV, Inf. Comput. 2020) | PTHash-EM ref [26] | PTHash-EM | pending (low: external, parallel static functions, Sux4J) |
| Citers of 10.1145/3797036 and 10.1109/TKDE.2023.3303341 | Crossref counts 4 and 13 | Crossref | pending (not chased; OpenAlex budget spent) |
| To sort or to hash? Revisiting k-mer counting (Levallois, Patro, Peterlongo, Pibiri; Tuna) | doi:10.64898/2026.11.23.768625 (bioRxiv 2026) | S2 search "k-mer counting external memory parallel disk" | pending high: cost model for sort vs hash dedup (sort wins only if keys mostly unique and tables exceed cache); minimizer partitions sized to fit cache, spills to disk only when memory is short; 614 GB reads counted in 4 GB RAM + 0.7 TB temp disk; 1.8x over KMC3 at equal 8 GB budget. Direct design input for budgeted dedup/id mapping (m2-07, m2-25). MIT code, C++ (check). |
| Fast(er) and Scalable Parallel External-Memory Construction of Colored Compacted de Bruijn Graphs with Cuttlefish 3 (Khan, Dhulipala, Pandey, Patro) | doi:10.1101/2025.02.02.636161 (bioRxiv 2025) | S2 search "de Bruijn graph construction compacted parallel" | pending high: parallel external-memory graph build with a deterministic parallel list-ranking merge; 3.3-4.1x over GGCAT at comparable memory. Shows budgeted + deterministic graph construction at billions of keys. C++17. |
| Extremely fast construction and querying of compacted and colored de Bruijn graphs with GGCAT (Cracco, Tomescu) | doi:10.1101/gr.277615.122 (Genome Research 2023) | S2 search "de Bruijn graph construction compacted parallel" | pending medium: pure Rust (github algbio/ggcat, not on crates.io), minimizer-bucketed disk-spilling k-mer dedup fused with graph build; 3-21x over Cuttlefish 2. Reference Rust code for bucketed spill pipelines. |
| BIKE: A Binary K-Mer Exact Counter With Alphabet-Independent Memory and Deterministic Parallelism (de Oliveira, Fernandes) | doi:10.1109/TCBBIO.2026.3723002 (IEEE TCBB 2026) | S2 search "k-mer counting external memory parallel disk" | pending medium: title claims deterministic parallel exact counting with bounded memory; no abstract in Crossref; check what "deterministic" covers (output order vs counts). |
| Sparse and skew hashing of k-mers (SSHash, Pibiri) | doi:10.1093/bioinformatics/btac245 (2022) | PtrHash references (S2) | pending medium: MPHF-indexed dictionary over billions of keys with minimizer buckets; pure-Rust port crate sshash 0.8.2 (COMBINE-lab/sshash-rs). Pattern for key->id dictionary on top of an MPHF. |
| Optimizing sparse and skew hashing: faster k-mer dictionaries (Pibiri, Patro) | doi:10.64898/2026.01.21.700884 (bioRxiv 2026; journal doi:10.1093/bioinformatics/btag264) | PtrHash citations (S2) | pending medium: SSHash v2, built on PtrHash-era MPHF; faster lookup with fewer cache misses; build time vs SBWT/FMSI. Read with SSHash. |
| Fingerprinting-based Minimal Perfect Hashing Revisited (FMPH/FMPHGO, Beling) | doi:10.1145/3596453 (JEA 2023) | PtrHash references (S2) | pending medium: pure Rust (crate ph 0.11.0, bsuccinct-rs); fast multithreaded build, low build memory; a Rust alternative to ptr_hash for the id dictionary. Not in papers/ingest-query. |
| epsilon-Cost Sharding: Scaling Hypergraph-Based Static Functions and Filters to Trillions of Keys (Vigna et al.) | arxiv:2503.18397 | PtrHash references and citations (S2) | pending medium: sharding for static functions at trillion-key scale, low per-key memory at build; relevant to building id maps under a memory budget; Rust (sux crate, local sux-0.15.4). |
| Locality-preserving minimal perfect hashing of k-mers (LPHash, Pibiri, Shibuya, Limasset) | arxiv:2210.13097 | S2 search "minimal perfect hash k-mer dictionary"; arXiv abs:"k-mer" AND abs:"minimal perfect hash" | pending low: MPHF exploiting key overlap; idea of locality-aware ids, but k-mer overlap has no analogue in graph vertex ids. |
| Engineering Minimal k-Perfect Hash Functions (Hermann et al.) | arxiv:2504.20001 | PtrHash citations (S2) | pending low: k-perfect variant; only relevant if buckets of ids are wanted. |
| RSHash: a fast and space-efficient hash table for k-mers (Schulte-Mattler, Reinert) | doi:10.1093/bioinformatics/btag440 (2026) | S2 search "minimal perfect hash k-mer dictionary" | pending low: rank/select instead of MPHF for k-mer dictionary, 40% faster than SSHash; k-mer specific. |
| Bifrost: highly parallel construction and indexing of colored and compacted de Bruijn graphs | doi:10.1186/s13059-020-02135-8 (2020) | S2 search de Bruijn | pending low: in-memory parallel build, superseded by GGCAT/Cuttlefish 3. |
| Cuttlefish (2): fast, parallel and low-memory compaction of de Bruijn graphs | doi:10.1093/bioinformatics/btab309 (2021) | S2 search de Bruijn | pending low: uses an MPHF (BBHash) over all distinct k-mers as the node table; superseded by Cuttlefish 3; read only if Cuttlefish 3 points to it for the MPHF-as-vertex-table design. |
| Streaming with a Touch of DOM: a Lightweight Structural Index for JSON Queries | doi:10.1145/3789237.3809120 (DaMoN 2026) | PtrHash citations (S2) | pending low: SIMD structural index for JSON text; text parsing side, only if JSON input format matters. |
| OnPair: Short Strings Compression for Fast Random Access | arxiv:2508.02280 | PtrHash citations (S2) | pending low: compressed string store with random access; possible for storing external string ids (ADR 0008 reverse map). |
| An Asynchronous Distributed-Memory Parallel Algorithm for k-Mer Counting | arxiv:2505.04431 | S2 search k-mer counting | rejected: distributed memory (MPI), out of single-machine scope. |
| Optimizing High Performance Distributed Memory Parallel Hash Tables for DNA k-mer Counting | doi:10.1109/SC.2018.00014 | S2 search k-mer counting | rejected: distributed memory. |
| Distributed-Memory k-mer Counting on GPUs; TopKmer; Kmerind; Quill | doi:10.1109/IPDPS49936.2021.00061; doi:10.1007/978-3-031-21395-3_9; doi:10.1109/TCBB.2017.2760829; doi:10.1145/3543377.3543389 | S2 search k-mer counting | rejected: distributed or GPU; not single-machine CPU. |
| A benchmark study of k-mer counting methods for high-throughput sequencing | doi:10.1093/gigascience/giy125 (2018) | S2 search k-mer counting | rejected: tool benchmark, superseded by Tuna paper comparisons. |
| FPGA / quantum / mobile power k-mer items, KCOSS, ntStat, k-mer fingerprints for ML | various (S2 search q1, q4) | S2 searches | rejected: hardware-specific or genomics-specific, no transfer. |
| Compact and evenly distributed k-mer binning for genomic sequences | doi:10.1093/bioinformatics/btab156 | S2 search k-mer counting | rejected: minimizer balance for DNA; graph keys have no overlap structure. |
| MBG, Cdbgtricks, KSNP, PANDA, HaVec, GPU/heterogeneous dBG builders, pangenome FM-index, dBG benchmarking | various (S2 search q2) | S2 search de Bruijn | rejected: assembly- or genomics-specific, or superseded by GGCAT/Cuttlefish 3. |
| Fulgor; Space-efficient computation of k-mer dictionaries for large k; MPHF for canonical k-mers; Set-Min sketch; memory-bound k-mer selection; Spectral BWT k-mer dictionaries | doi:10.1186/s13015-024-00251-9 etc. (S2 search q4) | S2 search MPHF k-mer | rejected: k-mer/color-specific indexes; the MPHF part is covered by SSHash rows. |
| ShockHash (Algorithmica 2023 journal version) | arxiv:2310.14959 | S2 search MPHF k-mer | rejected: journal version of a paper already in the review. |
| Constructing Minimal Perfect Hash Functions Using SAT Technology | arxiv:1911.10099 | S2 search MPHF k-mer | rejected: tiny key sets only. |
| Hash functions in nucleotide sequence analysis; Construction of distinct k-mer color sets via set fingerprinting | doi:10.1101/gr.281453.125; doi:10.64898/2026.02.16.706153 | PtrHash citations (S2) | rejected: genomics survey / color sets; no ingest transfer. |
| SPIDER (two-server PIR); Silent Threshold Encryption; MPHF-based private set intersection; Technical Report Column | 2605.21857; S2 ffdf22ac...; doi:10.3390/app162110826; doi:10.1145/3744715.3744718 | PtrHash citations (S2), S2 search | rejected: cryptography / column, off topic. |
| PIGO citers: Algorithms and Data Structures for Hyperedge Queries; PGAbB; MG-GCN (ICPP 2022 and arXiv) | doi:10.1145/3568421; arxiv:2209.04541; doi:10.1145/3545008.3545082 | PIGO citations (S2) | rejected: use PIGO as a loader only (hypergraph queries, block processing, GNN training); no ingest method. |
| PIGO references (Ligra, Galois, GAP, LAGraph, SuiteSparse, network repository, RAID, ext4, MQSim, OpenExpress, Graph Challenge, graph DB taxonomy) | Crossref reference list of doi:10.1109/IPDPSW52791.2021.00050 | PIGO references (Crossref; S2 elided) | rejected: systems and datasets already known or storage-hardware background; graph DB taxonomy (Besta, arXiv:1910.09017) is not about loading. |
| csveee references: Multi-Hypothesis CSV Parsing (Döhmen 2017) | doi:10.1145/3085504.3085520 | csveee references (Crossref) | pending low: dialect detection for messy CSV; relevant only if Everygraph sniffs input dialects (m2-05). |
| csveee references: Fast CSV loading using GPUs and RDMA (Kumaigorodski, Lutz, Markl, BTW 2021) | no DOI in Crossref ref | csveee references (Crossref) | rejected: GPU/RDMA. |
| csveee references: Single-pass parallel prefix scan with decoupled look-back (Merrill, Garland 2016) | NVIDIA NVR-2016-002 | csveee references (Crossref) | pending low: the one-pass scan pattern csveee borrows for quote state; reference only. |
| csveee references: Wrangling messy CSV files (van den Burg 2019); Characteristics of open data CSV files (Mitlöhner 2016) | doi:10.1007/s10618-019-00646-y; OBD 2016 | csveee references (Crossref) | pending low: corpus statistics of real CSV (quoting, dialects) for m1-11 real inputs test design. |
| csveee references: other (mmap in DBMS, MapReduce, CLU, Neumann 2011, Umbra, DuckDB, TCP, RFC 4180, TPC-H, Redshift fleet, UDAs) | Crossref reference list of doi:10.14778/3836663.3836710 | csveee references (Crossref; S2 elided) | rejected: background or already known; "Are you sure you want to use mmap" (CIDR 2022) is known background for m2-05 I/O choice, not new. |
| CHASE csveee forward citations | doi:10.14778/3836663.3836710 | S2 /citations returned 0; Crossref is-referenced-by-count 0 | pending low: re-run in 2027; paper is from PVLDB 19 (2026), no citers indexed yet. |
| Pipelined Workflow in Hybrid MPI/Pthread runtime for External Memory Graph Construction | arxiv:1210.8242 | arXiv abs:"edge list" AND abs:CSR AND abs:construction | rejected: 2012 (before window), MPI. |
| DGAP: Efficient Dynamic Graph Analysis on Persistent Memory | arxiv:2403.02665 | arXiv abs:"edge list" AND abs:CSR AND abs:construction | rejected: dynamic graphs on PMEM, not ingest. |
| H6 chase output may be partial (agent still running at hand-back); rows above from H-sub/H6.queue.md as of hand-back | - | coordinator | pending |

### Leads from the H6 chase (csveee, PIGO, PtrHash; adjacent community: k-mer dictionaries)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| To sort or to hash? Revisiting k-mer counting (Levallois, Patro, Peterlongo, Pibiri; Tuna) | doi:10.64898/2026.11.23.768625 (bioRxiv 2026) | S2 search "k-mer counting external memory parallel disk" | pending high: cost model for sort vs hash dedup (sort wins only if keys mostly unique and tables exceed cache); minimizer partitions sized to fit cache, spills to disk only when memory is short; 614 GB reads counted in 4 GB RAM + 0.7 TB temp disk; 1.8x over KMC3 at equal 8 GB budget. Direct design input for budgeted dedup/id mapping (m2-07, m2-25). MIT code, C++ (check). |
| Fast(er) and Scalable Parallel External-Memory Construction of Colored Compacted de Bruijn Graphs with Cuttlefish 3 (Khan, Dhulipala, Pandey, Patro) | doi:10.1101/2025.02.02.636161 (bioRxiv 2025) | S2 search "de Bruijn graph construction compacted parallel" | pending high: parallel external-memory graph build with a deterministic parallel list-ranking merge; 3.3-4.1x over GGCAT at comparable memory. Shows budgeted + deterministic graph construction at billions of keys. C++17. |
| Extremely fast construction and querying of compacted and colored de Bruijn graphs with GGCAT (Cracco, Tomescu) | doi:10.1101/gr.277615.122 (Genome Research 2023) | S2 search "de Bruijn graph construction compacted parallel" | pending medium: pure Rust (github algbio/ggcat, not on crates.io), minimizer-bucketed disk-spilling k-mer dedup fused with graph build; 3-21x over Cuttlefish 2. Reference Rust code for bucketed spill pipelines. |
| BIKE: A Binary K-Mer Exact Counter With Alphabet-Independent Memory and Deterministic Parallelism (de Oliveira, Fernandes) | doi:10.1109/TCBBIO.2026.3723002 (IEEE TCBB 2026) | S2 search "k-mer counting external memory parallel disk" | pending medium: title claims deterministic parallel exact counting with bounded memory; no abstract in Crossref; check what "deterministic" covers (output order vs counts). |
| Sparse and skew hashing of k-mers (SSHash, Pibiri) | doi:10.1093/bioinformatics/btac245 (2022) | PtrHash references (S2) | pending medium: MPHF-indexed dictionary over billions of keys with minimizer buckets; pure-Rust port crate sshash 0.8.2 (COMBINE-lab/sshash-rs). Pattern for key->id dictionary on top of an MPHF. |
| Optimizing sparse and skew hashing: faster k-mer dictionaries (Pibiri, Patro) | doi:10.64898/2026.01.21.700884 (bioRxiv 2026; journal doi:10.1093/bioinformatics/btag264) | PtrHash citations (S2) | pending medium: SSHash v2, built on PtrHash-era MPHF; faster lookup with fewer cache misses; build time vs SBWT/FMSI. Read with SSHash. |
| Fingerprinting-based Minimal Perfect Hashing Revisited (FMPH/FMPHGO, Beling) | doi:10.1145/3596453 (JEA 2023) | PtrHash references (S2) | pending medium: pure Rust (crate ph 0.11.0, bsuccinct-rs); fast multithreaded build, low build memory; a Rust alternative to ptr_hash for the id dictionary. Not in papers/ingest-query. |
| epsilon-Cost Sharding: Scaling Hypergraph-Based Static Functions and Filters to Trillions of Keys (Vigna et al.) | arxiv:2503.18397 | PtrHash references and citations (S2) | pending medium: sharding for static functions at trillion-key scale, low per-key memory at build; relevant to building id maps under a memory budget; Rust (sux crate, local sux-0.15.4). |
| Locality-preserving minimal perfect hashing of k-mers (LPHash, Pibiri, Shibuya, Limasset) | arxiv:2210.13097 | S2 search "minimal perfect hash k-mer dictionary"; arXiv abs:"k-mer" AND abs:"minimal perfect hash" | pending low: MPHF exploiting key overlap; idea of locality-aware ids, but k-mer overlap has no analogue in graph vertex ids. |
| Engineering Minimal k-Perfect Hash Functions (Hermann et al.) | arxiv:2504.20001 | PtrHash citations (S2) | pending low: k-perfect variant; only relevant if buckets of ids are wanted. |
| RSHash: a fast and space-efficient hash table for k-mers (Schulte-Mattler, Reinert) | doi:10.1093/bioinformatics/btag440 (2026) | S2 search "minimal perfect hash k-mer dictionary" | pending low: rank/select instead of MPHF for k-mer dictionary, 40% faster than SSHash; k-mer specific. |
| Bifrost: highly parallel construction and indexing of colored and compacted de Bruijn graphs | doi:10.1186/s13059-020-02135-8 (2020) | S2 search de Bruijn | pending low: in-memory parallel build, superseded by GGCAT/Cuttlefish 3. |
| Cuttlefish (2): fast, parallel and low-memory compaction of de Bruijn graphs | doi:10.1093/bioinformatics/btab309 (2021) | S2 search de Bruijn | pending low: uses an MPHF (BBHash) over all distinct k-mers as the node table; superseded by Cuttlefish 3; read only if Cuttlefish 3 points to it for the MPHF-as-vertex-table design. |
| Streaming with a Touch of DOM: a Lightweight Structural Index for JSON Queries | doi:10.1145/3789237.3809120 (DaMoN 2026) | PtrHash citations (S2) | pending low: SIMD structural index for JSON text; text parsing side, only if JSON input format matters. |
| OnPair: Short Strings Compression for Fast Random Access | arxiv:2508.02280 | PtrHash citations (S2) | pending low: compressed string store with random access; possible for storing external string ids (ADR 0008 reverse map). |
| An Asynchronous Distributed-Memory Parallel Algorithm for k-Mer Counting | arxiv:2505.04431 | S2 search k-mer counting | rejected: distributed memory (MPI), out of single-machine scope. |
| Optimizing High Performance Distributed Memory Parallel Hash Tables for DNA k-mer Counting | doi:10.1109/SC.2018.00014 | S2 search k-mer counting | rejected: distributed memory. |
| Distributed-Memory k-mer Counting on GPUs; TopKmer; Kmerind; Quill | doi:10.1109/IPDPS49936.2021.00061; doi:10.1007/978-3-031-21395-3_9; doi:10.1109/TCBB.2017.2760829; doi:10.1145/3543377.3543389 | S2 search k-mer counting | rejected: distributed or GPU; not single-machine CPU. |
| A benchmark study of k-mer counting methods for high-throughput sequencing | doi:10.1093/gigascience/giy125 (2018) | S2 search k-mer counting | rejected: tool benchmark, superseded by Tuna paper comparisons. |
| FPGA / quantum / mobile power k-mer items, KCOSS, ntStat, k-mer fingerprints for ML | various (S2 search q1, q4) | S2 searches | rejected: hardware-specific or genomics-specific, no transfer. |
| Compact and evenly distributed k-mer binning for genomic sequences | doi:10.1093/bioinformatics/btab156 | S2 search k-mer counting | rejected: minimizer balance for DNA; graph keys have no overlap structure. |
| MBG, Cdbgtricks, KSNP, PANDA, HaVec, GPU/heterogeneous dBG builders, pangenome FM-index, dBG benchmarking | various (S2 search q2) | S2 search de Bruijn | rejected: assembly- or genomics-specific, or superseded by GGCAT/Cuttlefish 3. |
| Fulgor; Space-efficient computation of k-mer dictionaries for large k; MPHF for canonical k-mers; Set-Min sketch; memory-bound k-mer selection; Spectral BWT k-mer dictionaries | doi:10.1186/s13015-024-00251-9 etc. (S2 search q4) | S2 search MPHF k-mer | rejected: k-mer/color-specific indexes; the MPHF part is covered by SSHash rows. |
| ShockHash (Algorithmica 2023 journal version) | arxiv:2310.14959 | S2 search MPHF k-mer | rejected: journal version of a paper already in the review. |
| Constructing Minimal Perfect Hash Functions Using SAT Technology | arxiv:1911.10099 | S2 search MPHF k-mer | rejected: tiny key sets only. |
| Hash functions in nucleotide sequence analysis; Construction of distinct k-mer color sets via set fingerprinting | doi:10.1101/gr.281453.125; doi:10.64898/2026.02.16.706153 | PtrHash citations (S2) | rejected: genomics survey / color sets; no ingest transfer. |
| SPIDER (two-server PIR); Silent Threshold Encryption; MPHF-based private set intersection; Technical Report Column | 2605.21857; S2 ffdf22ac...; doi:10.3390/app162110826; doi:10.1145/3744715.3744718 | PtrHash citations (S2), S2 search | rejected: cryptography / column, off topic. |
| PIGO citers: Algorithms and Data Structures for Hyperedge Queries; PGAbB; MG-GCN (ICPP 2022 and arXiv) | doi:10.1145/3568421; arxiv:2209.04541; doi:10.1145/3545008.3545082 | PIGO citations (S2) | rejected: use PIGO as a loader only (hypergraph queries, block processing, GNN training); no ingest method. |
| PIGO references (Ligra, Galois, GAP, LAGraph, SuiteSparse, network repository, RAID, ext4, MQSim, OpenExpress, Graph Challenge, graph DB taxonomy) | Crossref reference list of doi:10.1109/IPDPSW52791.2021.00050 | PIGO references (Crossref; S2 elided) | rejected: systems and datasets already known or storage-hardware background; graph DB taxonomy (Besta, arXiv:1910.09017) is not about loading. |
| csveee references: Multi-Hypothesis CSV Parsing (Döhmen 2017) | doi:10.1145/3085504.3085520 | csveee references (Crossref) | pending low: dialect detection for messy CSV; relevant only if Everygraph sniffs input dialects (m2-05). |
| csveee references: Fast CSV loading using GPUs and RDMA (Kumaigorodski, Lutz, Markl, BTW 2021) | no DOI in Crossref ref | csveee references (Crossref) | rejected: GPU/RDMA. |
| csveee references: Single-pass parallel prefix scan with decoupled look-back (Merrill, Garland 2016) | NVIDIA NVR-2016-002 | csveee references (Crossref) | pending low: the one-pass scan pattern csveee borrows for quote state; reference only. |
| csveee references: Wrangling messy CSV files (van den Burg 2019); Characteristics of open data CSV files (Mitlöhner 2016) | doi:10.1007/s10618-019-00646-y; OBD 2016 | csveee references (Crossref) | pending low: corpus statistics of real CSV (quoting, dialects) for m1-11 real inputs test design. |
| csveee references: other (mmap in DBMS, MapReduce, CLU, Neumann 2011, Umbra, DuckDB, TCP, RFC 4180, TPC-H, Redshift fleet, UDAs) | Crossref reference list of doi:10.14778/3836663.3836710 | csveee references (Crossref; S2 elided) | rejected: background or already known; "Are you sure you want to use mmap" (CIDR 2022) is known background for m2-05 I/O choice, not new. |
| CHASE csveee forward citations | doi:10.14778/3836663.3836710 | S2 /citations returned 0; Crossref is-referenced-by-count 0 | pending low: re-run in 2027; paper is from PVLDB 19 (2026), no citers indexed yet. |
| Pipelined Workflow in Hybrid MPI/Pthread runtime for External Memory Graph Construction | arxiv:1210.8242 | arXiv abs:"edge list" AND abs:CSR AND abs:construction | rejected: 2012 (before window), MPI. |
| DGAP: Efficient Dynamic Graph Analysis on Persistent Memory | arxiv:2403.02665 | arXiv abs:"edge list" AND abs:CSR AND abs:construction | rejected: dynamic graphs on PMEM, not ingest. |
| AutoCSF: Provably Space-Efficient Indexing of Skewed Key-Value Workloads via Filter-Augmented Compressed Static Function | arxiv:2603.24882 | arXiv abs:"k-mer counting" | pending low: compressed static function (key->value without stored keys); possible variant for id maps with skewed values; abstract not read. |
| Analyzing Big Datasets of Genomic Sequences: Fast and Scalable Collection of k-mer Statistics | arxiv:1807.01566 | arXiv abs:"k-mer counting" | pending low: parallel k-mer statistics collection (2018); likely superseded by Tuna/KMC3 comparison. |
| High-Performance Sorting-Based k-mer Counting in Distributed Memory with Flexible Hybrid Parallelism | arxiv:2407.07718 | arXiv abs:"k-mer counting" | rejected: distributed memory. |
| KmerCo; SPRISS; Accelerating k-mer counting with GPU and NVM; MAFcounter; Computing k-mers in Graphs; spaced seeds | arxiv:2305.07545; 2101.07117; 1712.03254; 2411.19427; 2509.22885; 2010.11592 | arXiv abs:"k-mer counting" | rejected: approximate, GPU/NVM, or genomics-specific. |
| arXiv de Bruijn hits (Wheeler graphs, prefix-free graph construction, LCP arrays, read correction, independence number) | 2609.17353; 2306.05684; 1901.10453; 1711.03336; 1811.02457; 2604.14671; 2310.19702; 2303.15594 | arXiv abs:"de Bruijn graph" AND abs:compacted | rejected: string-index theory or genomics; no build engineering. |
| CHASE S2 search failed (429 after 8 retries, twice): "compacted colored de Bruijn graph construction Rust" | - | S2 search q3 | pending low: re-run; GGCAT already covers the Rust side. |
| CHASE S2 search failed (429, twice): "k-mer counting memory budget partitioning minimizers" | - | S2 search q5 | pending medium: re-run; may surface KMC3 / kmtricks / Gerbil budgeted counters (KMC3 doi:10.1093/bioinformatics/btx304 and kmtricks doi:10.1093/bioadv/vbac029 not verified by API). |
| CHASE S2 search failed (429, twice): "parallel external memory duplicate elimination hashing" | - | S2 search q6 | pending medium: re-run; non-genomics budgeted dedup literature (external-memory hashing) not covered. |
| CHASE S2 search failed (429, twice): "edge list to CSR construction parallel" | - | S2 search q8 | pending medium: re-run; arXiv variant of this query ran (2 hits, both rejected). |
