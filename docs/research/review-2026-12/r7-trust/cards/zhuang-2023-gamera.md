---
id: zhuang-2023-gamera
title: Testing Graph Database Systems via Graph-Aware Metamorphic Relations (Gamera)
authors: Zeyang Zhuang, Penghui Li, Pingchuan Ma, Wei Meng, Shuai Wang
year: 2023
venue: PVLDB 17(4), 836-848
doi: 10.14778/3636218.3636236
record: crossref:10.14778/3636218.3636236
fulltext: https://doi.org/10.14778/3636218.3636236 (VLDB open, CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/testing/2023-zhuang-gamera.pdf sha256:53452292c37a18d4bbf620f6f5f3b9c2c6bd163295a4ca308c54dc9d30bdf3d7
read: full
read_parts: [§1-9, Tables 1-6, Listings 1-5]
retrieved: 2026-11-30
area: r7-trust
cites: [hua-2023-gdsmith, kamm-2023-gdbmeter, rigger-2020-tlp, rigger-2020-norec, mckeeman-1998-differential]
cited_by: []
---
**Problem and contract.** Logic bugs (wrong result sets) in graph databases queried by Cypher
or Gremlin, without a reference system. Oracle: metamorphic relations (MRs) over query results
on one database. Graphs are small random labelled property graphs (100 nodes, 200 edges).

**How it works.** Three MR classes (Table 2, §4). *Elementary*: spouse symmetry; ancestor ⇔
descendant; B in out-k-hop(A) ⇔ A in in-k-hop(B); connectivity transitivity; path counts
(paths A→B × paths B→C avoiding A = paths A→C via B); shortest path does not get shorter when
an inner node is removed. *Compound*: pattern fusion (result of p AND q = R_p ∩ R_q; OR = ∪)
and pattern partitioning (TLP on graph patterns). *Dynamic*: add, delete, update data, or
change data irrelevant to the pattern, and predict the change of the result. Queries come from
GDsmith's skeleton generator (Cypher) and Grand's traversal model (Gremlin) (§5).

**Results, with their conditions.** 7 GDBs, 10 rounds per MR class per GDB, 1,000 rounds for
deletion; 48 h in total on a 6-core i7, 32 GB, macOS (§6.1). 39 bugs, 15 confirmed, 3 fixed
(Table 4). By class (Table 5): compound 30 (fusion 25, partitioning 5), dynamic 4, path 3,
node/edge 2; update and irrelevant-data MRs found 0. By type (Table 6): 21 logic, 9 crash,
9 error. Grand: 1,420 reports from 10,000 queries, 8 true bugs, all crash/error, 0 logic.
GDBMeter: 5 logic bugs, all also found by Gamera. GDsmith: true positives not counted (§6.3).
Graph size: "negligible impact" from a preliminary study whose data are not shown (§6.1).

**Limits.** Authors: duplicates and manual reduction; incomplete syntax, no graph algorithms
such as pageRank() (§7). Mine: (1) the class of a bug is assigned by hand ("closely related",
§6.2), and crashes found by a single query are counted under the MR that issued it; so
"30 of 39 by compound MRs" includes crash and error bugs, and Table 5 cannot be read as logic
bugs per relation. (2) The path-count MR is not sound as stated: a simple A→B path joined to a
simple B→C path can repeat a node; §4.1.2 gives no condition against it. "No false positives
since it is MT" (§6.3) is a claim, not a measurement. (3) No statistics, one run per setup,
no time-to-bug. (4) Comparison with GDBMeter is on newer versions that GDBMeter already
cleaned.

**Takeaways for Everygraph.**
1. *Correction to m3-16's "Why".* It says "in Gamera the union and partition relations found
   30 of 39 bugs". Gamera's compound MRs are set algebra over *query results* (fusion 25,
   partition 5), not disjoint union of graphs, and the 30 include crash/error bugs. The support
   for graph union/cut on kernels is GSlicer (mang-2025-graph-cutting), not Gamera. Edit the
   sentence; cost nil.
2. *Fusion for views (ADR 0010, m7-04).* view(p ∧ q) has edge set E_p ∩ E_q and
   view(p ∨ q) has E_p ∪ E_q; degrees and edge counts of the AND/OR views follow by
   inclusion-exclusion; masked and materialized forms must agree. With TLP (rigger-2020-tlp) this
   is the pair that found 30 of Gamera's bugs. Where: `crates/everygraph-query/tests/`. Cost:
   tens of lines. Test: seed a bug in predicate composition (OR evaluated as AND on one block
   boundary) and check the fusion relation catches it.
3. *Elementary MRs for m7 point queries (ADR 0021).* out-k-hop/in-k-hop symmetry reaches the
   derived in-adjacency (m2-11), like R5; "removing an inner node never shortens d(a,b)" and
   d(a,b) = d(b,a) (undirected) for m7-02. Exact, cheap; add when m7-01/02 land.
4. Skip the path-count MR and dynamic/update MRs: unsound or 0 bugs.

**Safe claims and do-not-claim.** Safe: "graph-aware MRs found 39 bugs (21 logic) in 7 graph
databases on 100-node graphs; Grand's differential oracle gave 1,412 false alarms in 10,000
queries". Do not claim: "union/partition relations find most bugs", "larger graphs do not
help" (no data shown), or any per-relation logic-bug rate.

**Citation leads.** GDBMeter (Kamm et al. ISSTA 2023); Grand (Zheng et al. ISSTA 2022,
10.1145/3533767.3534409); artifact github.com/cuhk-seclab/Gamera; GraphGenie
(jiang-2024-graphgenie); later GDB testers citing Gamera (search "graph database testing"
2024-2026).

**Decision proposed.** adopt (fusion + TLP for views; k-hop symmetry for point queries);
reject the path-count MR. Correct m3-16's citation.
