---
id: kim-2026-arcadedb
title: "ArcadeDB in Python: An In-Process Multi-Model Database"
authors: Taewoon Kim
year: 2026
venue: SciPy 2026 (Proceedings of the 25th Python in Science Conference, pp. 509-520)
doi: 10.25080/fwvt2525
arxiv: 2611.07971
fulltext: https://arxiv.org/pdf/2611.07971
local: /home/tux/graphlab/papers/r6-systems/arxiv-2611.07971.pdf sha256:774631231987f59ddf8217302abe09f0d3d200efa8f3faa85b27b8a05e94bee4
code: https://github.com/humemai/arcadedb-embedded-python (not cloned; Apache-2.0 per the paper)
read: full
read_parts: [§1-7, Tables 1-6, Fig. 1-2, footnotes 1-5]
retrieved: 2026-11-30
area: r6-systems
record: arXiv:2611.07971; doi:10.25080/fwvt2525
cites: [arcadedb-2026]
cited_by: []
---
**Problem and contract.** A Python wheel that runs the ArcadeDB Java engine in-process
through JPype and a bundled, jlink-trimmed JRE (about 70 MB per wheel). One database
object serves SQL documents, OpenCypher on the property graph, and vector search. Results
return as lists, NumPy, pandas or Arrow.

**How it works.** JVM in the Python process (§3). Bulk loads cross into the JVM once per
batch (`graph_batch`, `insert_many`). Graph analytics use a GAV (§4.3). Results pass
through one packed columnar buffer; `to_arrow()` wraps it (§5.1).

**Results, with their conditions.** i9-12900HK, 8 logical cores per container, 61 GiB,
Samsung 980 PRO; Docker, one container at a time; median of 5 fresh containers;
ArcadeDB 26.8.1; LadybugDB 0.18.1 (footnotes 1-3). Corpus: Cross Validated Stack
Exchange, 426k posts, 346k users.
- Graph (Table 3): OLAP suite LadybugDB 65.7 ms against ArcadeDB 839.6 ms with a GAV
  (2,023 ms without). GAV build 1.49 s. Peak memory 684 MiB against 11,037 MiB; disk
  41 MiB against 1,841 MiB. OLTP 525 against 3,212 ops/s, but LadybugDB syncs every
  commit and ArcadeDB does not (595 against 525 ops/s when both sync).
- Result transport (Table 6): 100k rows, `iter_dicts` 1,978 ms against `to_arrow`
  109 ms.
- The OLAP suite is four traversal-and-aggregation queries, not Graphalytics kernels
  (footnote 4).

**Limits.** A small graph (well under 1M edges). The author is not from ArcadeData; the
paper says Claude drafted text and helped run experiments. Memory is the container peak,
which includes a 16 GiB-capped heap.

**Takeaways for Everygraph.**
1. *The JVM tax is visible:* about 16× more peak memory than LadybugDB on the graph
   workload (Table 3). An embedded engine in Python is judged on memory as much as on
   speed. This supports our hard-budget promise as a user-visible difference.
2. *Row-wise result transport costs 18× Arrow at 100k rows* (Table 6). We already return
   Arrow (FINDINGS § F2); keep row APIs out of the hot path.
3. On a small graph, a dedicated graph engine (LadybugDB) was 13× faster than ArcadeDB on
   analytical queries. This is evidence against reading ArcadeDB's Graphalytics wins as
   general.

**Safe claims and do-not-claim.** Safe: "on a small Q&A graph, LadybugDB answered an analytical query suite 13× faster than ArcadeDB and used 16× less peak memory (Kim 2026, Table 3)". Do not claim: anything about large graphs from this paper.

**Citation leads.** Its references [8] Datta 2025 (composable Python data stack) and [22] Raasveldt et al. 2018 (fair benchmarking); the arcadedb-embedded-python benchmark suite.

**Decision proposed.** monitor. Nothing to adopt beyond what we do.
