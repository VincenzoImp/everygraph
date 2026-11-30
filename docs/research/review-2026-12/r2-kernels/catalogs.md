# r2-kernels: algorithm catalogs, checked against current documentation and code

Read on 2026-11-30 by a reader agent of this area (Opus, medium) from each library's
current documentation and from shallow clones under
`/home/tux/graphlab/scratch/competitors/`. It replaces the from-memory columns of
`/home/tux/graphlab/review-2026-12/algorithms.txt` § 3. Spot-checked by the area
author: GBBS `benchmarks/` listing (no k-truss; `SSBetweenessCentrality` is single
source), LAGraph `src/algorithm/` listing, NetworKit `include/networkit/` modules, Icebug
`Graph = ReferenceGraph`. The other cells rest on the reader's report.

Cell codes: Y exact; A approximate or sampled; P parallel (verified); g GPU only;
C++ only in the cuGraph C++ API; e LAGraph `experimental/`; N absent from what was read;
? not verified. NetworkX (except the nx-parallel backend), igraph, BGL and JGraphT run
on one thread unless P is shown.

Columns: NX NetworkX 3.7; NK NetworKit 11.3 (clone 0c622017); IG igraph C 1.0.1 /
python-igraph 1.0.0; GT graph-tool 4.0; GDS Neo4j GDS 2026.10–11; CU cuGraph 26.10;
LA LAGraph 1.2.2 (7543de1); GB GBBS dbd1dca; BGL Boost 1.89 docs + default branch;
JG JGraphT 1.5.2; LB Ladybug 0.23.1 (algo extension); IB Icebug 13.6 (3299989).

```
family            NX   NK    IG   GT   GDS  CU     LA    GB   BGL  JG   LB   IB
WCC               Y    YP    Y    Y    YP   Yg     YP    YP   Y    Y    Y    YP
SCC               Y    Y     Y    Y    Y    Yg     Ye    YP   Y    Y    Y    Y
bicon/AP/bridges  Y    Y(1)  Y    Y    Y(2) N      N     YP   Y(3) Y    N    Y(1)
BFS               Y    Y     Y    Y    YP   YgP    YP    YP   Y    Y    ?    Y
SSSP Dij/delta    Y    Y     Y    Y    YP   Yg     YP    YP   Y    Y(4) ?    Y
all-pairs         Y    YP    Y    Y    YP   N(5)   N     N    Y    Y    N    YP
A*                Y    Y     Y    ?    Y    N      N     N    Y    Y    N    Y
k-shortest Yen    Y    N     Y    Y    YP   N      N     N    N    Y    N    N
p2p/bidirect.     Y    Y     Y(6) Y    Y(6) Y(6)   N     N    N    Y    ?    Y
diameter/ecc      Y+A  Y+A   Y+A  Y+A  N    N      Ye+Ae N    Y    Y    N    Y+A
PageRank          Y    YP    Y    YP   YP   YgP    YP    YP   Y    Y    YP   YP
personalized PR   Y    A(7)  Y    YP   YP   Yg     ?     N    N    ?    N    A+Y(8)
eigenvector       Y    YP    Y    Y    YP   Yg     N     N    N    Y    N    YP
Katz              Y    YP    N    Y    N    Yg     N     N    N    Y    N    YP
HITS              Y    N     Y    Y    YP   Yg     Ye    N    N    N    N    N
betweenness       Y+A  YP+AP Y(9) YP+A YP+A YgP+A  AP    N(10) Y   Y    N    YP+AP
closeness         Y    YP+A  Y    Y    YP   N      N     N    Y    Y    N    YP
harmonic          Y    YP    Y    ?    YP   N      N     N    N    Y    N    YP
HyperBall/NF      N    A(11) N    N    N    N      N     N    N    N    N    A(11)
triangles/LCC     Y    YP    Y    Y    YP   Yg(12) YP+e  YP   Y(13) Y(13) N   YP
k-core            Y    YP    Y    Y    YP   Yg     Ye    YP   Y    Y    Y    YP
k-truss           Y    N     Y(14) Y   N    Yg     Ye    N    N    N    N    N
densest subgraph  A    N     N    A    N    N      N     AP   N    Y    N    N
cliques           Y    Y     Y    Y    YP(15) N    N     YP(15) Y Y    N    Y
MIS               Y    YP    Y    Y    N    Yg C++ Ye    YP   N    N(16) N   YP
matching          Y    YP    Y(17) Y   N    Ag C++ Ye    YP   Y    Y    N    YP
colouring         Y    Y(18) Y    Y    YP   Yg C++ Ye    YP   Y    Y    N    ?
motifs/triads     Y(19) N(20) Y   Y    N    N      Ye(21) Y(22) N   N    N    N
label propagation Y    YP    Y    Y    YP   N      Ye    YP   N    Y    Y    YP
Louvain           Y    YP    Y    N    YP   Yg     N     N    Y(23) N   YP   YP
Leiden            Y    YP    Y    N    YP   Yg     N     N    N    N    Y    YP
Infomap/map eq.   N    YP(24) Y   Y(24) N   N      N     N    N    N    N    YP
overlapping       Y(25) Y(25) N   Y(25) YP(25) N   N     N    N    N    N    Y
SBM inference     N    N     N    Y    N    N      N     N    N    N    N    N
NMI/ARI           N    Y     Y(26) Y   N    N      N     N    N    N    N    Y
conductance       Y    Y     N    Y    Y    A(27)  e(27) N    N    N    N    Y
Jaccard/AA/LP     Y    Y     Y    Y    Y    Yg(28) N     Y(29) N   Y    N    Y
node-sim top-k    Y(30) N    N    Y    YP   Yg     N     N    N    N    N    N
MST/span.forest   Y    Y     Y    Y    Y    Yg     Ye    YP   Y    Y    Y    Y
max-flow/min-cut  Y    Y     Y    Y    YP   N      Ye    N    Y    Y    N    Y(31)
topo sort/DAG     Y    Y     Y    Y    YP   Yg C++ N     N    Y    Y    N    Y
assortativity     Y    Y     Y    Y    N    N      N     N    N    N    N    Y
walks/embeddings  N    Y(32) Y(33) Y(33) YP(34) Yg(35) N  N    Y(36) N   Y(37) YP(38)
generators        Y(39) Y(40) Y(41) Y(40) A(42) Yg   A(43) Y(44) Y(45) Y(46) N  Y(40)
sparsification    Y    Y     Y(47) Y   N    N      N     YP   N    Y    N    Y
dynamic/incr.     N    Y     N    N    N    N      N     N    Y(48) Y(48) N   Y
```

