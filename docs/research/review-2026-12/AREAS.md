# Review of 2026-12: areas and seed lists

Each area has a scope, the earlier reviews to start from, a seed list, and what it must
deliver. A seed list is a starting point, not a limit. Search by problem and by technique,
sweep the venues of the area, and snowball backward and forward. Search up to the date of
the work.

All areas start from the same material:
- the report of the earlier review, `docs/research/README.md`;
- the area's earlier report;
- `sota-review-2026-11.md` and its proposals S1–S14;
- the owner's handoff, at `/home/tux/graphlab/review-2026-12/handoff-2026-11-30.md`.

Full texts already fetched are under `/home/tux/graphlab/papers/<old area>/`, and the
earlier syntheses are under `/home/tux/graphlab/sota-2026-11-26/`. Read those before
fetching again.

The audit of the code and the plan, done on 2026-11-27, is in
`/home/tux/graphlab/review-2026-12/engine.txt`, `coverage.txt`, `community.txt`,
`q8-history.txt`, `algorithms.txt` and `visual.txt`.

| Area | Scope | Wave |
|---|---|---|
| `a0-audit` | the repository itself | 1 |
| `r1-ooc` | out of core, memory, I/O, adaptive execution | 1 |
| `r2-kernels` | in-memory kernels, primitives, frameworks, algorithm catalog | 1 |
| `r3-communities` | community detection and hierarchies | 1 |
| `r4-maps` | layout, maps, visual analytics, `.egmap` | 1 |
| `r5-storage` | storage, compression, orderings, ingest, interop formats | 1 |
| `r6-systems` | competing systems and ecosystems | 1 |
| `r11-architecture` | planner, use of the budget, engine and repository architecture | 1 |
| `r7-trust` | numerics, determinism, testing, security, measurement | 2 |
| `r8-scale` | server scale, NUMA, fully external, extreme graphs, resume | 2 |
| `r9-dynamic` | graphs that change, temporal | 2 |
| `r10-users` | human factors, workflow, usability, accessibility | 2 |
| `r12-interfaces` | Python, Rust and CLI APIs, packaging, WASM, notebooks | 2 |

## a0-audit — the repository

**Scope.** A map of every component, contract, invariant and format; the bottlenecks; test
coverage; dependencies; and every issue, open and closed. For each one, say whether it is
lab, a benchmark example, product, released, or not yet built. Re-check closed issues when
new evidence may undo them. Compare the code with the documents, the issues with the ADRs,
the claims with the result files, and the declared dependencies with the real ones.

**Deliverables.**
- `audit/components.md`: each crate, what it owns, its contracts and invariants, its tests,
  its `unsafe` code, its dependencies, and its known gaps.
- `audit/claims.md`: each claim in README, DESIGN and the ADRs, with its evidence or "no
  evidence".
- `audit/issues.md`: each issue, open and closed, with its state in the code, its evidence,
  and whether it should be kept, revised, merged, split, superseded, reopened, deferred or
  closed.
- `audit/cliffs.md`: the performance cliffs and the hard limits.

## r1-ooc — out of core, memory, I/O, adaptive execution

