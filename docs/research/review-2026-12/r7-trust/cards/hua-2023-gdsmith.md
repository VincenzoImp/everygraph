---
id: hua-2023-gdsmith
title: "GDsmith: Detecting Bugs in Cypher Graph Database Engines"
authors: Ziyue Hua, Wei Lin, Luyao Ren, Zongyang Li, Lu Zhang, Wenpin Jiao, Tao Xie
year: 2023
venue: ISSTA 2023, 163-174
doi: 10.1145/3597926.3598046
record: crossref:10.1145/3597926.3598046 (also s2:6c755fc901d0b41a5d73c265f64a5aacf62e83b8; arxiv:2206.08530)
fulltext: https://arxiv.org/pdf/2206.08530v1 (preprint "GDsmith: Detecting Bugs in Graph Database Engines", June 2022, 12 pp.; NOT the ISSTA version)
local: /home/tux/graphlab/papers/r7-trust/2022-hua-gdsmith-arxiv.pdf sha256:5744aff153dbd66043d89de5f29f206424faa4636a174811f1b40e27be84ff58
read: partial
read_parts: [preprint: abstract, §1, §3 (Alg. 1, §3.1-3.5), §4 (RQ1-RQ4, Table 3)]
retrieved: 2026-11-30
area: r7-trust
cites: [mckeeman-1998-differential, rigger-2020-norec, rigger-2020-tlp, rigger-2020-pqs]
cited_by: [zhuang-2023-gamera]
---
**Problem and contract.** Random testing of Cypher engines (Neo4j, RedisGraph, Memgraph).
Three generator problems: semantic validity, non-empty results, behaviour diversity. Oracle:
differential testing - cross-engine, cross-version, or cross-optimization (same query, two
instances, compare results); crashes and exceptions count too (§3, §3.5).

**How it works.** Alg. 1: random schema and property graph; queries from a context-free
*skeleton* grammar (clause sequence with holes), holes completed with schema-aware values
(§3.2); queries with non-empty results go to a pool and are structurally mutated; a
property-key frequency table steers completion toward rarely used keys (§3.4). To avoid false
alarms it never generates SKIP without ORDER BY, integer overflow, or division by zero, and
returns few scalar expressions (§3.5). Built on the SQLancer framework, 12K lines of Java.

**Results, with their conditions (preprint).** Laptop i7-8565U, 16 GB, Windows 11 (§4.1).
27 new bugs on released versions: 9 error, 18 wrong-result; 7 fixed, 7 confirmed, 13 reported
(Table 3); 17 by cross-engine, 18 by cross-version oracle (overlapping). Ablation on Neo4j,
one 30-minute run per variant: full GDsmith 3 unique bugs, no mutation 1, no feedback 2,
grammar-only baseline 0 (§4.2.5, §4.3). Non-empty result rate 65-74% vs 25-57% for the
baseline at query length 3-6 (Fig. 3). The confirmed examples all use 1-2 node graphs
(§4.4.2: `CREATE (n), (n1)`, `CREATE (n)`).

**Limits.** Authors: needs two engines or versions; undefined behaviour excluded by
construction. Mine: the ablation is one 30-minute run per arm, no repetitions (Klees criteria
not met, klees-2018-fuzzing); "graph mutation score" (kill 50 graph mutants made by deleting
one property) is a nice adequacy idea, but the evidence is one setup: 26 for GDsmith, about
29 without mutation and about 15 without feedback (my arithmetic from the percentages in
§4.2.4), 5 for the baseline.
Gamera (zhuang-2023-gamera) could not count GDsmith's true positives and found GDsmith misses
graph-structure logic bugs; GDsmith finds Cypher-semantics divergences Gamera misses.

**Takeaways for Everygraph.**
1. Little transfers now: we build no Cypher engine (ADR 0021: GQL/Cypher later via LadybugDB
   or Grafeo, #110). For #110, the cheap oracle is GDsmith's *cross-version* one: the same
   generated query on our adapter and on the engine's native storage. Where: #110 test plan.
2. Its cross-version oracle is what our golden files already do for kernels (`oracle/README.md`,
   golden files); nothing to add.
3. "Graph mutation score" transfers as a measure for the view/query test generators: delete one
   property value or edge from the graph, check that some generated query or view result
   changes. Cheap, reference-free generator adequacy (Goldstein's gap, goldstein-2024-pbt).
   Experiment only if m7 generators are written.
4. Bugs were found on tiny graphs; consistent with GSlicer and GraphFuzz; supports the
   bounded-exhaustive tier in sota-testing.md Challenge 7.

**Safe claims and do-not-claim.** Safe: "skeleton-plus-completion generation with differential
oracles found 27 bugs in three Cypher engines (preprint)". Do not quote the ISSTA version's
numbers (not read); do not claim the ablation shows significance.

**Citation leads.** ISSTA 2023 version (ACM 403; Bronze OA per Semantic Scholar:
https://dl.acm.org/doi/pdf/10.1145/3597926.3598046); artifact github.com/ddaa2000/GDsmith;
Grand (10.1145/3533767.3534409); "Mozi"/"GDBMeter"-style GQL testers 2024-2026.

**Decision proposed.** defer to #110 (GQL through an embedded engine); then cross-version
differential testing on our adapter.
