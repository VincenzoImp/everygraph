---
id: mang-2025-graph-cutting
title: Finding Logic Bugs in Graph-processing Systems via Graph-cutting (GSlicer)
authors: Qiuyang Mang, Jinsheng Ba, Pinjia He, Manuel Rigger
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3), art. 163)
doi: 10.1145/3725300
record: crossref:10.1145/3725300 (title and venue as recorded in docs/research/sota-testing.md; DOI page returns 403 to scripts)
fulltext: none (ACM DL anti-bot; no preprint found on arXiv, Rigger's site or the first author's page)
local: /home/tux/graphlab/papers/testing/2025-mang-gslicer-poster.pdf (poster); /home/tux/graphlab/papers/testing/2025-mang-graph-cutting.pdf is an HTML block page, not the paper
code: https://github.com/joyemang33/GSlicer @ 6ce2e61d25a5b4bada249c69dcb60e4bb2656248 (MIT)
read: code
read_parts: [graphs/networkx/oracles.py (all), graphs/networkx/entrance.py (test-case generation), found-bugs/overall.csv (all rows), poster (earlier review)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
---
**Problem and contract.** Logic bugs in graph libraries and graph databases (NetworkX,
Neo4j GDS, Kùzu) without a reference implementation. Graph cutting: split V into V1, V2;
compare the algorithm on G with its results on the induced subgraphs G1, G2. With no cut
edges the results must combine exactly; with cut edges, monotone bounds must hold.

**How it works (from the code).** `entrance.py` generates graphs of at most 200 nodes and
1,000 edges (`execute(max_nodes=200, max_edges=1000)`), with uniform or "disconnected
normal" generators and a partitioner, with or without loops, parallel edges and direction.
Each algorithm is assigned one validator from `oracles.py`: `node_dict_equal`,
`node_dict_smaller`, `node_dict_greater`, `value_equal/smaller/greater`, `sum_greater`.
Every comparison uses a tolerance `eps = 1e-2` and reports NaN as a failure.

**Results, with their conditions.** `found-bugs/overall.csv` lists 39 bugs: NetworkX 25 (20
crashes, 5 logic), Kùzu 10 (6 logic, 3 crashes, 1 performance), Neo4j 4 (3 logic, 1 crash);
18 fixed, 16 confirmed, 3 duplicates, 2 unconfirmed (my count of the CSV). The earlier
review counted 18 of the 25 NetworkX bugs on degenerate graphs (no edges, one node, one
edge). The paper's own comparison with baselines was not read (closed).

**Limits.** Tolerance 1e-2 is loose: a relative error of 1% in PageRank or closeness passes.
Small graphs only. Bounds-only relations (lossy cuts) are weak for kernels whose results
are not monotone under subgraphs (PageRank, betweenness).

**Takeaways for Everygraph.**
1. m3-16's R2 (disjoint union) and R3 (induced-subgraph bounds) are this method. Our
   version should be **exact** where the semantics allow (integers, dyadic weights,
   ExactSum totals), not eps = 1e-2: our determinism and exact accumulators make exact
   comparison possible where GSlicer cannot. Where: `crates/everygraph-oracle`
   (`metamorphic.rs`, m3-16). Cost: the generators exist; ~300 lines.
2. Crashes dominate what it found in NetworkX (20 of 25). Our fuzz targets and the
   oracle's degenerate graphs cover that class; the logic-bug yield (14 of 39) is what
   relations add.
3. Run the relations through the four edge-map sources and two budgets, so one relation
   also tests regimes (not done by GSlicer, which tests in-memory libraries).

**Safe claims and do-not-claim.** Safe: "graph cutting found 39 bugs (14 logic) in
NetworkX, Kùzu and Neo4j on graphs of at most 200 nodes" (from the artifact). Do not quote
the paper's baseline comparison or bug-class shares beyond the CSV: the paper was not read.

**Citation leads.** GraphFuzz (Yan et al. 2025); Gamera (PVLDB 2023); GraphGenie (Jiang et al.
ICSE 2024, open PDF at yuanchengjiang.github.io); GDsmith; TLP.

**Decision proposed.** adopt — build R2/R3 exactly, as m3-16 plans; the full paper goes to
missing.md for the baseline comparison only.
