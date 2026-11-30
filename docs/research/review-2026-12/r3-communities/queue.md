# r3-communities: queue

## Scope

- **Question.** What is the state of the art for everything Everygraph is or plans in
  community detection and hierarchies: deterministic parallel Leiden (D14, D15), Leiden out
  of core (D11, m4-04), aggregation, weights and objectives (m4-02), quality gates (m4-05),
  the hierarchy artifact and the map hierarchy (D16, m4-06, m4-07, m4-10, m4-11, m4-17,
  m4-18), community tools and statistics (m4-08, m4-16), label propagation (m4-09), the
  determinism contract (m4-15), the performance pass (m4-12, m4-19)? Central: can a
  deterministic Leiden be designed for I/O locality out of core?
- **Terms.** Leiden, Louvain, modularity, CPM, local moving, refinement, synchronous
  sub-rounds, deterministic parallel, colouring, afterburner, swap prevention, label
  propagation, semi-external, external memory, out-of-core, streaming clustering,
  restreaming, buffered streaming, block-asynchronous, semi-synchronous, Gauss–Seidel,
  vertex ordering, locality, graph contraction, aggregation; significance, null model,
  configuration model, description length, surprise, stability, consensus, ensemble,
  well-connectedness, resolution limit, multiresolution, Markov stability, hierarchy,
  dendrogram, nested SBM, hierarchical map equation, descriptive vs inferential,
  coarse-graining, visualization of group structure.
- **Adjacent communities.** Graph partitioning (KaHIP, Mt-KaHyPar, KaMinPar, TeraPart,
  HeiStream); numerical linear algebra (block relaxation); statistical physics (SBM
  detectability, BP); single-cell analysis (Leiden reproducibility); visualization.
- **Include.** Works with a method, a measurement or a negative result on: modularity/CPM
  optimization at ≥ 10^7 edges; determinism or reproducibility of parallel clustering;
  out-of-core, semi-external or streaming clustering; schedules that trade conflicts for
  locality; quality, stability and significance of partitions and hierarchies;
  hierarchies built for navigation or visualization.
- **Exclude.** Overlapping-community methods without a disjoint variant; GNN-based
  community detection (no deterministic, budgeted form; reason recorded per row);
  distributed-only systems unless a single-machine lesson transfers; GPU-only methods
  unless a technique transfers; dynamic graphs (r9-dynamic) except id tracking.
- **Review scale.** Full survey: 50+ works read in full where the literature exists.
- **Stopping rule.** Two search passes in a row with different query families and
  one-hop forward/backward chasing from the five most relevant works find no technique
  that changes a decision; then the anti-echo-chamber checks of PROTOCOL.md.
- **Status at checkpoint 2 (2026-11-30).** Not saturated; 51 cards, 27 full reads; both citation graphs triaged (below); a third search pass is due (synthesis § 8).
- **Status at checkpoint 1 (2026-11-30).** Not saturated. 40 cards. Pass 1 (out of core,
  deterministic schedules) done; pass 2 (quality, significance, maps) partly done; the
  citation-graph passes (`citegraph/`) are pending: OpenAlex's shared budget was spent; one-hop chasing done by hand for
  pLeiden, DSLM, Mt-KaHyPar, Zhang–Moore, clust-libreville-rs. The pending rows below are
  the frontier not yet expanded. Every DOI in the pending rows was checked against OpenAlex
  (`api.openalex.org/works/doi:…`) on 2026-11-30: all 18 resolve to the titles given.

## Candidates

