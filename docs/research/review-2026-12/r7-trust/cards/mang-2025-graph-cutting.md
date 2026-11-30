---
id: mang-2025-graph-cutting
title: Finding Logic Bugs in Graph-processing Systems via Graph-cutting (GSlicer)
authors: Qiuyang Mang, Jinsheng Ba, Pinjia He, Manuel Rigger
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3), art. 163)
doi: 10.1145/3725300
record: crossref:10.1145/3725300 (title and venue as recorded in docs/research/sota-testing.md; DOI page returns 403 to scripts)
fulltext: owner download, 2026-11-30 (CC BY 4.0, per the paper's first page)
local: /home/tux/graphlab/papers/r7-trust/2025-mang-graph-cutting.pdf sha256:bd7e8b843445ec51a283bcbf74baca26112ebfac63254f3b23e9f29877a3cc47; poster: /home/tux/graphlab/papers/testing/2025-mang-gslicer-poster.pdf
code: https://github.com/joyemang33/GSlicer @ 6ce2e61d25a5b4bada249c69dcb60e4bb2656248 (MIT)
read: full
read_parts: [paper §1–7, Tables 1–5, Algorithm 1, Figs. 1–9, Listings 1–10 (references skimmed); code: graphs/networkx/oracles.py (all), graphs/networkx/entrance.py, found-bugs/overall.csv (all rows)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
---
**Problem and contract.** Logic bugs in graph libraries and graph databases (NetworkX,
Neo4j with Neo4j-GDS, Kùzu) without a reference implementation. Graph cutting splits V into
V1, V2 and runs the same query or algorithm on G and on the induced subgraphs G1, G2. The
oracle is `res(G1) ⊕ res(G2) ⪯ F(res(G), E_cut)`: a combination operator, a comparison,
and an adjusting function that removes what the cut edges explain (Definition 3.1).

**How it works.**
- Two divisions (§ 3.1). *Lossless*: no cut edges; the generator builds G1 and G2 first and
  takes G as their union, because a connected G has no lossless cut (§ 4.1). *Lossy*: a
  random vertex split of a generated G; the cut edges go to F.
- Theorems 3.1–3.2 prove the relations for every graph-pattern-matching query with a
  connected pattern (lossy: equality after removing matches that use a cut edge) and for
  any pattern (lossless: ⊆, and counts add with ≤).
- Table 1 gives hand-made specifications: PageRank lossless with **pairwise ranking**
  (the order of two nodes in G_i must hold in G; values are not compared); harmonic
  centrality lossless =, lossy ≤; k-core lossless =, lossy ≤ per node; SCC lossless =,
  lossy ⊇ after removing components with cut edges; APSP lossless =, lossy ≥; MST
  (positive weights) lossy ≥ on the weight sum; node similarity lossless =. Proof
  sketches for APSP, SCC and MST (§ 3.3).
- Cypher aggregates swap ⊕ for the aggregate (`COUNT`: +, ≤; `MIN`: min, ≥; § 4.3).
- Algorithm 1 mines relations: for each candidate (⊕, ⪯) with F = identity, run τ random
  small cases; keep it if none fails. 9 candidates ({∪, +, max/min} × {=, ≥, ≤}),
  τ = 20, on 366 NetworkX APIs (§ 5.3).
- The artifact compares with `eps = 1e-2` and reports NaN as a failure (`oracles.py`);
  graphs of at most 200 nodes and 1,000 edges (`entrance.py`). The paper states neither
  number.

**Results, with their conditions.**
- 39 reports: 34 confirmed or fixed (18 fixed), 3 duplicates, 2 unconfirmed ("floating-
  point issues or insufficient input validation") (Table 2). Of the 34: **11 logic bugs**,
  22 crashes or exceptions, 1 hang (Table 3). NetworkX: 4 logic, 18 crashes of 22.
- Kùzu v0.4.1, 24 h each (Table 4): GraphGenie 952 bug-inducing cases, GRev 4,428,
  GSlicer 253; unique logic bugs in the **first 100 cases** of each: 1, 3, 4. GSlicer found
  3 that both baselines missed; the baselines found 3 that GSlicer missed (bugs that do not
  depend on the data, e.g. a redundant pattern node, Listing 9). No false alarm in
  GSlicer's first 100; GraphGenie's 31,880 raw reports came mostly from one false-alarm
  rule (Listing 8).
- Libraries: differential testing across equivalent NetworkX/GDS APIs found 1 of the 4
  logic bugs; so "at least 8 logic bugs" (3 + 4 + 1 count) were missed by baselines
  (§ 5.2).
- The bug class graph cutting finds best is **data interference**: results changed by
  data that should not contribute (Kùzu's worst-case-optimal join disturbed by other
  relationship types, Listing 6; Neo4j triangles with several relation types, Fig. 1).
  A lossless union also exposed a 64-bit count overflow (Listing 3: 2^54 + 2^54 ≤ −2^63).
- Coverage: GSlicer 34.8 % lines of Kùzu against 89.3 % for the unit tests; with both,
  89.4 %. **None of its Kùzu logic bugs was in a line the unit tests missed** (§ 5.3).
- Mined relations: 102 of 366 APIs (≈ 28 %) pass at least one of 9 identity relations;
  no gain beyond 7 relations (Fig. 8). A manual check of 10 mined relations found
  **2 wrong** because τ = 20 cases were too few (§ 5.3). Designing relations by hand took
  25 min for 10 algorithms, 7 with at least one valid relation (§ 5.4).
- Run time is about 99 % in the system under test (Fig. 9).

**Limits.** Small graphs; one tolerance for every float kernel (artifact); bounds-only
relations are weak where results are not monotone under subgraphs; nothing for randomised
kernels (`rand()`, random-walk embeddings) or writes (§ 6). The baseline comparison is
on one system and the first 100 reports of each tool, deduplicated by hand.

**Takeaways for Everygraph.**
1. **Unchanged:** m3-16's R2 (disjoint union) and R3 (induced-subgraph bounds) are this
   method, and our version should compare **exactly** where the semantics allow
   (integers, dyadic weights, `ExactSum` totals). The full read adds the reason: two of
   GSlicer's 39 reports were dropped as "floating-point issues", which an exact relation
   would not produce. Where: `crates/everygraph-oracle` (`metamorphic.rs`, m3-16).
2. **Corrected count:** the evidence is 11 confirmed logic bugs (Table 3), not the 14
   counted from the CSV in round 1 (that count included unconfirmed and duplicate rows),
   and 22 confirmed crashes. The "≥ 8 logic bugs missed by baselines" in m3-16's text
   is the paper's own figure and holds.
3. **New, for m3-16's PageRank row:** the paper avoids value relations for PageRank and
   checks only pairwise order. m3-16's R2 for PageRank (`(n1/n)·PR_1(v)` with no
   dangling nodes) is stronger and correct only under that condition; keep the condition
   in the generator (no dangling node in either part, or a dangling rule that stays
   inside a component) and add the order relation as the fallback when it fails.
4. **New:** the class it finds is data interference. Our analogue is a view or filter
   whose result changes when unrelated edge types, loops or isolated parts are present.
   Run R2 with G2 drawn from a different generator from G1 (other edge types, loops,
   weights), not two copies of one shape.
5. **New:** relations mined by running the code are not evidence until a person checks
   them (2 of 10 wrong at τ = 20). If m3-16 ever mines relations, treat each as a
   proposal, as our rule on agent-written tests already says (synthesis § 3.3).
6. Unchanged: crashes dominate the NetworkX yield; our fuzz targets cover that class.
7. Coverage did not predict these bugs (all in covered lines): coverage targets alone do
   not measure m3-16's value; count kills on seeded bugs instead (synthesis § 3.3).

**Safe claims and do-not-claim.** Safe: "graph cutting found 39 previously unknown bugs in
NetworkX, Neo4j and Kùzu, 34 confirmed, 11 of them logic bugs (Mang et al. 2025, Tables
2–3)"; "in 24 h on Kùzu it found 4 unique logic bugs in its first 100 reports against 1
and 3 for GraphGenie and GRev, and no false alarm". Do not claim that it beats the
baselines in general: the comparison is one system, one version, first 100 reports, and
the baselines found 3 bugs it missed.

**Citation leads.** GraphGenie (Jiang et al. ICSE 2024); GRev (Mang et al.); Gamera
(PVLDB 2023); GDsmith; GDBMeter (TLP for graph DBs); GraspDB (write operations); Ba and
Rigger CERT and DQP (already carded); Barr et al. 2014 oracle-problem survey.

**Decision proposed.** adopt — build R2/R3 exactly, as m3-16 plans, with takeaways 3 and
4 added to its scope.
