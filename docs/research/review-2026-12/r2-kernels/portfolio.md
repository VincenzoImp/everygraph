# r2-kernels: ranked algorithm portfolio

Built on the audit (`$EVERYGRAPH_LIBRARY/review-2026-12/algorithms.txt` § 1–2, § 5), the
verified catalog matrix (`catalogs.md`), the primitive proposal (`primitives.md`) and the
cards. A proposal for the plan rewrite, not a decision.

**Ranking rule.** Value first (user stories in `docs/api-sketch.md`, Graphalytics, how
many of ten catalogs have it), then fit with the primitives we have or should add (cheap
if it reuses them), then regimes (in RAM, mapped, semi-external streamed). Exact before
approximate: "No operation in 0.1 returns an approximate result" (api-sketch § 2.5).

**Cost classes** (engine.txt Q8, from git history): (a) a variant, 20–100 lines;
(b) a composition, about 500 source lines with no framework change; (c) new on existing
primitives, about 300 lines; (d) needs a new primitive; (e) a new representation;
(f) external state; (g) research.

| Rank | Algorithm (issue) | Value | Catalogs (of 10) | Fit and primitive | Exact / approximate | Regimes | Cost class |
|---|---|---|---|---|---|---|---|
| 0 | Expose what exists: Leiden and the hierarchy, SSSP, eigenvector, multi-source BFS, real weight columns (#281, #247, #81, #183) | every user story; today library-only | – | no new kernel | as built | as built | API work |
| 1 | Triangles, local clustering, transitivity, directed LCC (#51) | Graphalytics LCC; the most asked descriptive statistic after degree and PageRank | 10 | needs intersection (primitives § 2 item 5); degree-ordered forward adjacency as a derived representation | exact; wedge sampling only as a labelled variant | in RAM; semi-external by chunked listing (MGT, Θ(m/M) passes) | (d) |
| 2 | Label propagation, LDBC CDLP semantics (#65) | Graphalytics; instant preview map | 9 | needs group-by-target with data-defined order (§ 2 item 4); synchronous rounds are scans | exact, deterministic (smallest label on ties) | all three | (d) |
| 3 | Graph profile: degree distribution, density, assortativity, component and core distributions (#183) | first look at any graph | 8 (assortativity) | one pass over offsets or one scan with `ExactSum` | exact | all three | (a)–(c) |
| 4 | Point-to-point paths: bidirectional BFS and Dijkstra, constraints, batch pairs (#91) | the investigator's core question (story 3) | 9 (p2p), 6–7 (A*) | random access; khop machinery | exact | in RAM, mapped; out of core via #92 | (c) |
| 5 | Biconnected components, articulation points, bridges | single points of failure; 8 of 10 catalogs | 8 | FAST-BCC route: BFS spanning forest, tree preorder, one scan of non-tree edges, connectivity on a filtered graph (all existing primitives + filter) | exact, deterministic | in RAM; semi-external plausible (O(n) state + scans) | (b)–(d); a design note first |
| 6 | Exact diameter, eccentricity, radius (double sweep, iFUB) | researchers; graph profile | 7 | a handful of BFS on the frontier driver | exact, with an honest "bound" result when cut by a budget | all three (BFS) | (b) |
| 7 | Partition comparison and community quality: NMI, ARI, VI, conductance (#64) | rigour; needed by #61's gates | NMI 4, conductance 6 | contingency table over two O(n) columns; one scan for cuts | exact (integer sums) | all three | (a)–(c) |
| 8 | HyperBall: neighbourhood function, effective diameter, harmonic and closeness (#52) | researchers at 10^9+ edges | **0** with HyperLogLog (NetworKit has ANF) | one sequential scan per hop; register max-union is order-free, so bits are identical across threads and regimes | approximate with guarantees (labelled); after 0.1 by decision | all three; the best fit of any approximate kernel | (c); a differentiator. For harmonic and closeness in RAM, RRB (T17, inariba-2017-rrb) is the proposed default: unbiased, a proven per-vertex bound, integer counters; HyperBall keeps the neighbourhood function and the streamed regime |
| 9 | Minimum spanning forest (Borůvka on union-find) | weighted infrastructure graphs | 10 | union-find (exists) + per-node minimum edge (a `Reduce`) | exact, deterministic with id tie-break | in RAM; semi-external with O(n) state per round | (b) |
| 10 | Generators: R-MAT, G(n,m), Chung–Lu, SBM/DC-SBM, LFR, configuration model | benchmarks, null models, tests (#61, #114, #117) | 10 | counter-based RNG keyed by edge index, streamed into the budgeted build (#35) | exact given the seed | streamed by construction | (c) |
| 11 | Pair similarity: Jaccard, Adamic–Adar, resource allocation, preferential attachment, for given pairs or a node's 2-hop ball | "who else looks like this" | 7 | extends the common-neighbours point query; intersection primitive | exact | in RAM, mapped | (a)–(c) |
| 12 | Topological order and DAG levels | citation graphs (OpenAlex showcase) | 8 | peeling on in-degree with `Buckets` (as k-core) | exact | all three | (b) |
| 13 | HITS, Katz | parity with NetworkX and graph-tool calls | HITS 6, Katz 5 | the PageRank machinery (two or one pull scans per iteration, `ExactSum` norms) | exact iteration count, deterministic | all three | (a) |
| 14 | Betweenness: KADABRA/SILVAN-style sampling (#52) | high demand | 10 (exact or sampled) | random access, bidirectional BFS per sample | approximate with guarantees | in RAM, mapped | (c)–(d); after HyperBall |
| 15 | k-truss | dense-core analysis | 5 | needs per-edge support state (O(m)) and triangle listing | exact | in RAM | (d) |
| 16 | MIS, matching, colouring | low for our five user groups | 7–10 | deterministic greedy MIS/matching (Blelloch, Fineman, Shun 2012) fits the sub-round pattern of Leiden | exact given the random order | in RAM | (c) |

Below the cut, with the reason: max-flow and min-cut (O(m) residual state, random
access); clique listing and motifs (output can explode; leave to the query bridge #110);
embeddings and random walks (random access per step; leans toward the GNN scope that
DESIGN § 2 excludes); overlapping communities and Infomap (r3's decision); dynamic
variants (r9).

**What the order rests on, and what would change it.**
- Rank 1 and 2 are Graphalytics kernels; m8-11 needs them whatever else happens.
- Rank 5 and 6 depend on a design note each; if the design note finds O(m) state
  unavoidable out of core, they move below rank 9.
- Rank 8 is the only entry where no catalog competes; if the 0.1 "no approximate
  result" rule is kept, it is the first kernel after 0.1.
- Rank 13 was argued earlier as "parity with NX/GDS/CU"; GDS has no Katz
  (`catalogs.md`), so its value is lower than first thought.
