# r2-kernels: exploration queue

## Scope

- **Research question.** For every in-memory kernel Everygraph has or plans (PageRank
  and its variants, BFS with parents, SSSP, WCC, SCC, k-core, degrees, triangles and
  LCC, label propagation, centralities, point-to-point paths, distance indexes), and for
  the primitives and frameworks under them: what is the best known algorithm and
  implementation on a shared-memory CPU, at what memory, with what determinism and
  out-of-core fit; how far are we, why; which primitives and strategy slots should the
  engine have; how cheap is adding an algorithm; which algorithms to add, in what order.
- **Open issues mapped to this area** (plan/issues/, open on 2026-11-30): m1-08 (#22,
  memory bandwidth), m1-13 (compressed end to end), m1-14 (relabel at ingest; shared
  with r5), m1-20 and m8-11 (Graphalytics), m3-01 (#44 edge map), m3-04 PageRank,
  m3-05 components, m3-06 traversal, m3-07 k-core and degrees, m3-08 triangles, m3-09
  centrality, m3-12 perf tracking, m3-16 metamorphic oracle (shared with r7), m3-20
  SCC, m3-22 performance pass, m3-27 frontier counters, m3-32 kernel memory bounds
  (shared with r11), m4-09 label propagation, m6-06 NetworkX backend (catalog part),
  m6-09 API gaps (graph profile, batch path pairs), m7-02 shortest paths, m7-07
  distance index, m7-08 query performance (kernel part).
- **Keywords, synonyms, adjacent terms.** graph analytics framework; shared-memory /
  multicore / parallel graph algorithms; edgeMap, vertexSubset, frontier, direction
  optimization, push-pull; partition-centric, propagation blocking, cache blocking,
  CSR segmenting, PCPM, GPOP, prefetch, coroutines; SpMV, GraphBLAS, semiring, masked
  SpMV, SpMSpV; Δ-stepping, ρ-stepping, relaxed priority queue, MultiQueue, label
  correcting; union-find, connectivity, Afforest, ConnectIt, label propagation; SCC,
  reachability, FW-BW; k-core, peeling, degeneracy, h-index; triangle counting,
  intersection, worst-case optimal join, subgraph mining; betweenness, closeness,
  harmonic, HyperBall, HyperANF, all-distances sketches, sampling with guarantees;
  landmark labelling, distance oracle; Gauss–Seidel, extrapolation, Krylov PageRank;
  deterministic parallelism, internally deterministic, reproducible summation;
  graph library, algorithm catalog.
- **Inclusion.** Shared-memory CPU algorithms or implementations with an evaluation on
  graphs ≥ 10^8 edges, or seminal algorithms our kernels use or plan; frameworks and
  libraries that define the best known implementation or the primitive set; catalogs.
  2003–2026; earlier only for seminal works.
- **Exclusion.** GPU-only, FPGA, processing-in-memory and new hardware (ideas only, no
  card); distributed systems unless their single-node numbers define a frontier;
  dynamic/streaming kernels (r9-dynamic); out-of-core engines (r1-ooc); community
  detection (r3); storage codecs and orderings (r5), except where a kernel's speed
  depends on them; graph neural networks.
- **Review scale.** Full survey (50+ works read in full where the literature exists).
- **Stopping rule.** Saturation: two search passes in a row, with different query
  families and one-hop snowballing from the five most relevant works, find nothing that
  changes a decision; plus the anti-echo-chamber checks of PROTOCOL.md. At budget end,
  the unexpanded frontier stays below as `pending`.
- **Blind spots recorded.** OpenAlex's anonymous daily budget was exhausted on
  2026-11-30 (shared host IP), and Semantic Scholar returned 429: the 2-hop citation
  graph (`citegraph/`) is incomplete until the budget resets. Crossref is used for
  records meanwhile.

## Candidates

Decisions: `accepted` (carded; see `cards/`), `rejected: <reason>`, `missing` (see
`missing.md`), `pending`.

| title | id | found via | decision |
|---|---|---|---|
| GPOP (TOPC 2020; arXiv v3) | arXiv:1806.08092 | seed (AREAS.md, handoff) | accepted: lakhotia-2020-gpop |
| GPOP, ACM journal version | doi:10.1145/3380942 | seed | missing (ACM 403) |
| PCPM (ATC'18) | arXiv:1709.07122 | seed | accepted: lakhotia-2018-pcpm |
| Propagation blocking (IPDPS'17) | doi:10.1109/IPDPS.2017.112 | seed | accepted: beamer-2017-propagation |
| GraphIt (OOPSLA'18) | arXiv:1805.00923 | seed | accepted: zhang-2018-graphit |
| GoGraph | arXiv:2407.14544 | seed | accepted: zhou-2024-gograph |
| GoGraph, TKDE version | doi:10.1109/TKDE.2025.3623928 | seed | missing (closed; arXiv v1 read) |
| Extrapolation methods for PageRank | doi:10.1145/775152.775190 | seed | accepted: kamvar-2003-extrapolation |
| Adaptive methods for PageRank | doi:10.1016/j.laa.2003.12.008 | convergence reader, search | accepted: kamvar-2004-adaptive |
| BlockRank | Stanford TR 2003 | convergence reader, search | accepted: kamvar-2003-blockrank |
| PageRank beyond the web | doi:10.1137/140976649 | convergence reader, search | accepted: gleich-2015-beyondweb |
| Inner-outer iteration for PageRank | doi:10.1137/080727397 | convergence reader, search | accepted: gleich-2010-innerouter |
| Convergence of SOR for PageRank | doi:10.1137/110823523 | backward from gleich-2010 | accepted: greif-2011-sor |
| Arnoldi-type algorithm for PageRank | doi:10.1007/s10543-006-0091-y | backward from kamvar-2003 | accepted: golub-2006-arnoldi |
| Fast parallel PageRank: a linear system approach | Yahoo TR 2004 | convergence reader, search | accepted: gleich-2004-parallel |
| PRPACK (code) | github dgleich/prpack | igraph's PageRank (reference runs) | accepted: prpack-2022 |
| Scalable data-driven PageRank | doi:10.1007/978-3-662-48096-0_34 | convergence reader, search | accepted: whang-2015-datadriven |
| Dynamic Frontier PageRank; DF* | arXiv:2401.03256; arXiv:2401.15870 | convergence reader, search | accepted: sahu-2024-dynfrontier |
| Efficient and accurate PageRank approximation (szu-pagerank) | doi:10.1145/3677132 | seed (handoff link) | accepted: wu-2024-pagerankapprox |
| PageRank computation and the structure of the web | WWW'02 poster | convergence reader, search | accepted: arasu-2002-pagerank |
| Asynchronous Gauss–Seidel PageRank (simulated) | unresolved | convergence reader, search | accepted: hespanha-2017-asyncgs (marginal) |
| Asynchronous iterative computations, PageRank case | arXiv:cs/0606047 | convergence reader, search | accepted: kollias-2006-asyncpagerank (marginal) |
| Del Corso, Gullì, Romani, fast PageRank via linear system | Internet Math. 2(3) 2005 | convergence reader, search | missing (Project Euclid bot wall) |
| McSherry, uniform approach to accelerated PageRank | doi:10.1145/1060745.1060829 | convergence reader | missing (ACM) |
| Anderson acceleration for PageRank | search | convergence reader | rejected: no paper applies it to the standard power method (only multilinear PageRank, arXiv 2509.23374) |
| IFP / ITA residual PageRank | arXiv:2302.03245; arXiv:2112.07363; arXiv:2507.00949 | convergence reader, search | rejected: push/threshold methods change the fixed point |
| Lock-free / GPU dynamic PageRank (Sahu) | arXiv:2407.19562; arXiv:2404.08299 | convergence reader, search | rejected: GPU and dynamic |
| puzzlef/pagerank-optimization (skip converged) | github | convergence reader | rejected: README claim only, cited inside kamvar-2004-adaptive |
| Cagra / CSR segmenting | arXiv:1608.01362 | seed | pending (read in full in the earlier review; to re-card) |
| DBG lightweight reordering | arXiv:2001.08448 | earlier review | pending (r5 owns orderings; card if a kernel decision needs it) |
| Grazelle (PPoPP'18) | doi:10.1145/3178487.3178506 | seed | accepted: grossman-2018-grazelle |
| Wedge: frontier optimization (Grazelle follow-up) | arXiv:1903.07754 | backward/forward from Grazelle | rejected: about frontiers, not PageRank; read partially |
| GraphGrind (ICS'17) and its ICPP'17 locality paper | doi:10.1145/3079079.3079097; doi:10.1109/ICPP.2017.27 | seed | accepted: sun-2017-graphgrind |
| Gemini (OSDI'16) | USENIX | seed | accepted: zhu-2016-gemini |
| CoroGraph (PVLDB 17) | doi:10.14778/3636218.3636240 | seed | accepted: zhi-2024-corograph |
| Practically tackling memory bottlenecks (IPDPS'24) | doi:10.1109/IPDPS57955.2024.00096 | coverage gap | accepted (abstract + slides): jamet-2024-sdc; full text missing (anti-bot wall) |
| iHTL, in-hub temporal locality (ICPP'21) | doi:10.1145/3472456.3472462 | snowball from GraphGrind / Vandierendonck | accepted: koohi-2021-ihtl |
| Graptor (ICS'20) | doi:10.1145/3392717.3392753 | snowball (S2 search) | missing (ACM 403; QUB Pure behind Cloudflare); monitor |
| Software-defined floating-point formats for graphs (ICS'22) | doi:10.1145/3524059.3532360 | forward from Graptor | missing (ACM 403); monitor (bytes per node) |
| Syze, unequal caching for shared-memory graph analytics (TPDS 2023) | ieeexplore 10012415 | web search "faster than GPOP" | missing (author PDF 403); claims up to 2.81× over GPOP |
| APPR (ICPADS 2020) | – | web search | missing (author PDF 404); claim "16.4× over PCPM" implausible as stated |
| Locality analysis of graph reordering (IISWC'21) | doi:10.1109/iiswc53511.2021.00020 | snowball | missing (QUB copy HTTP 500) |
| HATS (MICRO'18) | doi:10.1109/MICRO.2018.00010 | snowball | accepted: mukkara-2018-hats (hardware, marginal) |
| P-OPT (HPCA'21) | doi:10.1109/HPCA51647.2021.00063 | snowball | accepted: balaji-2021-popt (hardware, marginal) |
| COBRA | arXiv:2011.08451 | arXiv "propagation blocking" | accepted: balaji-2020-cobra (hardware, marginal) |
| Relabeling poster (ISPASS'21) | – | snowball | rejected: 3-page poster, peripheral |
| LaganLighter | github | snowball | rejected: no iHTL code; no paper on PageRank beyond iHTL |
| Ligra; Ligra+; Julienne; GBBS; GAP; Azad IISWC'20; DO-BFS; MS-BFS; PASGAL; Wen/De Man FCPC'25; ParlayLib; BYO | see cards | seeds, earlier review | accepted: shun-2013-ligra, shun-2015-ligraplus, dhulipala-2017-julienne, dhulipala-2018-gbbs, beamer-2015-gap, azad-2020-gapframeworks, beamer-2012-dobfs, then-2014-msbfs, dong-2024-pasgal, wen-2025-practicalbfs, blelloch-2020-parlaylib, wheatman-2024-byo |
| Parallel Cluster-BFS | arXiv:2410.17226 | forward from GBBS (S2 citers) | accepted: wang-2024-clusterbfs |
| Parallel semisort and related problems | arXiv:2304.10078 | forward from GBBS | accepted: dong-2023-semisort |
| BFSBlitz (FCPC'25) | doi:10.1145/3711708.3723444 | forward from PASGAL | missing (ACM); weak baseline in abstract |
| HisOrder (FCPC'25) | doi:10.1145/3711708.3723445 | forward from PASGAL | missing (ACM); ordering, route to r5 |
| Orionet, parallel point-to-point shortest paths (SPAA'25) | openalex:W4412480902 | forward from PASGAL | pending (high for #91) |
| Hyb-Stepping (FCPC'25) | doi:10.1145/3711708.3723447 | forward from PASGAL | pending (SSSP) |
| Ligra-DAT, edge-density threshold (TST'26) | openalex:W7212036348 | Crossref, reproduction query | pending (α/β tuning; claims up to 42%) |
| Scaling down to scale up: single-machine frameworks under hardware constraints (Computing 2025) | doi:10.1007/s00607-025-01510-2 | forward from GBBS; reproduction query | missing (closed); the only reproduction-style framework benchmark found |
| Fine-grained parallel graph algorithms can be both fast and scalable | openalex:W4416889000 | forward from GBBS | rejected: UpDown hardware |
| Graph traversal on tensor cores; DiggerBees; Edgeway | – | GBBS/PASGAL citers | rejected: GPU |
| Parallel BFS for large-scale graph processing (IJACSA'26); hybrid degree-aware traversal (IC3SIS'26) | – | GBBS/PASGAL citers | rejected: low-tier venues, no reference baselines |
| Parallel integer sort (PPoPP'24) | doi:10.1145/3627535.3638483 | forward from GBBS | pending, marginal (ingest; r5) |
| Scaling parallel algorithms to massive datasets using multi-SSD machines (SPAA'25) | doi:10.1145/3694906.3743308 | forward from GBBS | rejected for r2: route to r1-ooc |
| Read-only semi-external model (APOCS'21) | doi:10.1137/1.9781611976489.6 | frameworks helper | pending (high; shared with r1-ooc) |
| Rust core-decomposition library (BigData'25) | doi:10.1109/BigData66926.2025.11402436 | frameworks helper | pending (k-core; Rust) |
| Parallel contraction hierarchies (ICS'25) | doi:10.1145/3721145.3725744 | forward from GBBS; wen-2025 | pending (#91) |
| Multi-bucket queues (SPAA'24); SMBQ (CCPE'26); waste-efficient work stealing (PPoPP'26) | – | GBBS citers | pending, marginal |
| PaC-trees, Aspen, CPAM, Terrace | – | BYO references | rejected for r2: route to r9-dynamic |
| Wasp (SC'25) | doi:10.1145/3712285.3759872 | seed | accepted: dantonio-2025-wasp (CC-BY copy at Chalmers) |
| PKC (IPDPSW'17) | doi:10.1109/IPDPSW.2017.151 | seed | accepted (secondary): kabir-2017-pkc; full text missing |
| ParK (BigData'14) | doi:10.1109/BigData.2014.7004366 | seed | accepted (secondary): dasari-2014-park; full text missing |
| SuiteSparse:GraphBLAS Alg. 1037 | doi:10.1145/3577195 | seed | accepted: davis-2023-graphblas1037 (repository preprint) |
| SuiteSparse:GraphBLAS Alg. 1000 | doi:10.1145/3322125 | backward from 1037 | accepted: davis-2019-graphblas1000 (marginal) |
| Gill et al., Optane (VLDB'20) | arXiv:1904.07162 | earlier review | accepted: gill-2020-optane |
| FAST-BCC (PPoPP'23) | arXiv:2301.01356 | earlier review | accepted: dong-2023-fastbcc |
| Toggle Tree (arXiv 2611.33738) | arXiv:2611.33738 | forward from Liu k-core and BGSS | accepted: jiang-2026-toggletree |
| FastCC (TACO'26) | doi:10.1145/3803020 | forward from ConnectIt | accepted (abstract): jia-2026-fastcc; full text missing |
| Fast-SCC (SSRN 2026) | doi:10.2139/ssrn.6277055 | forward from BGSS | accepted (abstract): luo-2026-fastscc |
| Rebo (IPDPS'26) | doi:10.1109/IPDPS65963.2026.00088 | forward from propagation blocking | accepted (abstract): chen-2026-rebo; full text missing |
| FCPC'25 contest papers (7) | doi:10.1145/3711708.3723443–3723452 | forward from PASGAL | rejected: serial or unnamed baselines (abstracts); full texts ACM-only |
| Toward efficient asynchronous SSSP (IPDPSW'25) | doi:10.1109/IPDPSW66978.2025.00220 | Wasp lineage | rejected: superseded by the SC'25 full text |
| ConnectIt; Afforest; deterministic union-find; BGSS SCC; Liu k-core; Liu batched; SemiCore; Montresor; Khaouid; internally deterministic; priority updates; phase-concurrent hash; Deterministic Galois; Demmel–Nguyen | see cards | seeds, earlier review | accepted: dhulipala-2020-connectit, sutton-2018-afforest, fedorov-2023-detunionfind, wang-2023-scc, liu-2025-kcore, liu-2024-kcore-batched, wen-2016-semicore, montresor-2013-distkcore, khaouid-2015-kcore-pc, blelloch-2012-internaldet, shun-2013-priorityupdate, shun-2014-phasehash, nguyen-2014-detgalois, demmel-2015-reprosum |
| Contour connectivity | arXiv:2311.02811 | forward from ConnectIt | rejected: ConnectIt re-integrated into Chapel/Arachne, not the reference build; 1.4× claim |
| Two choices suffice: k-out sampling for k ≥ 2 | arXiv:2610.42067 | forward from ConnectIt | pending (theory behind our 2-out sampling) |
| A Rust core-decomposition library | arXiv:2512.00233 | forward from Liu k-core | rejected: compared only with NetworkX and itself |
| A deterministic work–depth tradeoff for SCC (SPAA'25) | doi:10.1145/3694906.3743350 | forward from BGSS | missing (ACM); theory |
| HistCore (ICDE'26), Geld (GPU D-core) | – | forward from Liu k-core | rejected: GPU |
| Sub-polynomial parameterized k-core; k-core community search; FirmCore; minimal cores | – | forward from Liu k-core | rejected: theory or other problems |
| Batch-dynamic connectivity (arXiv 2411.11781); BTS distributed union-find; machine-verified DSU | – | forward from ConnectIt | rejected: dynamic, distributed or verification (monitor) |
| Performance-driven optimization of parallel BFS | arXiv:2503.00430 | forward from BGSS | pending (BFS) |
| K-core decomposition on super large graphs with limited resources | arXiv (2021) | evaluation query | pending (high: a direct m3-03 competitor) |
| Experimental evaluation of distributed k-core decomposition | arXiv (2024) | evaluation query | pending (pass counts) |
| Lü et al., the h-index of a network node | doi:10.1038/ncomms10168 | Crossref | pending (h-index convergence) |
| EMCore; Sarıyüce streaming k-core | – | SemiCore and Liu references | rejected: superseded / incremental |
| Semi-external SCC | search term | BGSS gap | pending search |
| ρ-stepping; Mind the Gap; AdaMW; Δ-stepping; ordered GraphIt; MultiQueues; Engineering MultiQueues; Stealing MultiQueues; LAGraph; push-pull GraphBLAS; Galois; Rusty-PBBS; fearless Rust | see cards | seeds, earlier review | accepted: dong-2021-rho-stepping, dantonio-2026-mind-the-gap, dantonio-2025-adamw, meyer-1998-delta-stepping, zhang-2020-ordered-graphit, rihani-2015-multiqueues, williams-2021-engineering-multiqueues, postnikova-2022-smq, szarnyas-2021-lagraph, yang-2018-graphblas-pushpull, nguyen-2013-galois, abdi-2023-rusty-pbbs, abdi-2024-fearless-rust |
| Multi Bucket Queues (SPAA'24) | doi:10.1145/3626183.3659962 | forward from ordered GraphIt | accepted: zhang-2024-mbq |
| PD3, decreasing Δ-stepping (HPEC'24) | doi:10.1109/HPEC62836.2024.10938422 | negative-results query | accepted: hassan-2024-pd3 |
| Δ-stepping journal version (J. Algorithms 2003) | doi:10.1016/S0196-6774(03)00076-2 | seed | missing (Elsevier open archive; script access blocked) |
| Hyb-Stepping (FCPC'25) | doi:10.1145/3711708.3723447 | forward from ρ-stepping | missing (ACM, CC-BY) |
| Adaptive optimizations for parallel SSSP (FCPC'25) | doi:10.1145/3711708.3723450 | forward from ρ-stepping | missing (ACM) |
| QPID strict concurrent PQ (SPAA'26 BA) | doi:10.1145/3816782.3819208 | forward from ρ-stepping | missing (ACM, CC-BY) |
| Adaptive Δ-stepping in OpenMP (RI2C'23) | doi:10.1109/RI2C60382.2023.10355995 | forward from ρ-stepping | pending, low |
| Walzer, Williams, exact analysis of the MultiQueue | arXiv:2410.08714 | AdaMW references | pending (theory) |
| Meyer, Buckets strike back (IPDPS'02); Radius stepping (SPAA'16) | – | ρ-stepping references | pending |
| Sridhar et al., Δ-stepping in GraphBLAS | arXiv:1911.06895 | LAGraph code | pending |
| LLP framework (Δ from the median weight) | arXiv:2603.13147 | negative-results query | pending |
| Bu, Kang, Shin, topology and edge-weight interplay | – | Mind the Gap reference | pending (weight generators) |
| Optimized priority scheduling thesis (Toronto 2026) | TSpace 1807/153967 | author page | pending |
| PMOD (Yesil et al.) | – | Stealing MQ references | pending |
| FrontOrder (ICDE'25) | doi:10.1109/ICDE65448.2025.00258 | forward from ordered GraphIt | rejected for r2: route to r5 (ordering) |
| (k,ρ)-shortcut theory; high-probability work-efficient algorithms | arXiv:2402.07771; arXiv:2605.13474 | forward from ρ-stepping | rejected: theory |
| MLMQ (GPU), bucket-aware async GPU SSSP, bidirectional A* GPU, multi-GPU Bellman–Ford | – | forward from ρ-stepping | rejected: GPU |
| Communication-efficient Δ-stepping (WiMob'23) | – | forward from ρ-stepping | rejected: distributed |
| OPMOS / MPMOS | arXiv:2411.16667 | adjacent-community query | rejected: multi-objective |
| A heuristic algorithm for shortest path search | arXiv:2506.19349 | forward from ρ-stepping | pending, low |
| Shun–Tangwongsan; LOTUS; MGT; EmptyHeaded; Peregrine; Sandslash; GraphMineSuite; HyperBall; KADABRA; SILVAN; Bavarian; Brandes; PLL; ADS/HIP; Oasis | see cards | seeds, coverage gaps | accepted: shun-2015-triangles, koohi-2022-lotus, hu-2013-mgt, aberger-2016-emptyheaded, jamshidi-2020-peregrine, chen-2021-sandslash, besta-2021-graphminesuite, boldi-2013-hyperball, borassi-2016-kadabra, pellegrina-2021-silvan, cousins-2021-bavarian, brandes-2001-betweenness, akiba-2013-pll, cohen-2014-ads-hip, yang-2025-oasis |
| Parallel adaptive sampling with almost no synchronization (Euro-Par'19) | arXiv:1903.09422 | forward from KADABRA | accepted: vandergrinten-2019-parallel-adaptive |
| I/O-efficient triangle listing and counting (TODS 2014) | cse.cuhk.edu.hk/~taoyf/paper/tods14-triangle.pdf | MGT search | pending (read when #51 starts) |
| PDTL (2015) | – | #51 text | pending |
| Cover-edge triangle counting, 11 parallel methods compared (2024) | arXiv:2403.02997 | reproduction query | pending (an independent comparison) |
| Graphyti semi-external triangle counting | arXiv:1907.03335 | out-of-core query | pending |
| Efficient and adaptive estimation of local triadic coefficients (VLDB'25) | arXiv:2507.07536 | forward from KADABRA | pending (approximate LCC variant) |
| HoneyComb parallel WCOJ (SIGMOD'25) | doi:10.1145/3725307 | WCOJ query | missing (ACM) |
| Algebraic subgraph counting | arXiv:2606.29128 | WCOJ query | pending, only if motifs enter scope |
| Free Join; cuMatch; per-split plans; WCOJ superpowers; graph widths | various | WCOJ query | rejected: DB engines, GPU or theory |
| TC-Stream; ToT; lock-free GPU TC; PRISM; TCSG; hypergraph simplices; trillion-scale datasets; MS-BioGraphs | various | LOTUS forward, out-of-core query | rejected: GPU, hardware, streaming, hypergraphs or datasets |
| GPU HyperBall for visibility graphs | arXiv:2604.08374 | HyperBall forward | rejected: GPU (note its streamed LEB128 CSR) |
| Graph models for Bitcoin and large-distance analysis (TNSE 2026) | doi:10.1109/TNSE.2026.3743291 | HyperBall forward | pending (high-diameter HyperBall use) |
| Akiba–Yano, compact graph neighbourhood sketching (KDD'16) | – | Oasis reference | pending |
| Scaling betweenness approximation with MPI adaptive sampling (IPDPS'20) | arXiv:1910.11039 | forward from KADABRA | pending (orkut and Friendster at ε = 10⁻³; worth a full card) |
| Balanced bidirectional BFS on scale-free networks; bidirectional Dijkstra is instance-optimal; sublinear approximate shortest paths | arXiv:2410.22186; arXiv:2410.14638; arXiv:2406.08624 | forward from KADABRA | pending (#91, #96) |
| Matta et al., comparing betweenness approximations (2019) | doi:10.1186/s40649-019-0062-5 | reproduction query | pending (open benchmark) |
| Riondato–Kornaropoulos (DMKD 2016); Brandes–Pich 2007; PSL (SIGMOD'19); ALT (SODA'05) | – | KADABRA and PLL references | pending |
| Random-radius ball method for closeness (AAAI'17) | doi:10.1609/aaai.v31i1.10498 | sketch query | missing (anti-bot page); claims HyperBall is biased |
| About 20 learned, temporal, group or percolation centrality papers; dynamic 2-hop; Wikipedia ranking; distance-count matrices | various | KADABRA and HyperBall forward | rejected: no guarantee, other measures or out of scope |
| Citation-graph pass, 2 hops, 23 seeds (`citegraph/seeds.txt`) | – | PROTOCOL.md | pending: OpenAlex keyless budget spent on 2026-11-30; the coordinator runs it once a key is in place |
| OpenAlex forward hops: `filter=cites:` W2802440256 (GBBS SPAA), W3161374268 (GBBS TOPC), W4396812314 (PASGAL), and the seeds of every reader batch | – | readers | pending (same reason; Semantic Scholar was used instead and may miss citers) |
