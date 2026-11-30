# r11-architecture: queue

## Scope

- **Question.**
  - How should a single-machine graph engine decide how to use the memory, threads and
    storage it is given? The aims: partial residency, gradual degradation, no avoidable
    cliffs, an explainable cost model, and run-time adaptation that keeps results
    bit-identical.
  - How should the engine and the repository be structured, so that adding an algorithm
    is cheap and the stages stay separate?
- **Terms.**
  - Memory: memory-adaptive operators; memory broker; work area; memory grant; memory
    arbitration; reclaim; spill; hybrid hash join; partial residency; buffer allocation;
    locality set; hot set.
  - Scans: looping or cyclic scan; MRU; pinned cache; scan resistance; cooperative scans.
  - Optimization: adaptive query execution; progressive optimization; robust query
    optimization; parametric query optimization; plan bouquets; cost model calibration;
    roofline; GAIL.
  - Architecture: scheduling language; autotuning; operation registry; extension API;
    UDF; plugin; capability flags; cached properties.
- **Inclusion.**
  - A work that gives a policy, a mechanism, a cost model or measured evidence for dividing
    a fixed memory budget among holders, for degrading gradually when memory shrinks, or
    for choosing physical plans under uncertainty.
  - Code of a maintained engine that shows how an algorithm or function is added, with a
    measurable cost.
  - Graph systems' planners and schedules.
- **Exclusion.**
  - Distributed-only resource managers (YARN, Kubernetes), unless the policy transfers to
    one process.
  - Learned optimizers that need training data we cannot have.
  - Out-of-core graph algorithms themselves: r1-ooc.
  - Kernel frameworks as kernels: r2-kernels.
  - Storage formats: r5-storage.
- **Scale.** Full survey: 50 or more works read where the literature exists; never
  padded.
- **Stopping rule.** Two search passes in a row, with different query families, that
  find no new technique that matters for a decision. Snowballing from the five most
  relevant works:
  - `duckdb-2026-tempmem`;
  - `chou-1985-dbmin`;
  - `mohan-2021-coordl`;
  - `dageville-2002-oracle` (read in full);
  - `kohn-2018-adaptive` (read in full).

  Then the anti-echo-chamber checks of PROTOCOL.md.
- **Productive terms so far:**
  - "looping sequential" (DBMIN);
  - "never replaced" (MinIO);
  - "materialization penalty" (DuckDB);
  - "memory grant" (Polars).

## Candidates

