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
| Sahu, HPDC'26 tracking | 10.1145/3806645.3807601 | seed | accepted (sahu-2026-tracking); ACM text missing |
| Sahu, HPDC'26 low-memory LPA | 10.1145/3806645.3807602 | OpenAlex author query | accepted (sahu-2026-lowmemlpa); ACM text missing |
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
| Ghasemian, Hosseinmardi, Clauset: overfit and underfit | 10.1109/TKDE.2019.2911585 | seed list | pending |
| Gates et al.: element-centric clustering comparison (CluSim) | 10.1038/s41598-019-44892-y | seed list (hierarchy comparison) | pending |
| Calatayud et al.: solution landscape | 10.1103/PhysRevE.100.052308 | backward from good-2010 | pending |
| Rosvall, Bergstrom: mapping change (bootstrap significance, alluvial) | 10.1371/journal.pone.0008694 | seed list | pending |
| Delvenne, Yaliraki, Barahona: Markov stability | 10.1073/pnas.0903215107 | schaub-2017 | pending |
| Arnaudon et al.: PyGenStability | arXiv 2303.05385 | clustlibreville-2026 | pending |
| Kojaku, Masuda: qstest | 10.1038/s41598-018-25560-z | seed list | pending |
| Lancichinetti, Radicchi, Ramasco: C-score, OSLOM | 10.1103/PhysRevE.81.046110 | clustlibreville-2026 assess.rs | pending |
| Peixoto 2017: microcanonical SBM | 10.1103/PhysRevE.95.012317 | clustlibreville-2026 assess.rs | accepted (peixoto-2017-microcanonical) |
| Karrer, Newman: DC-SBM | 10.1103/PhysRevE.83.016107 | clustlibreville-2026 assess.rs | pending |
| Weir et al.: CHAMP | 10.3390/a10030093 | clustlibreville-2026 | pending |
| Reichardt, Bornholdt: When are networks truly modular? | 10.1016/j.physd.2006.09.009 | guimera-2004 | pending |
| Riolo, Newman: consistency of community structure | 10.1103/PhysRevE.101.052306 | seed list | pending |
| Cordasco, Gargano: semi-synchronous LPA | arXiv 1103.4550 | web search (block hybrid) | accepted (cordasco-2011-semisync) |
| Anzt, Dongarra et al.: block-asynchronous relaxation on GPUs | Euro-Par 2012 | web search (block hybrid) | accepted (anzt-2012-blockasync), abstract level: asynchronous across blocks, only an analogy |
| Arai et al.: Rabbit Order | 10.1109/IPDPS.2016.110 | barik-2020 | pending |
| KaMinPar (Gottesbüren et al.) | arXiv 2105.02022 | earlier review (abstract) | pending (deterministic LP in KaMinPar?) |
| TeraPart (Salwasser et al.) | arXiv 2410.19119 | earlier review | accepted (salwasser-2024-terapart) |
| HeiStream (Faraj, Schulz) | 10.1145/3546911 (arXiv 2102.09384) | web search (buffered streaming) | pending |
| BuffCut | arXiv 2602.21248 | web search | pending |
| Nguyen: NetworKit ParallelLeiden thesis | KIT BSc 2021 | earlier review | pending (re-read for the refinement) |
| LD-Leiden v2 | arXiv 2502.18497 | earlier review | pending (secondary only) |
| Blelloch et al.: internally deterministic algorithms | PPoPP 2012 | earlier review | pending (secondary only) |
| leiden-rs 0.8.1 | crates.io | clustlibreville-2026 | pending (code read) |
| graspologic hierarchical_leiden | code | earlier review | pending (re-read for m4-07) |
| Waltman, van Eck: publication-level classification | arXiv 1203.0532 | earlier review | pending (re-read for m4-07 levels) |
| ASK-GraphView | 10.1109/TVCG.2006.120 | earlier review | pending (shared with r4-maps) |
| Vehlow et al.: visualizing group structures in graphs (survey) | 10.1111/cgf.12872 | seed list | pending (shared with r4-maps) |
| Fortunato, Newman: 20 years of network community detection | 10.1038/s41567-022-01716-7 | seed list | pending |
| Traag, Šubelj: fast label propagation (FLPA) | 10.1038/s41598-023-29610-z | adjacent (m4-09) | pending |
| Raghavan et al.: LPA | arXiv 0709.2938 | earlier review | pending (m4-09) |
| Verweij: Faster community detection without loss of quality (lock-free parallel Leiden, LIACS MSc 2020) | theses.liacs.nl/pdf/2019-2020-VerweijGeerten.pdf | web search (failures) | pending |
| Ghosh et al.: Vite distributed Louvain | IPDPS 2018 | web search | rejected: distributed; the colouring lesson is in lu-2015-grappolo |
| Que et al.: distributed Louvain | 10.1109/IPDPS.2015.59 | web search | rejected: distributed (BlueGene), no single-machine lesson beyond DSLM |
| GNN community detection | — | scope | rejected: no deterministic, budgeted form |
| gLeiden (GPU, bioinformatics) | PMC12987761 | earlier review | rejected: GPU only, no licence, no technique for us |
| Graph HAC (TeraHAC, ParHAC, SCC) | — | earlier review | rejected: similarity graphs, binary dendrograms (sota-communities § 6) |
| SCoDA | arXiv 1703.02955 | earlier review | rejected: Q 0.03 on Friendster (CluStRE's run), GPL-3.0 |
| Citation-graph candidates (citegraph/) | — | citegraph.py, 2 hops, both seed files | pending: not run; OpenAlex's shared keyless budget was spent (brief, third addendum); the coordinator runs both passes with a key |
