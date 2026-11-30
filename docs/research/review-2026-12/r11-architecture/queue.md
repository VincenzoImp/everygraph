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
  - `dageville-2002-oracle` (pending);
  - `kohn-2018-adaptive` (pending).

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
| Belady, IBM Sys. J. 1966 | belady-1966-min | search: optimal replacement | accepted: card (copy deleted, licence unclear) |
| Mattson et al. 1970, stack algorithms | doi:10.1147/sj.92.0078 | backward from belady | pending: not fetched |
| Thorington, Irwin 1972 (MRU for cycles) | – | backward from chou-1985-dbmin | pending: not looked up |
| O'Neil et al., LRU-K, SIGMOD 1993 | oneil-1993-lruk | search: scan resistance | accepted: card (rejected for our case) |
| Johnson, Shasha, 2Q, VLDB 1994 | johnson-1994-2q | forward from LRU-K | accepted: card (rejected for our case) |
| Megiddo, Modha, ARC, FAST 2003 | megiddo-2003-arc | forward from 2Q | accepted: card (rejected for our case) |
| Zukowski et al., cooperative scans, VLDB 2007 | zukowski-2007-cscans | search: shared scans | accepted: card |
| Lang et al., ICDE 2007 | lang-2007-grouping | search: shared scans | accepted: secondary card; full text missing |
| Świtakowski et al., PBM, PVLDB 2012 | switakowski-2012-pbm | forward from cooperative scans | accepted: card |
| Mohan et al., CoorDL, PVLDB 2021 | mohan-2021-coordl | search: pass-based caching | accepted: card |
| Kumar, Sivathanu, Quiver, FAST 2020 | kumar-2020-quiver | backward from CoorDL | accepted: short card |
| Dryden et al., NoPFS, SC 2021 | dryden-2021-nopfs | search: clairvoyant prefetching | accepted: abstract card |
| Khan et al., SHADE, FAST 2023 | khan-2023-shade | search: DL caching | rejected: importance sampling does not transfer to uniform passes (abstract card) |
| Linux workingset and MGLRU (source) | linux-2026-workingset-mglru | search: page cache cyclic scans | accepted: card |
| Beamer, thesis 2016 (GAIL) | beamer-2016-thesis | search: graph cost model | accepted: card |
| Beamer et al., "Locality exists in graph processing", IISWC 2015 | – | backward from beamer-2016-thesis | pending: Ch. 5 of the thesis covers it; not read |
| Pang, Carey, Livny, memory-adaptive sort, VLDB 1993 | pang-1993-sort | seed | accepted: card |
| Pang, Carey, Livny, partially preemptible hash joins, SIGMOD 1993 | pang-1993-pphj | seed | accepted: secondary card; full text missing |
| Zhang, Larson, VLDB 1997 | zhang-1997-mergesort | seed | accepted: card |
| Dageville, Zaït, Oracle9i, VLDB 2002 | dageville-2002-oracle | seed | accepted: card (read in full) |
| Davison, Graefe, SIGMOD 1995 (resource broker) | doi:10.1145/223784.223845 | seed | missing (ACM) |
| Davison, Graefe, memory-contention responsive hash joins, VLDB 1994 | davison-1994-mcrhj | backward from the 1995 broker | accepted: card |
| Nag, DeWitt, CIKM 1998 | doi:10.1145/288627.288647 | seed | missing (ACM): high priority |
| Kohn, Leis, Neumann, ICDE 2018 | kohn-2018-adaptive | seed | accepted: card |
| Spark AQE: Xue et al., PVLDB 2024 | xue-2024-aqe | seed | accepted: card |
| Spark AQE documentation 4.3.0 | spark-2026-aqe-docs | seed | accepted: card |
| Behm et al., Photon, SIGMOD 2022 | behm-2022-photon | seed (does Photon discuss AQE) | accepted: card |
| Markl et al., POP, SIGMOD 2004 | doi:10.1145/1007568.1007642 | seed | missing (ACM); the VLDB 2004 demonstration read: raman-2004-pop |
| Avnur, Hellerstein, Eddies, SIGMOD 2000 | avnur-2000-eddies | seed | accepted: abstract card; rejected for kernels |
| Babcock, Chaudhuri, SIGMOD 2005 | doi:10.1145/1066157.1066172 | seed | missing (ACM; author page refused connection) |
| Dutt, Haritsa, plan bouquets, SIGMOD 2014 | dutt-2014-bouquets | seed | accepted: secondary card; full text missing (TLS error) |
| Haritsa, robust query processing tutorial, PVLDB 2020 | haritsa-2020-rqp | search: robust query processing overview | accepted: card |
| Ioannidis et al., parametric QO, VLDB 1992 | ioannidis-1992-pqo | seed | accepted: card |
| Hulgeri, Sudarshan, VLDB 2002 | hulgeri-2002-pqo | seed | accepted: card |
| Hulgeri, Sudarshan, AniPQO, VLDB 2003 | hulgeri-2003-anipqo | seed | accepted: card |
| Yin, Hameurlain, Morvan, survey 2015 | doi:10.1145/2854006.2854012 | seed | missing (HAL and SIGMOD Record bot walls) |
| Leis et al., "How good are query optimizers, really?", PVLDB 2015 | leis-2015-optimizers | seed | accepted: card |
| Neumann, Freitag, Umbra, CIDR 2020 | – | seed | pending: r1-ooc's seed; local copy `papers/io-memory/2020-neumann-umbra.pdf` |
| Gunrock essentials (code) | gunrock-2026-operators | seed | accepted: card |
| Neo4j GDS memory estimation (code) | neo4j-gds-2026-memest | search: memory estimation per algorithm | accepted: card |
| Galois (operator formulation, worklist policies) | – | seed | pending: not read; r2-kernels may card it |
| Zhang et al., ordered GraphIt, CGO 2020 | – | seed (GraphIt) | pending: local copy `papers/kernels/2020-zhang-graphit-ordered.pdf`; r2-kernels' |
| OpenTuner, PACT 2014 | – | backward from GraphIt | rejected: autotuning is offline and per input (synthesis § 3.5) |
| Spark MEMORY_AND_DISK and Alluxio partial caching | – | search: partial caching | pending: documentation only |
| DuckDB C API v2, extension template | – | duckdb-2026-extensions | pending: not read |
| datafusion-ffi crate | – | datafusion-2026-extension-traits | pending: not read |
| Pedreira et al., Velox, PVLDB 2022 | – | seed | accepted: cited in velox-2026-arbitration (§4.5–4.6 read by a helper); r1-ooc's seed |
| Kabra, DeWitt, mid-query re-optimization, SIGMOD 1998 | – | xue-2024-aqe | pending: not fetched |
| Lyu et al., Spark adaptive parameter tuning, PVLDB 17 (arXiv 2403.00995) | – | xue-2024-aqe | pending: not fetched |
| Oracle 11g automatic memory management; SQL Server memory grant feedback | – | dageville-2002-oracle | pending: documentation |
| Neumann et al., permutable compiled queries, PVLDB 2020 | – | kohn-2018-adaptive | rejected: compile-time trade-offs, not memory |
