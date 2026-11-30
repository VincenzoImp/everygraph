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
  subagent limit of the session was reached when it was launched. The citation-graph run
  is in progress (OpenAlex rate limits).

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
| FrontOrder | 10.1109/ICDE65448.2025.00258 | seed, gap | accepted, code only (zhang-2025-frontorder); paper missing |
| Corder | 10.1109/TPDS.2021.3105323 | seed, gap | accepted, code only (chen-2022-corder); paper missing |
| Rebo | 10.1109/IPDPS65963.2026.00088 | coverage gap | accepted, code only (chen-2026-rebo); paper missing |
| GraphCSR | 10.14778/3749646.3749691 | coverage gap | accepted (gan-2025-graphcsr) |
| When is graph reordering an optimization? | 10.1109/IISWC.2018.8573478 | gap | accepted (balaji-2018-reordering) |
| Amortized cost in graph reordering | 10.1145/3733723.3733730 | gap | missing (li-2025-amortized, abstract card) |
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
| Ligra+ | 10.1109/DCC.2015.8 | seed | pending (F) |
| Zuckerli | arXiv 2009.01353 | seed | pending (F) |
| WebGraph: the next generation (is in Rust) | WWW'24 companion | seed | pending (F) |
| Pibiri–Venturini, inverted index compression | arXiv 1908.10598 | earlier report | pending (F) |
| Partitioned Elias–Fano | SIGIR 2014 | earlier report | pending (F) |
| SIMD-BP128 | arXiv 1209.2137 | earlier report | pending (F) |
| Log(Graph) | arXiv 2010.15879 | earlier report | pending (F) |
| GBBS compressed graphs | arXiv 1805.05208 | earlier report | pending (F) |
| Copy, predict, code the rest | arXiv 2605.21510 | earlier report | pending (F) |
| HNSW graph compression (CIKM'26) | arXiv 2610.37176 | earlier report | pending (F) |
| Graph compression by BFS (Apostolico–Drovandi) | Algorithms 2009 | chase (reader B) | pending (F) |
| TurboPFor | github.com/powturbo/TurboPFor-Integer-Compression | seed | pending (F) |
| BP, recursive graph bisection | arXiv 1602.08820 | seed | pending (G) |
| Faster BP; BP trade-offs; BP reproducibility | SIGIR 2021; TKDE 2022; ECIR 2019 | earlier report | pending (G) |
| LLP | arXiv 1011.5425 | seed | pending (G) |
| Rabbit Order | 10.1109/IPDPS.2016.110 | seed | pending (G) |
| Gorder; [Re] Gorder | 10.1145/2882903.2915220; ReScience C 2021 | seed | pending (G) |
| DBG | arXiv 2001.08448 | seed | pending (G) |
| Locality analysis of graph reordering | IISWC 2021 | earlier report | pending (G) |
| BOBA | arXiv 2306.10410 | seed | pending (G) |
| SlashBurn | TKDE 2014 | seed | pending (G) |
| Cagra | arXiv 1608.01362 | handoff | pending (G) |
| GoGraph; GraphBrew | arXiv 2407.14544; code | earlier report | pending (G) |
| csveee | PVLDB 19 | earlier report | pending (H) |
| simdjson; ParPaRaw; speculative CSV; Instant Loading | VLDB J. 2019; PVLDB 13; SIGMOD 2019; PVLDB 6 | earlier report | pending (H) |
| PIGO; GVEL; Ringo | IPDPSW 2021; arXiv 2311.14650; SIGMOD 2015 | earlier report | pending (H) |
| IPS4o; DovetailSort; parallel semisort | TOPC 2022; PPoPP 2024; SPAA 2023 | earlier report | pending (H) |
| PtrHash; PHast; PHastR; MPHF survey; PTHash-HEM | SEA 2025; arXiv 2504.17918; 2610.17833; 2506.06536; TKDE | earlier report, issue m2-07 | pending (H) |
| Lance encodings; columnar evaluation; F3; AnyBlox; BtrBlocks; FastLanes | arXiv 2504.15247; PVLDB 2024; SIGMOD 2025; PVLDB 18; SIGMOD 2023; PVLDB 16 | earlier report, issue m2-01, m2-10 | pending (I) |
| Vortex; Nimble | docs, code | earlier report | pending (I) |
| Kùzu | CIDR 2023 | earlier report | pending (I) |
| BYO; Terrace; Aspen; CPAM; GraphTango | PVLDB 17; SIGMOD 2021; PLDI 2019; PLDI 2022; arXiv 2212.11935 | seed | pending (I) |
| Revisiting in-memory dynamic graph storage; Sortledton; LSMGraph | SIGMOD 2025; PVLDB 2022; SIGMOD 2024 | coverage gap (m9-04 format side) | pending (I) |
| BLAKE3/Bao; PMTiles v3 | specs | issue m2-14 | pending (I) |

### Leads from the chases (pending unless stated)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| Par-RCP, parallel randomized clique partitioning | 10.1109/tpds.2026.3743036 | chase (CompressGraph citers) | missing |
| Space-efficient compact representations for graph analytics | 10.1109/icde65448.2025.00255 | chase (CompressGraph citers) | missing |
| Enabling efficient update on rule-based compressed graph | 10.1145/3786646 | chase | missing |
| CompressGNN | 10.1145/3711896.3736888 | chase | rejected: GNN training, outside scope |
| C²graph | ICDE 2026 | chase | pending |
| Karande et al., speeding up algorithms on compressed web graphs | – | chase (Besta survey) | pending |
| Buehrer, Chellapilla, virtual-node compression | WSDM 2008 | chase (Besta survey) | pending |
| Hernández, Navarro, dense-subgraph compression | – | chase (Besta survey) | pending |
| Maneth, Peternek, grammar-based graph compression | – | chase (Besta survey) | pending |
| Culpepper, Moffat, HYB+M2 | TOIS 2010 | chase (reader B) | pending |
| Fariña et al., DFUDS k²-tree; Arroyuelo et al., parallel k²-tree RPQ | – | chase (Carmona refs) | pending |
| HisOrder | 10.1145/3711708.3723445 | chase (FrontOrder authors) | pending |
| Graphago (SC'25); activity-aware preprocessing on SSD (TPDS 2026) | 10.1145/3712285.3759851 | chase | pending (r1-ooc overlap) |
| UWaterloo thesis 2026, locality for storage hierarchies of graph databases | uwspace | chase | pending (download returned HTML) |
| Hauck, High-performance graph processing, Heidelberg 2026 | archiv.ub.uni-heidelberg.de/volltextserver/38128 | chase | pending |
| Merkel et al., reordering for GNN training | arXiv 2409.11129 | chase | rejected: GNN training, outside scope |
| GVEL, Euro-Par 2024 Workshops version | 10.1007/978-3-031-90200-0_22 | chase | pending (H) |
| Sahu, arXiv 2502.13862 | arXiv 2502.13862 | search | rejected: abstract gives no load rates; revisit with H |
| Then et al., parallel graph loading | 10.1145/2960414.2960418 | chase | missing |
| WebGraph: the next generation (Rust load rates) | WWW'24 | chase (reader D) | pending (F) |
| LaganLighter random-memory benchmark | github | chase (reader D) | pending (as a method for a probe) |

### Leads from the card upgrade (reader E)

| Title | Id or DOI | Found via | Decision |
|---|---|---|---|
| ParaGrapher: A Parallel and Distributed Graph Loading Library for Large-Scale Compressed Graphs (IEEE BigData 2025, published short version of koohiesfahani-2024-paragrapher) | 10.1109/BigData66926.2025.11401782 | search (Crossref, published-version check) | pending (compare with arXiv v4) |
| Depth First Representations of k²-trees (SPIRE 2025, conference version of carmona-2026-k2treedfs) | 10.1007/978-3-032-05228-5_4 | search (Crossref, published-version check) | rejected: superseded by the carded journal extension |
| POSTER: Corder: cache-aware reordering for optimizing graph analytics (PPoPP 2021) | 10.1145/3437801.3441606 | search (Crossref) | pending (2-page poster; TPDS paper is the target) |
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