| title | id | found via | decision |
|---|---|---|---|
| From Louvain to Leiden | 10.1038/s41598-019-41695-z | seed | accepted (traag-2019-leiden) |
| GVE-Leiden | 10.1145/3673038.3673146 | seed | accepted (sahu-2024-gveleiden) |
| pLouvain/pLeiden | arXiv 2608.01503 | seed | accepted (gilbert-2026-pleiden) |
| DSLM | 10.1007/978-3-319-96983-1_50 | seed | accepted (hamann-2018-dslm) |
| PLM/PLP | 10.1109/TPDS.2015.2390633 | seed | accepted (staudt-2016-plm) |
| Deterministic Mt-KaHyPar | 10.1007/978-3-031-12597-3_19 | seed | accepted (gottesburen-2022-detmtkahypar) |
| DetJet / deterministic coarsening | arXiv 2504.12013 | seed | accepted (krause-2025-detjet) |
| CluStRE | 10.4230/LIPIcs.SEA.2025.11 | seed | accepted (chhabra-2025-clustre) |
| Semi-external partitioning and clustering | 10.1137/1.9781611973754.4 | earlier review | accepted (akhremtsev-2014-semiexternal) |
| Graphyti | arXiv 1907.03335 | earlier review | accepted (mhembere-2019-graphyti) |
| Grappolo | 10.1016/j.parco.2015.03.003 | earlier review | accepted (lu-2015-grappolo) |
| Parallel correlation clustering | 10.14778/3476249.3476282 | earlier review | accepted (shi-2021-parcorrclust) |
| Sahu, HPDC'26 tracking | 10.1145/3806645.3807601 | seed | accepted (sahu-2026-tracking); read in full (owner download, 2026-11-30) |
| Sahu, HPDC'26 low-memory LPA | 10.1145/3806645.3807602 | OpenAlex author query | accepted (sahu-2026-lowmemlpa); ACM text read in full (owner download, 2026-11-30) |
| Sahu, weighted sketches | 10.1109/ipdpsw71298.2026.00082 | OpenAlex author query | accepted (sahu-2024-sketches) |
| Vertex reordering study | 10.1109/IISWC50251.2020.00031 | web search (reordering Louvain) | accepted (barik-2020-reordering) |
| clust-libreville-rs | 10.5281/zenodo.23516379 | web search (reproducibility, failures) | accepted (clustlibreville-2026) |
| Zhang–Moore significance | 10.1073/pnas.1409770111 | seed | accepted (zhang-2014-significant) |
| Guimerà modularity fluctuations | 10.1103/PhysRevE.70.025101 | backward from zhang-2014 | accepted (guimera-2004-fluctuations) |
| Well-connectedness | 10.1371/journal.pcsy.0000009 | web search | accepted (park-2024-wellconnected) |
| Many facets | 10.1007/s41109-017-0023-6 | seed | accepted (schaub-2017-facets) |
| Modularity is force-directed layout | 10.1103/PhysRevE.79.026102 | seed | accepted (noack-2009-layout) |
| Multiresolution consensus | 10.1038/s41598-018-21352-7 | seed | accepted (jeub-2018-consensus) |
| Consensus clustering | 10.1038/srep00336 | seed | accepted (lancichinetti-2012-consensus) |
| FastEnsemble | 10.1371/journal.pcsy.0000069 | seed | accepted (tabatabaee-2025-fastensemble) |
| Significant scales | 10.1038/srep02930 | backward from leidenalg | accepted (traag-2013-significant-scales) |
| WCC/CM at extreme scale | Applied Network Science 2026 | web search | accepted (dindoost-2026-wcc), abstract only |
| Good et al. degeneracy | 10.1103/PhysRevE.81.046106 | earlier review | accepted (good-2010-degeneracy) |
| Peixoto descriptive vs inferential | arXiv 2112.00183 | earlier review | accepted (peixoto-2021-descriptive) |
| Nested SBM | 10.1103/PhysRevX.4.011047 | earlier review | accepted (peixoto-2014-nestedsbm) |
| Hierarchical map equation | 10.1371/journal.pone.0018209 | earlier review | accepted (rosvall-2011-hierinfomap) |
| Ground-truth communities | 10.1109/ICDM.2012.138 | earlier review | accepted (yang-2012-groundtruth) |
| Resolution limit | 10.1073/pnas.0605965104 | earlier review | accepted (fortunato-2007-resolution) |
| CPM | 10.1103/PhysRevE.84.016114 | earlier review | accepted (traag-2011-cpm) |
| Modularity heuristics vs exact | arXiv 2310.10898 | earlier review | accepted (aref-2023-heuristics) |
| Peel, Larremore, Clauset: ground truth about metadata | 10.1126/sciadv.1602548 | forward/backward (assess.rs, yang-2012) | accepted (peel-2017-metadata) |
| Ghasemian, Hosseinmardi, Clauset: overfit and underfit | 10.1109/TKDE.2019.2911585 | seed list | accepted, frontier: arXiv PDF downloaded (`papers/r3-communities/2019-ghasemian-overfit.pdf`), not read this round |
| Gates et al.: element-centric clustering comparison (CluSim) | 10.1038/s41598-019-44892-y | seed list (hierarchy comparison) | accepted (gates-2019-clusim), full |
| Calatayud et al.: solution landscape | 10.1103/PhysRevE.100.052308 | backward from good-2010 | pending |
| Rosvall, Bergstrom: mapping change (bootstrap significance, alluvial) | 10.1371/journal.pone.0008694 | seed list | pending |
| Delvenne, Yaliraki, Barahona: Markov stability | 10.1073/pnas.0903215107 | schaub-2017 | pending |
| Arnaudon et al.: PyGenStability | arXiv 2303.05385 | clustlibreville-2026 | pending |
| Kojaku, Masuda: qstest | 10.1038/s41598-018-25560-z | seed list | pending |
| Lancichinetti, Radicchi, Ramasco: C-score, OSLOM | 10.1103/PhysRevE.81.046110 | clustlibreville-2026 assess.rs | accepted, frontier: arXiv PDF downloaded, not read |
| Peixoto 2017: microcanonical SBM | 10.1103/PhysRevE.95.012317 | clustlibreville-2026 assess.rs | accepted (peixoto-2017-microcanonical) |
| Karrer, Newman: DC-SBM | 10.1103/PhysRevE.83.016107 | clustlibreville-2026 assess.rs | pending |
| Weir et al.: CHAMP | 10.3390/a10030093 | clustlibreville-2026 | pending |
| Reichardt, Bornholdt: When are networks truly modular? | 10.1016/j.physd.2006.09.009 | guimera-2004 | pending |
| Riolo, Newman: consistency of community structure | 10.1103/PhysRevE.101.052306 | seed list | accepted (riolo-2020-consistency), full |
| Cordasco, Gargano: semi-synchronous LPA | arXiv 1103.4550 | web search (block hybrid) | accepted (cordasco-2011-semisync) |
| Anzt, Dongarra et al.: block-asynchronous relaxation on GPUs | Euro-Par 2012 | web search (block hybrid) | accepted (anzt-2012-blockasync), abstract: kept as analogy only; supports no decision on its own |
| Arai et al.: Rabbit Order | 10.1109/IPDPS.2016.110 | barik-2020 | pending |
| KaMinPar (Gottesbüren et al.) | arXiv 2105.02022 | earlier review (abstract) | pending (deterministic LP in KaMinPar?) |
| TeraPart (Salwasser et al.) | arXiv 2410.19119 | earlier review | accepted (salwasser-2024-terapart) |
| HeiStream (Faraj, Schulz) | 10.1145/3546911 (arXiv 2102.09384) | web search (buffered streaming) | pending |
| BuffCut | arXiv 2602.21248 | web search | pending |
| Nguyen: NetworKit ParallelLeiden thesis | KIT BSc 2021 | earlier review | accepted (nguyen-2021-parallelleiden), full |
| LD-Leiden v2 | arXiv 2502.18497 | earlier review | pending (secondary only) |
| Blelloch et al.: internally deterministic algorithms | PPoPP 2012 | earlier review | pending (secondary only) |
| leiden-rs 0.8.1 | crates.io | clustlibreville-2026 | pending (code read) |
| graspologic hierarchical_leiden | code | earlier review | pending (re-read for m4-07) |
| Waltman, van Eck: publication-level classification | arXiv 1203.0532 | earlier review | pending (re-read for m4-07 levels) |
| ASK-GraphView | 10.1109/TVCG.2006.120 | earlier review | pending (shared with r4-maps) |
| Vehlow et al.: visualizing group structures in graphs (survey) | 10.1111/cgf.12872 | seed list | pending (shared with r4-maps) |
| Fortunato, Newman: 20 years of network community detection | 10.1038/s41567-022-01716-7 | seed list | pending |
| Traag, Šubelj: fast label propagation (FLPA) | 10.1038/s41598-023-29610-z | adjacent (m4-09) | accepted (traag-2023-flpa), full |
| Raghavan et al.: LPA | arXiv 0709.2938 | earlier review | pending (m4-09) |
| Verweij: Faster community detection without loss of quality (lock-free parallel Leiden, LIACS MSc 2020) | theses.liacs.nl/pdf/2019-2020-VerweijGeerten.pdf | web search (failures) | pending |
| Ghosh et al.: Vite distributed Louvain | IPDPS 2018 | web search | rejected: distributed; the colouring lesson is in lu-2015-grappolo |
| Que et al.: distributed Louvain | 10.1109/IPDPS.2015.59 | web search | rejected: distributed (BlueGene), no single-machine lesson beyond DSLM |
| GNN community detection | — | scope | rejected: no deterministic, budgeted form |
| gLeiden (GPU, bioinformatics) | PMC12987761 | earlier review | rejected: GPU only, no licence, no technique for us |
| Graph HAC (TeraHAC, ParHAC, SCC) | — | earlier review | rejected: similarity graphs, binary dendrograms (sota-communities § 6) |
| SCoDA | arXiv 1703.02955 | earlier review | rejected: Q 0.03 on Friendster (CluStRE's run), GPL-3.0 |
| Citation-graph candidates (citegraph/) | — | citegraph.py, 2 hops, both seed files | done: both TSVs triaged below (round 2) |

## Citation-graph triage (round 2)

Source: `/home/tux/graphlab/review-2026-12/citegraph/r3-communities-seeds-algorithms.tsv`
and `…-seeds-quality.tsv` (OpenAlex, 2 hops, 400 rows each, run by the coordinator).
Found via: "cg-alg" or "cg-qual" with the seed count in brackets. Only rows relevant to
the Scope are listed one by one; the rest are rejected by group with a reason.

| title | id | found via | decision |
|---|---|---|---|
| Deterministic Parallel High-Quality Hypergraph Partitioning (DetJet) | arXiv 2504.12013 | cg-alg (seed) | accepted (krause-2025-detjet), full |
| Revisiting Deterministic Parallel Hypergraph Partitioning (KIT thesis 2024) | 10.5445/ir/1000186721 | cg-alg [4] | accepted, frontier: PDF downloaded (`2024-maas-revisiting-det.pdf`, 92 pages), not read |
| BiPart: a parallel and deterministic hypergraph partitioner | 10.1145/3437801.3441611 | cg-alg [5] | rejected: dominated by Mt-KaHyPar-SDet and DetJet in quality and time (read in full there); ACM text not needed |
| BlasPart: deterministic parallel partitioner (DAC 2025) | 10.1109/dac63849.2025.11133010 | cg-alg [4] | rejected for now: no OA text, balanced partitioning objective; monitor |
| Parallel Louvain Algorithms with Convergence Guarantee (Niu et al., IPDPS 2026) | 10.1109/IPDPS65963.2026.00019 | cg-alg [4] | accepted (niu-2026-convergent-louvain), abstract; text missing (missing.md) |
| Engineering Asynchronous Label Propagation for Multilevel Graph Partitioning (KIT 2023) | 10.5445/ir/1000186709 | cg-alg [4] | accepted, frontier: PDF downloaded, not read (m4-09) |
| Deep Multilevel Graph Partitioning (KaMinPar journal 2026) | 10.5445/ir/1000193579 | cg-alg [10] | accepted, frontier: OA, not downloaded; ESA 2021 version in communities/ |
| On the Landscape of Graph Clustering at Scale | 10.1109/ipdpsw66978.2025.00125 | cg-alg [4] | accepted (dey-2025-landscape), full |
| C++ vs. Rust for Shared-Memory Community Detection with Leiden (UiB thesis 2025) | nva.sikt.no 0198f10e9074… | cg-alg [3] | accepted, missing: repository answered HTML to a script (missing.md) |
| Faster unfolding of communities (Traag 2015) | 10.1103/physreve.92.032801 | cg-alg [5] | accepted (traag-2015-randomneighbour), full |
| A smart local moving algorithm (Waltman, van Eck 2013) | 10.1140/epjb/e2013-40829-0 | cg-alg, cg-qual [14] | accepted, frontier: arXiv PDF downloaded, not read |
| Isolate sets partition benefits parallel Louvain | 10.1038/s41598-022-11987-y | cg-alg [5] | accepted (qie-2022-isolatesets), full |
| Partitioning Trillion Edge Graphs on Edge Devices (StreamCpi) | 10.1137/1.9781611979084.6 | cg-alg [4] | accepted (chhabra-2025-streamcpi), full |
| Scalable Community Detection (Hamann PhD, KIT 2021) | 10.5445/ir/1000133317 | cg-alg [7] | accepted, frontier: OA, not downloaded (DSLM and synchronous local moving in depth) |
| Multi-threaded modularity based graph clustering (LaSalle, Karypis 2014, Nerstrand) | 10.1016/j.jpdc.2014.09.012 | cg-alg [4] | accepted, frontier: the UMN repository link returned HTML; retry by hand |
| Cache Efficient Louvain with Local RCM (ISCC 2020) | 10.1109/iscc50000.2020.9219604 | cg-alg [5] | accepted, frontier: no OA; locality for Louvain (barik-2020 covers reordering) |
| Scaling and Quality of Modularity Optimization Methods (HPEC 2019) | 10.1109/hpec.2019.8916299 | cg-alg [5] | rejected: distributed Vite/Grappolo study; dey-2025 covers the same codes |
| Prune the Unnecessary: pull-push Louvain with edge pruning (ICPP 2020) | 10.1145/3404397.3404455 | cg-alg [8] | accepted, frontier: ACM, not fetched; pruning is already in GVE (full read) |
| Fast unfolding of communities: 15 years later (2024) | 10.1088/1742-5468/ad6139 | cg-alg [12] | accepted, frontier: review; no new technique expected |
| CPU vs GPU: GVE-Louvain and ν-Louvain (2025) | arXiv 2501.19004 | cg-alg [5] | rejected: same author group as five cards; GPU-only lessons |
| An Approach for Addressing Internally-Disconnected Communities in Louvain (Sahu 2024) | 10.2139/ssrn.4872978 | cg-alg [5] | accepted, frontier: PDF in communities/, not read this round |
| Linear-Time Multilevel Graph Partitioning via Edge Sparsification (ESA 2025) | 10.4230/lipics.esa.2025.32 | cg-alg [4] | accepted, frontier (sparsifying before clustering is a budget lever) |
| Layered label propagation (Boldi et al. 2011) | 10.1145/1963405.1963488 | cg-alg [5] | accepted, frontier: ordering for compression; r5-storage owns orderings |
| Benchmark graphs for testing community detection algorithms (LFR) | 10.1103/physreve.78.046110 | cg-alg, cg-qual [11] | accepted (lancichinetti-2008-lfr), full |
| Statistical significance of communities in networks (C-score, 2010) | 10.1103/physreve.81.046110 | cg-qual [11] | accepted, frontier: PDF downloaded, not read |
| Finding Statistically Significant Communities (OSLOM 2011) | 10.1371/journal.pone.0018961 | cg-alg [11] | accepted, frontier |
| Equivalence between modularity optimization and maximum likelihood | 10.1103/physreve.94.052315 | cg-alg, cg-qual [8] | accepted (newman-2016-equivalence), full |
| Element-centric clustering comparison | 10.1038/s41598-019-44892-y | cg-qual [7] | accepted (gates-2019-clusim), full |
| Consistency of community structure in complex networks | 10.1103/physreve.101.052306 | cg-qual [6] | accepted (riolo-2020-consistency), full |
| Revealing Consensus and Dissensus between Network Partitions (Kirkley, Newman 2021) | 10.1103/physrevx.11.021003 | cg-qual [8] | accepted, frontier: OA (APS), not read |
| Heuristic modularity maximization rarely returns an optimal partition (Aref 2023) | 10.1007/978-3-031-36027-5_48 | cg-qual [8] | duplicate of aref-2023-heuristics |
| Hierarchical community structure in networks (Schaub et al. 2023) | 10.1103/physreve.107.054305 | cg-qual [7] | accepted, frontier: OA (APS); hierarchy detection for m4-07 |
| Normalized mutual information is a biased measure (2025) | 10.1038/s41467-025-66150-8 | cg-qual [8] | accepted, frontier: OA; supports T17 |
| Analysis of Network Clustering Algorithms and Cluster Quality Metrics at Scale (2016) | 10.1371/journal.pone.0159161 | cg-alg, cg-qual [7] | accepted, frontier |
| Implicit models, latent compression, intrinsic biases, and cheap lunches (Peixoto, Kirkley 2023) | 10.1103/physreve.108.024309 | cg-qual [11] | accepted, frontier: OA; behind dey-2025's iNDL |
| Robust Markov Stability … Scale Learned (2025) | 10.1145/3757421 | cg-qual [6] | accepted, frontier (Markov stability line) |
| Exploring the solution landscape (Calatayud 2019) | 10.1103/physreve.100.052308 | cg-qual [8] | accepted, frontier: hdl.handle.net/10261/202975 |
| Large network community detection by fast label propagation | 10.1038/s41598-023-29610-z | cg-alg, cg-qual [6] | accepted (traag-2023-flpa), full |
| Stability of graph communities across time scales (Delvenne 2010) | 10.1073/pnas.0903215107 | cg-alg, cg-qual [17] | accepted, frontier (already pending) |
| Mapping Change in Large Networks (Rosvall, Bergstrom 2010) | 10.1371/journal.pone.0008694 | cg-alg, cg-qual [10] | accepted, frontier (already pending) |
| Size reduction of complex networks preserving modularity (Arenas 2007) | 10.1088/1367-2630/9/6/176 | cg-alg, cg-qual [12] | rejected: pre-processing reductions superseded by multilevel aggregation |
| Community detection in networks: A user guide (Fortunato, Hric 2016) | 10.1016/j.physrep.2016.09.002 | cg-alg, cg-qual [13] | accepted, frontier: survey for anti-echo check of the quality side |

Rejected by group, with the reason:
- Classic algorithms and early papers (Newman 2004–2006 fast greedy and spectral,
  extremal optimization, Girvan–Newman, Kernighan–Lin, Fiduccia–Mattheyses, METIS, Potts
  2004–2006, Pons–Latapy walktrap, clique percolation): background already covered by the
  base cards; no technique for a deterministic, budgeted Leiden.
- Surveys and books (Fortunato 2010, Porter 2009, Newman 2003, Boccaletti 2006, Albert–
  Barabási 2002, Coscia 2011, Schaeffer 2007, Javed 2018, the 2021–2024 reviews): no new
  technique; one recent user guide kept as frontier above.
- Overlapping, link, fuzzy and bipartite community methods (Palla 2005, Ahn 2010, SLPA,
  Lancichinetti 2009, Nicosia 2009, bipartite modularity): outside Scope (disjoint only).
- Dynamic and temporal community detection (DF Louvain, Delta-screening, DynaMo, Mucha
  2010, LabelRankT, community discovery in dynamic networks surveys): r9-dynamic owns them.
- Distributed and GPU-only systems (Vite, distributed Louvain 2015–2022, Que, HyDetect,
  multi-GPU Louvain, cuGraph primitives, Gunrock-style, GossipMap, DyG-DPCD, Arachne):
  Scope excludes them unless a single-machine lesson transfers; pLeiden and DSLM carry the
  transferable lessons.
- Hypergraph and VLSI partitioning beyond the deterministic line (flow-based refinement,
  n-level, acyclic, multi-constraint, PT-Scotch, hMetis, Zoltan, Jet GPU): partitioning
  objective; the deterministic techniques are taken from DetJet and SDet.
- Applications (brain networks, metabolism, ecology, PPI, Facebook100, political blogs,
  air transport, T-cell repertoires, warehouses, recommendations): no method.
- GNN and deep-learning community detection (TNNLS 2022 survey, GNN-inspired, neural
  embeddings 2024, graph clustering with GNNs): Scope exclusion (no deterministic,
  budgeted form).
- Core–periphery, nestedness, link prediction, multilayer networks: outside Scope.
- Datasets and tools (SuiteSparse, KONECT, Network Repository, WebGraph, UbiCrawler,
  igraph, NetworKit, CDLIB, TBB): no method to review; r12/r6 own tools.

Pending citation-graph passes: none run this round (the coordinator holds the budget).
A third pass should seed from the round-2 full reads (Niu 2026, dey-2025, gates-2019,
riolo-2020, chhabra-2025-streamcpi).