| Title | Id | Found via | Decision |
|---|---|---|---|
| DuckDB TemporaryMemoryManager (code) | duckdb-2026-tempmem | seed (AREAS.md) | accepted: card |
| Velox memory arbitration (code) | velox-2026-arbitration | seed | accepted: card |
| DataFusion memory pool (code) | datafusion-2026-memorypool | seed | accepted: card |
| Polars polars-ooc (code) | polars-2026-ooc | seed (Polars) | accepted: card |
| DuckDB extensions (code) | duckdb-2026-extensions | seed | accepted: card |
| DataFusion extension traits (code) | datafusion-2026-extension-traits | seed | accepted: card |
| Polars plugins (code) | polars-2026-plugins | seed | accepted: card |
| NetworKit Algorithm base (code) | networkit-2026-algorithm-base | seed | accepted: card |
| LAGraph graph object (code) | lagraph-2026-graph-object | seed | accepted: card |
| GBBS layout (code) | gbbs-2026-layout | seed (Ligra and GBBS interfaces) | accepted: card |
| GraphIt (OOPSLA 2018) | zhang-2018-graphit | seed | accepted: r2-kernels' card; §4, §6.4, §7.3 read here (synthesis § 3.5) |
| Chou, DeWitt, VLDB 1985 | chou-1985-dbmin | search: buffer allocation per query | accepted: card |
| Sacco, Schkolnick, VLDB 1982 | sacco-1982-hotset | backward from chou-1985-dbmin | accepted: card |
| Sacco, Schkolnick, TODS 1986 | doi:10.1145/7239.7336 | backward from chou-1985-dbmin | missing (ACM only) |
| Belady, IBM Sys. J. 1966 | belady-1966-min | search: optimal replacement | accepted: card, read in full (owner download, late papers) |
| Mattson et al. 1970, stack algorithms | doi:10.1147/sj.92.0078 | backward from belady | rejected: the cyclic-scan bound we use (MIN = pinned subset) needs no stack-distance analysis; frontier, not expanded |
| Thorington, Irwin 1972 (MRU for cycles) | – | backward from chou-1985-dbmin | rejected: the MRU claim is carried by DBMIN (read in full); frontier, not expanded |
| O'Neil et al., LRU-K, SIGMOD 1993 | oneil-1993-lruk | search: scan resistance | accepted: card, read in full (owner download); rejected for our case |
| Johnson, Shasha, 2Q, VLDB 1994 | johnson-1994-2q | forward from LRU-K | accepted: card (rejected for our case) |
| Megiddo, Modha, ARC, FAST 2003 | megiddo-2003-arc | forward from 2Q | accepted: card (rejected for our case) |
| Zukowski et al., cooperative scans, VLDB 2007 | zukowski-2007-cscans | search: shared scans | accepted: card |
| Lang et al., ICDE 2007 | lang-2007-grouping | search: shared scans | accepted: card, read in full (owner download, 2026-11-30) |
| Świtakowski et al., PBM, PVLDB 2012 | switakowski-2012-pbm | forward from cooperative scans | accepted: card |
| Mohan et al., CoorDL, PVLDB 2021 | mohan-2021-coordl | search: pass-based caching | accepted: card |
| Kumar, Sivathanu, Quiver, FAST 2020 | kumar-2020-quiver | backward from CoorDL | accepted: short card |
| Dryden et al., NoPFS, SC 2021 | dryden-2021-nopfs | search: clairvoyant prefetching | accepted: abstract card |
| Khan et al., SHADE, FAST 2023 | khan-2023-shade | search: DL caching | rejected: importance sampling does not transfer to uniform passes (abstract card) |
| Linux workingset and MGLRU (source) | linux-2026-workingset-mglru | search: page cache cyclic scans | accepted: card |
| Beamer, thesis 2016 (GAIL) | beamer-2016-thesis | search: graph cost model | accepted: card |
| Beamer et al., "Locality exists in graph processing", IISWC 2015 | 10.1109/iiswc.2015.12 | backward from beamer-2016-thesis; citegraph (score 21) | rejected for a card: Ch. 5 of the thesis covers it, and GAIL (`beamer-2015-gail`) gives the model; r8-scale cites it |
| Pang, Carey, Livny, memory-adaptive sort, VLDB 1993 | pang-1993-sort | seed | accepted: card |
| Pang, Carey, Livny, partially preemptible hash joins, SIGMOD 1993 | pang-1993-pphj | seed | accepted: secondary card; full text missing |
| Zhang, Larson, VLDB 1997 | zhang-1997-mergesort | seed | accepted: card |
| Dageville, Zaït, Oracle9i, VLDB 2002 | dageville-2002-oracle | seed | accepted: card (read in full) |
| Davison, Graefe, SIGMOD 1995 (resource broker) | davison-1995-brokering | seed | accepted: card, read in full (owner download, late papers) |
| Davison, Graefe, memory-contention responsive hash joins, VLDB 1994 | davison-1994-mcrhj | backward from the 1995 broker | accepted: card |
| Nag, DeWitt, CIKM 1998 | nag-1998-memalloc | seed | accepted: card, read in full as page images (owner download, 2026-11-30); corrects T4 rule 2 |
| Kohn, Leis, Neumann, ICDE 2018 | kohn-2018-adaptive | seed | accepted: card |
| Spark AQE: Xue et al., PVLDB 2024 | xue-2024-aqe | seed | accepted: card |
| Spark AQE documentation 4.3.0 | spark-2026-aqe-docs | seed | accepted: card |
| Behm et al., Photon, SIGMOD 2022 | behm-2022-photon | seed (does Photon discuss AQE) | accepted: card |
| Markl et al., POP, SIGMOD 2004 | markl-2004-pop | seed | accepted: card, read in full (owner download, 2026-11-30); the VLDB 2004 demonstration is raman-2004-pop |
| Avnur, Hellerstein, Eddies, SIGMOD 2000 | avnur-2000-eddies | seed | accepted: card, read in full (owner download, 2026-11-30); rejected for kernels |
| Babcock, Chaudhuri, SIGMOD 2005 | babcock-2005-robust | seed | accepted: card, read in full (owner download, late papers) |
| Dutt, Haritsa, plan bouquets, SIGMOD 2014 | dutt-2014-bouquets | seed | accepted: card, SIGMOD and TODS versions read in full (owner download, late papers) |
| Haritsa, robust query processing tutorial, PVLDB 2020 | haritsa-2020-rqp | search: robust query processing overview | accepted: card |
| Ioannidis et al., parametric QO, VLDB 1992 | ioannidis-1992-pqo | seed | accepted: card |
| Hulgeri, Sudarshan, VLDB 2002 | hulgeri-2002-pqo | seed | accepted: card |
| Hulgeri, Sudarshan, AniPQO, VLDB 2003 | hulgeri-2003-anipqo | seed | accepted: card |
| Yin, Hameurlain, Morvan, survey 2015 | doi:10.1145/2854006.2854012 | seed | missing (HAL and SIGMOD Record bot walls) |
| Leis et al., "How good are query optimizers, really?", PVLDB 2015 | leis-2015-optimizers | seed | accepted: card |
| Neumann, Freitag, Umbra, CIDR 2020 | – | seed | rejected here: buffer-manager design is r1-ooc's; Kuiper 2026 §5.10 shows Umbra cannot process larger-than-memory intermediates |
| Gunrock essentials (code) | gunrock-2026-operators | seed | accepted: card |
| Neo4j GDS memory estimation (code) | neo4j-gds-2026-memest | search: memory estimation per algorithm | accepted: card |
| Galois (operator formulation, worklist policies) | – | seed | rejected here: r2-kernels owns kernel frameworks; its primitives.md covers the extension points of GBBS, Ligra, GraphIt, LAGraph, NetworKit, Icebug |
| Zhang et al., ordered GraphIt, CGO 2020 | – | seed (GraphIt) | rejected here: r2-kernels' (bucket fusion is a kernel matter) |
| OpenTuner, PACT 2014 | – | backward from GraphIt | rejected: autotuning is offline and per input (synthesis § 3.5) |
| Spark MEMORY_AND_DISK and Alluxio partial caching | – | search: partial caching | rejected: r1-ooc's table of resident-fraction systems (GraphMP, FlashGraph, Basc) is closer and measured; frontier, not expanded |
| DuckDB C API v2, extension template | – | duckdb-2026-extensions | rejected: no third-party plugins before 0.1 (A-list, "what not to do") |
| datafusion-ffi crate | – | datafusion-2026-extension-traits | rejected: same reason |
| Pedreira et al., Velox, PVLDB 2022 | – | seed | accepted: cited in velox-2026-arbitration (§4.5–4.6 read by a helper); r1-ooc's seed |
| Kabra, DeWitt, mid-query re-optimization, SIGMOD 1998 | 10.1145/276304.276315 | xue-2024-aqe; citegraph (score 42) | missing (ACM; no open copy in the graph): low, T12 already rests on two full reads |
| Lyu et al., Spark adaptive parameter tuning, PVLDB 17 (arXiv 2403.00995) | – | xue-2024-aqe | rejected: learned tuning of cluster parameters; needs training data (exclusion) |
| Oracle 11g automatic memory management; SQL Server memory grant feedback | – | dageville-2002-oracle | rejected: workload-level grants across sessions; our division is within one run (Kuiper 2026 §5.2 makes the same distinction for DB2 STMM) |
| Neumann et al., permutable compiled queries, PVLDB 2020 | – | kohn-2018-adaptive | rejected: compile-time trade-offs, not memory |