Notes. (1) NK: BiconnectedComponents only. (2) GDS: articulation points and bridges, no
biconnected components. (3) BGL: no bridges call. (4) JG: also DeltaStepping, parallelism
not verified. (5) CU: origin–destination subset only. (6) plain point-to-point, not
bidirectional. (7) NK: approximate push PPR (scd/ApproximatePageRank); PageRank has no
personalization. (8) IB: NK's class plus Ladybug's GDS_PPR. (9) IG: exact with a range
cutoff, no sampling. (10) GB: single-source Brandes dependencies only. (11) NK/IB: ANF
with Flajolet–Martin sketches (Palmer et al. 2002), not HyperLogLog HyperANF. (12) CU:
count only; LCC "planned". (13) BGL, JG: LCC only. (14) IG C main only. (15) counting,
not listing. (16) JG: chordal graphs only. (17) IG: bipartite only. (18) NK:
SpectralColoring, Python. (19) NX: triadic census. (20) NK: VF2 only, dropped in IB.
(21) LA: FastGraphletTransform, square clustering, rich club. (22) GB: 5-cycles and
cliques. (23) BGL: default branch 2026, release not verified. (24) map-equation
objective, not the Infomap code. (25) NX k-clique; NK LFM and scd; GT OverlapBlockState;
GDS SLLPA. (26) IG: in C. (27) CU edge/ratio cut; LA coverage and performance. (28) CU:
Jaccard, overlap, Sorensen, cosine. (29) GB: CoSimRank. (30) NX simrank, panther.
(31) IB: EdmondsKarp only. (32)–(38) walks and embeddings: NK Node2Vec; IG/GT random walk;
GDS FastRP, node2vec, HashGNN, GraphSAGE (beta); CU walks only; BGL loop-erased walk;
LB node2vec; IB Node2Vec and FastRP. (39)–(46) generators: NX no RMAT; NK/GT/IB ER, BA,
RMAT, LFR, SBM, configuration model, Chung–Lu; IG no RMAT or LFR; GDS degree models;
LA random matrix and edge swaps; GB RMAT and BA; BGL ER, RMAT, PLOD, small world; JG no
RMAT, LFR or configuration model. (47) IG C main. (48) BGL incremental components, JG
tree dynamic connectivity.

