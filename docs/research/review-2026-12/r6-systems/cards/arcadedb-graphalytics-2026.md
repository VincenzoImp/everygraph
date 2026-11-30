---
id: arcadedb-graphalytics-2026
title: LDBC Graphalytics platform driver for ArcadeDB, and its multi-vendor benchmarks
authors: ArcadeData
year: 2026
venue: software and vendor benchmark pages
code: https://github.com/ArcadeData/ldbc_graphalytics_platforms_arcadedb @ 1ecc081fa55141709af9ce4b72b78e9c8afafe8c (2026-11-21, Apache-2.0)
fulltext: https://arcadedb.com/benchmarks (fetched 2026-11-30)
read: code
read_parts: [README.md (full), docs/benchmark-graphalytics-official.md (full), docs/benchmark-graphalytics-multivendor.md (vendor table, measurement rules, notes at lines 83-160), arcadedb.com/benchmarks page]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [arcadedb-2026]
cited_by: []
---
**Problem and contract.** Three modes:
1. The official LDBC Graphalytics harness, ArcadeDB only, one load per algorithm,
   outputs validated.
2. A multi-vendor comparison: load once, run six algorithms, warm median of 3, outputs
   exported and validated in an untimed step.
3. LSQB pattern queries.

The headline time is the "engine-reported compute time" of each system. The definitions
differ per engine (README; multivendor doc line 127).

**How it works.** The driver uses ArcadeDB embedded with a GAV (card `arcadedb-2026`).
Every engine computes on the undirected graph, as the reference does. Kùzu and LadybugDB
add a reversed edge table. Docker systems run under 32-36 GB of Docker Desktop memory.
An unattended weekly run (`weekend.py`) isolates each vendor in a process group with time
limits.

**Results, with their conditions.** Apple M5 Pro, 48 GB, Temurin 25 with compact object
headers, 12 GB heap for every JVM system. Warm median of 3; not idle-checked as far as the
pages say. Seconds:

| Graph | System | PR | WCC | BFS | LCC | SSSP | CDLP | Peak GiB |
|---|---|---|---|---|---|---|---|---|
| datagen-7_5-fb (633K V, 34M E) | ArcadeDB embedded | 0.085 | 0.003 | 0.020 | 2.05 | 0.75 | 0.96 | 5.6 |
| same | Kùzu 0.11.3 | 0.85 | 0.181 | 0.043 | n/a | n/a | n/a | 0.8 |
| same | LadybugDB 0.21.2 | n/a | n/a | 7.45 | n/a | n/a | n/a | 0.9 |
| same | Neo4j GDS | 6.84 | 0.021 | 0.45 (wall) | 15.4 | n/a | n/a | 13.3 |
| graph500-22 (2.4M V, 64M E) | ArcadeDB embedded | 0.268 | 0.013 | 0.076 | 46.9 | – | 1.78 | 1.6 (live heap) |
| same | LadybugDB | n/a | n/a | 16.6 | n/a | – | n/a | 1.7 |

- LadybugDB ran only BFS, because "the downloaded `algo` extension (0.21.0) for macOS
  arm64 fails to load (`Library not loaded: @rpath/libnetworkit.dylib`)"
  (multivendor doc line 136). This is the same failure as our lab F2 run on Linux.
- WCC 0.003 s on 34M edges is about 11 billion edges per second. That is only plausible
  because the Afforest sampling skips the giant component (GraphAlgorithms.java:610-635).
  It is not an edge rate.
- The largest graph is 64M edges. Nothing at Friendster scale.

**Limits.** One laptop; a vendor's own harness; "engine-reported" times are not like for
like across engines (the authors say so); Docker memory pressure on some systems; no idle
check. ArcadeDB is tuned on these two graphs.

**Takeaways for Everygraph.**
1. *A per-vendor process group with time and no-output limits, and validation in an
   untimed step after a timed summary call.* Our harness already isolates runs. The
   untimed full-output validation is the rule we lack for reference tools (sota-review
   defect 9). Where: m3-12 / m8-03. Test: one reference row with a wrong output must
   become `invalid`.
2. *LadybugDB has no working PageRank or WCC in two independent harnesses* (ours on Linux
   0.22.3, ArcadeDB's on macOS 0.21.x). Before 0.23.0, any claim that "Ladybug runs
   algorithms" had no evidence.
3. *Graphalytics graph500-22 and datagen-7_5-fb are cheap shared points.* We can run them
   and compare with ArcadeDB's table by ratio only, never in absolute terms (different
   hardware).

**Safe claims and do-not-claim.** Safe: "in ArcadeDB's harness, LadybugDB ran only BFS because its algo extension failed to load (multivendor doc line 136)". Do not claim: any cross-system ratio from this harness as a fact about the engines (vendor harness, "engine-reported" times differ per engine, a laptop).

**Citation leads.** LDBC Graphalytics spec (arXiv 2011.15028); the GraphBLAS Graphalytics platform (ldbc_graphalytics_platforms_graphblas); AvantGraph/GraphAlg (arXiv 2601.06705).

**Decision proposed.** experiment. Add datagen-7_5-fb and graph500-22 to the experiment
step's small set (see synthesis § 6), validated against the LDBC references that m1-20
already reads.