### Citation graph, pass of 2026-11-30 (coordinator's run)

Source: `/home/tux/graphlab/review-2026-12/citegraph/r11-architecture-seeds.tsv` (400
candidates, 26 seeds, 2 hops). Found via "citegraph" with its score and number of seeds
touched. Most of the list is relational join-order optimization or graph frameworks
already owned by other areas; each family is triaged below as a group, and every
candidate that could change a decision has its own row.

| Title | Id | Found via | Decision |
|---|---|---|---|
| Kuiper, "Analytical Query Processing Beyond Main Memory", thesis 2026 | kuiper-2026-thesis | citegraph (16, 5 seeds) | accepted: card; Ch. 5 read in full (primary source of DuckDB's TMM) |
| Wolf et al., "Robustness metrics for relational query execution plans", PVLDB 2018 | wolf-2018-robustness | citegraph (27, 9) | accepted: card, read in full |
| Borovica-Gajic et al., Smooth Scan, ICDE 2015 | borovica-2015-smoothscan | citegraph (18, 6) | accepted: card, partial (§I–III) |
| Yin et al., survey, SIGMOD Record 2015 | yin-2015-survey | citegraph (33, 11); owner download | accepted: map card, partial |
| Beamer et al., GAIL, IA3 2015 | beamer-2015-gail | backward from beamer-2016-thesis; owner download | accepted: card, read in full |
| Babu, Bizarro, DeWitt, "Proactive re-optimization", SIGMOD 2005 | 10.1145/1066157.1066171 | citegraph (45, 15) | missing (ACM): low; switchable plans and validity bounds, covered in kind by raman-2004-pop and wolf-2018-robustness |
| Kabra, DeWitt, SIGMOD 1998 | 10.1145/276304.276315 | citegraph (42, 14) | missing (see above) |
| "Robust Query Processing: A Survey", FnT 2024 | 10.1561/1900000089 | citegraph (34, 11) | missing (no open copy listed): low; the 2015 survey and Haritsa 2020 serve as maps |
| Aguilar-Saborit et al., "Exploiting pipeline interruptions for efficient memory allocation", CIKM 2008 | 10.1145/1458082.1458169 | backward from kuiper-2026-thesis | missing (ACM; Unpaywall: closed): medium; a static, before-execution memory assignment, the closest to our plan-time division |
| Jahangiri, Carey, Freytag, "Design trade-offs for a robust dynamic hybrid hash join", PVLDB 2022 | 10.14778/3547305.3547327 | citegraph (13) | rejected: partition policies of one hash join; the graceful-degradation point is carried by kuiper-2026-thesis §5.2; PDF kept at papers/r11-architecture/2022-hhj-robust.pdf |
| Graefe, Ward, "Dynamic query evaluation plans", SIGMOD 1989; Cole, Graefe 1994 | 10.1145/67544.66960; 10.1145/191839.191872 | citegraph (30, 10; 18) | rejected: choose-plan operators resolve unknown parameters at start-up; our budget is known at plan time |
| Chu, Halpern, Seshadri, least expected cost, PODS 1999 | 10.1145/303976.303990 | citegraph (30, 10) | rejected: optimizes expected cost over a parameter distribution; our budget is given, and determinism forbids sampling it |
| Plan diagram reduction, anorexic plan diagrams (Haritsa's group, 2005–2008) | 10.14778/1453856.1453976 | citegraph (33; 30) | rejected: covered by haritsa-2020-rqp and hulgeri-2003-anipqo (plan diagrams over one axis are cheap for us) |
| Răducanu et al., "Micro adaptivity in Vectorwise", SIGMOD 2013 | 10.1145/2463676.2465292 | citegraph (21, 7) | rejected for now: run-time choice among code flavours by measured time; relevant only once a second strategy exists (A8); frontier |
| Kuschewski et al., "Spilling without killing performance", 2024 | 10.1145/3698813 | citegraph (13) | rejected here: r1-ooc's (spilling to NVMe arrays) |
| "Simple adaptive query processing vs. learned query optimizers", PVLDB 2023 / VLDBJ 2025 | 10.14778/3611479.3611501 | citegraph (19; 16) | rejected: join-order adaptivity against learned optimizers; no memory |
| Learned and RL optimizers (Bao, Kepler, SkinnerDB, Neo-style, ROME, PARQO, PAR2QO, APQO, coresets) | – | citegraph (13–24) | rejected: need training data or many executions (exclusion) |
| Join-order and cardinality works (System R, Volcano/Cascades, DP strikes back, histograms, LEO, JOB follow-ups, worst-case optimal joins) | – | citegraph (18–27) | rejected: cardinality estimation; our sizes are exact |
| Query compilation works (Tidy Tuples, relaxed operator fusion, Umbra-style compilers, FastCompose, Excalibur, Voodoo) | – | citegraph via kohn-2018-adaptive | rejected: compile-time trade-offs, not memory |
| Distributed and cloud engines (Dremel, Snowflake, Redshift, F1, Photon follow-ups, ClickHouse, MonetDB/X100) | – | citegraph (18–36) | rejected: distributed-only or not about memory division (exclusion) |
| Graph frameworks and out-of-core systems (Ligra+, GridGraph, X-Stream, GraphChi, Mosaic, FlashGraph, Gemini, PowerGraph, Pregel, Galois-on-Optane, Sage, Blaze, LUMOS, Graspan, GraphMat, Julienne, ConnectIt, GBBS paper, LAGraph paper, Gunrock paper) | – | citegraph (12–33) | rejected here: owned by r1-ooc, r2-kernels, r6-systems, r8-scale; r11 uses their extension points through r2-kernels' primitives.md |
| Graph accelerators and hardware (Graphicionado, PHI, GraphPulse, ScalaGraph, PolyGraph, Piccolo, SISA, CXL, FAM-Graph) | – | citegraph (12–18) | rejected: hardware (exclusion) |
| Benchmarks and suites (GAP, LDBC Graphalytics, TPC-H analyzed, DSB) | – | citegraph | rejected here: r6-systems and r7-trust |