## Families Everygraph lacks, by presence in ten catalogs (NX NK IG GT GDS CU LA GB BGL JG)

1. Graph generators: 10/10.
2. MST / spanning forest: 10/10.
3. Vertex colouring: 10/10.
4. Matching: 9/10.
5. Biconnected components / articulation points / bridges: 8/10.
6. Max-flow / min-cut: 8/10.
7. Topological sort / DAG: 8/10.
8. Cliques: 8/10.
9. Diameter / eccentricity: 7/10.
10. Jaccard / Adamic–Adar / link prediction: 7/10.

Next: MIS 7/10, A* 6–7/10, HITS 6/10, sparsification 6/10, Katz 5/10, k-truss 5/10,
random walks 5/10. Planned families (triangles/LCC, LPA, NMI/ARI, point-to-point paths,
HyperBall, betweenness, closeness) are not counted. **No catalog ships HyperLogLog
HyperBall** (NetworKit's neighbourhood function is ANF); LPA is in 9 of 10.

## Corrections to the earlier from-memory audit (algorithms.txt § 3, § 5)

- GBBS has no k-truss and no full betweenness (only single-source dependencies).
- NetworKit's neighbourhood function is ANF, not HyperANF.
- Not "every catalog has LPA": cuGraph and BGL have none; LAGraph only experimental.
- Neo4j GDS has no Katz: the "parity with NX/GDS/CU" argument for Katz (§ 5 rank 10) is
  wrong for GDS. GDS HITS is production tier.
- igraph has Infomap; NetworKit and graph-tool have map-equation objectives; NetworKit
  has overlapping communities (LFM, scd).
- cuGraph ships node2vec walks, not trained embeddings; LAGraph has no random walk.
- JGraphT ships ALT and bidirectional A* (relevant to #96).
- NetworkX 3.7 has a native Leiden; BGL's default branch has Louvain.
- NetworKit has a large dynamic family (DynBFS, DynSSSP, DynAPSP, DynBetweenness, DynKatz,
  DynConnectedComponents, …).

## Parallel at scale

- **NetworKit 11.3** (OpenMP markers, code scan): parallel PageRank, eigenvector, Katz,
  betweenness (exact, ApproxBetweenness, Kadabra, Estimate), closeness and harmonic,
  core decomposition, clustering, PLM, PLP, ParallelLeiden, map equation, Luby MIS,
  matchings, APSP, diameter, ANF. Sequential: CC (the non-parallel class), SCC,
  biconnected, Dijkstra, bidirectional BFS, cliques, MST, Dinic, assortativity, NMI/ARI,
  conductance. Scale claim: "billions of edges", generic (README lines 64, 72).
- **Neo4j GDS**: every procedure takes `concurrency`; sequential in code: articulation
  points, bridges, SCC, spanning tree (Prim), Dijkstra/A* source–target. Scale claims
  only in marketing ("tens of billions of nodes and relationships").
- **cuGraph 26.10**: multi-GPU PageRank, PPR, Katz, betweenness, eigenvector, Leiden,
  Louvain, ECG, triangles, k-truss, WCC, k-core, HITS, similarities, walks, BFS, SSSP;
  single-GPU only SCC, spectral, MST. No billion-edge claim in current docs.
- **LAGraph 1.2.2** stable (`src/algorithm`): betweenness (batch of sources), BFS,
  connected components (FastSV6/7, Boruvka), PageRank, PageRankGAP, SSSP
  (delta-stepping), triangle count. Experimental: 57 files (diameter, HITS, k-core,
  k-truss, LCC, CDLP, MIS, matching, max-flow, MSF, SCC, colouring, graphlets, …).
- **GBBS**: every benchmark is parallel; no billion-edge claim in the README.

Not verified: graph-tool A*, harmonic and OpenMP beyond PageRank/betweenness; JGraphT PPR
and parallel delta-stepping; LAGraph PPR; Icebug colouring; licences of NetworkX, BGL,
JGraphT and the GDS split; whether NK's exact diameter is iFUB; WebGraph.