**Questions.**
- Why the product's semi-external PageRank is 1.35–1.47× of in RAM, when the lab
  prototype is about 1.08× (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`).
- Should memory be arbitrated across the cache, the windows and the aggregation buffers?
- Can the run adapt mid-flight without changing results, instead of only refusing (M3-30)?
- Which DuckDB-style techniques avoid performance cliffs?
- How do we avoid work (Gem-style pruning, selective reads)?
- Where are semi-external and fully external different?
- Where does the deterministic out-of-core Leiden lose its I/O? This last question is
  shared with r3.

**Seeds.**
- DuckDB: memory management, external hash aggregation ("Robust External Hash
  Aggregation in the Solid State Age"), "Saving Private Hash Join", sorting. Velox,
  DataFusion and Polars, for spilling and memory pools. LeanStore, Umbra, vmcache,
  TriCache, uCache, Calico, StreamCache, ScalaCache, AnyBlob, ExtMem, Lightswap, TMO,
  STXXL, io_uring and direct I/O.
- Graph systems:
  - Seraph (FAST'24), Gem (DOI 10.1145/3769795), ChunkGraph (DOI 10.1145/3829357, and
    its TOS version), Grafu (ASPLOS'24);
  - FlashGraph, ACGraph (arXiv 2511.07886), KedaGraph (DOI 10.1007/s11227-026-08638-8),
    LUMOS (ATC'19), Blaze, CAVE;
  - GraphChi, X-Stream, GridGraph, Mosaic, LOSC, GraphCSR, ParaGrapher;
  - the CSUR 2026 survey of out-of-core graph processing.

**Deliverables.**
- A cause analysis of the semi-external gap. It needs profiling, which is exploratory;
  coordinate machine use first.
- A design note on memory arbitration and run-time adaptation, with the smallest
  experiment for each.
- A ranked list of work-avoidance techniques, each with its conditions.

## r2-kernels — in-memory kernels, primitives, frameworks, catalog

**Questions.**
- How far is each kernel from the best implementation, and why?
- Which primitives should the engine share?
- Should one contract have several physical strategies?
- How much does adding an algorithm cost?
- Which algorithms are worth adding, and in what order?

**Seeds.**
- Implementations: GAP, GBBS, Ligra and Ligra+, Galois, GraphIt, Grazelle, CoroGraph
  (PVLDB 17), GraphGrind, Gemini, GPOP (arXiv 1806.08092, ACM 10.1145/3380942, with
  code), PCPM and propagation blocking.
- GraphBLAS: SuiteSparse:GraphBLAS (Algorithm 1037), LAGraph, push-pull in GraphBLAS.
- Algorithms:
  - convergence: GoGraph, quadratic extrapolation;
  - shortest paths: Wasp (SC'25), PASGAL, Δ*-stepping;
  - components: BGSS, Afforest, ConnectIt;
  - k-core: PKC, ParK, SemiCore;
  - triangles and mining: EmptyHeaded, Peregrine, Sandslash.
- Centrality and distances: HyperBall, KADABRA, Brandes, PLL.
- Catalogs to compare: NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph,
  LAGraph, GBBS, Boost Graph Library, JGraphT.

**Deliverables.**
- A frontier sheet per kernel: the best algorithm, the best implementation, its
  technique, its memory, out-of-core support, determinism, our distance from it, and the
  cheapest experiment.
- A proposal for the primitive set and for one contract with several strategies, built
  on the audit in `engine.txt`.
- A ranked algorithm portfolio. For each entry: its value, its fit with our primitives,
  its exact and approximate forms, and the regimes it supports.

## r3-communities — community detection and hierarchies

**Questions.**
- Can a deterministic Leiden be designed for I/O locality? Today the block cache reads
  305–331 GB on Friendster under 8 GiB (ADR 0029).
- What do quality, stability and seed variance cost?
- Does a map's clustering need something different from scientific clustering?
- Can we detect a hierarchy that is not informative?

**Seeds.**
- Leiden (Traag 2019) and leidenalg; GVE-Leiden; NetworKit PLM; pLeiden; DSLM; CluStRE.
- Sahu (HPDC'26); Mt-KaHyPar-SDet.
- Infomap and nested SBM, which are rejected today, need the reason checked.
- Significance and null models.
- Earlier experiments: M1-04, M1-09, M1-14, M2-23, M4-04, M4-12, M4-19.

**Deliverables.**
- An I/O-aware deterministic Leiden design note: options, evidence, the smallest
  experiment.
- A quality protocol.

## r4-maps — layout, maps, visual analytics, `.egmap`

**Questions.**
- Is the whole map pipeline efficient: one scan per zoom level, tile count, the writer,
  the validator's memory?
- Do geometric trade-offs mislead the user?
- Are cells, power diagrams or treemaps better than nested discs?
- What should the visual-analytics environment have: coordinated views, a selection
  model, results as layers, statistical charts, tables, hierarchy views, comparison,
  progressive analytics, and static, live and WASM modes?
- What must `.egmap` settle before it freezes: the directory depth, element types, u32
  ids, provenance keys, radius and visibility baked into tiles, and adjacency semantics?

**Seeds.**
- Maps: Giga Graph Cities, Big Graph Surfer, Graph Mapping and Uncharted Aperture
  Tiles, SNAP-tFDP, ASK-GraphView, DRGraph, ForceAtlas2, BatchLayout, FM³, sfdp,
  GraphMaps, GMap, ZAME, MSAGL.js.
- Tools: Graphistry, Bugscope, Gephi, Graphia, Cytoscape and Cytoscape.js, Tulip,
  Pajek, visone, yEd, Graphviz, Sigma.js, Graphology, Cosmograph, Datashader, deck.gl,
  Kepler.gl.
- Coordinated views: NodeTrix, Polaris, Snap-Together, Crossfilter, Vega-Lite; the
  literature on coordinated multiple views.
- Progressive visual analytics.
- Formats: PMTiles v3, MapLibre Tile.

**Deliverables.**
- A coverage table of representations and interactions (what question each answers, its
  scale strategy, its cost).
- A proposal for a selection model.
- An `.egmap` freeze checklist.
- A list of map-pipeline work-avoidance techniques.

## r5-storage — storage, compression, orderings, ingest, interop

**Questions.**
- Does the codec and ordering minimize the cost of the real work, not the file size?
  Check the open ADR 0004 trigger: point queries are 2.1–2.5× slower compressed.
- Is computational compression (Laconic, CompressGraph) worth it?
- Can the kernels run directly on external CSR formats, such as Arrow CSR, Icebug-Disk
  and Memory, GraphAr and Parquet?
- When does a derived representation pay for itself (break-even)?
- How fast can ingest go end to end?

**Seeds.**
- Codecs and orderings: WebGraph and webgraph-rs, Zuckerli, Ligra+, Stream VByte,
  Masked VByte, Elias–Fano, Roaring, TurboPFor, k²-trees, Cologni–Vigna (WAW 2026),
  Laconic (PVLDB 17), CompressGraph (DOI 10.1145/3588684), FrontOrder (ICDE'25),
  Corder, Gorder, Rabbit, BP, LLP, DBG, BOBA, SlashBurn, GraphTango, Terrace, BYO
  graph container, the Besta–Hoefler survey.
- Ingest and interop: ParaGrapher, PoTra, rapidgzip, GraphAr, Arrow, Parquet.

**Deliverables.**
- A Pareto table of codecs and orderings by workload.
- A design note on executing over external formats, with true zero-copy separated from
  decoding.
- A break-even model for derived representations.

## r6-systems — competing systems and ecosystems

**Questions.**
- Which systems compete with us, where, and on which techniques?
- Where are they ahead?
- Is our lead over NetworKit still true against Icebug?
- Should Ladybug be a competitor, a component, a partner, or several of these?

**Seeds.**
- ArcadeDB (graph OLAP, graph analytical views, its Graphalytics platform, arXiv
  2611.07971).
- LadybugDB and its evolution after 0.23.0; Icebug; Bugscope.
- NeuG GDS and GraphScope; Neo4j GDS; Graphistry and GFQL.
- NetworKit, igraph, graph-tool, python-graphblas; NetworkX and its backends.
- cuGraph and Gunrock, for transferable ideas only.

**Deliverables.**
- A matrix of competitors × algorithms × resources, with sources.
- For each important system, the techniques worth taking, with code references.
- The benchmark candidates for the experiments step.

## r11-architecture — planner, use of the budget, architecture

**Questions.**
- How should the engine decide how to use the resources the user gives?
  - Avoid step-wise plans that leave most of a budget unused: given 12 GiB when RAM needs
    15, today it may stream with 2. Prefer partial residency and gradual degradation.
  - Avoid avoidable cliffs.
  - Do not force the use of every resource.
- What cost model and what search keep the choice explainable and cheap? How do the plan
  and run-time adaptation interact under the determinism contract?
- How should the engine and the repository be structured for modularity, so that adding
  an algorithm is cheap and the pipeline stages stay separate?
- What makes the code readable and maintainable? Which abstractions pay for themselves,
  measured on the real code?

**Seeds.**
- Query optimizers and adaptive execution: DuckDB, Velox, Umbra, DataFusion, Spark
  adaptive query execution, robust and parametric query optimization, memory-adaptive
  operators.
- Graph-system planners and schedules: GraphIt's scheduling language and autotuning,
  Gunrock, Ligra and GBBS interfaces, Galois.
- Extension architectures: DuckDB extensions, DataFusion, Polars plugins, NetworKit's
  algorithm base, LAGraph.
- Our code: the planner (`crates/everygraph-kernels/src/planner/`), `run.rs`,
  `edge_map`, the memory crate.
- The audit of 2026-11-27: `engine.txt`, cliffs C1–C15.
- The other areas' syntheses: r1 ("Smooth use of the budget"), r2 ("Extensibility"),
  a0. Read them as they land.

**Deliverables.**
- A planner and resource-use design note: the options, the evidence, and the smallest
  experiments.
- An engine and repository architecture note: module boundaries, extension points, the
  operation registry, the primitive set, the result model, and what to decide before 0.1.

## Wave 2

These areas start when wave 1 has delivered. Their seeds come from the handoff (§ 5.7–5.9)
and the earlier reports of the same name.

- `r7-trust`: numerics, determinism at least cost, testing, security, measurement.
- `r8-scale`: server scale, NUMA, fully external, u64 ids, extreme graphs, checkpoint and
  resume.
- `r9-dynamic`: dynamic and temporal graphs, and what the core must reserve now.
- `r10-users`: workflow completeness, usability, accessibility, studies with people.
- `r12-interfaces`: the design of the Python, Rust and CLI APIs (NetworkX, igraph,
  graph-tool, NetworKit, Polars, DuckDB and Arrow as references), packaging and wheels,
  WASM, notebooks and widgets, and NetworkX backends.

Wave 2 starts at once, beside wave 1 (owner, 2026-11-30), because research does not load
the machine.
