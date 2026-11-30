---
id: kamm-2023-gdbmeter
title: Testing Graph Database Engines via Query Partitioning (GDBMeter)
authors: Matteo Kamm, Manuel Rigger, Chengyu Zhang, Zhendong Su
year: 2023
venue: ISSTA 2023, 140-149
doi: 10.1145/3597926.3598044
record: crossref:10.1145/3597926.3598044 (s2:a2a514ed839dafdd0fb76d6c2615f25f35bf8087, openAccess HYBRID, CC BY)
fulltext: none read. Tried: https://dl.acm.org/doi/pdf/10.1145/3597926.3598044 (403 to scripts, although CC BY); https://www.manuelrigger.at/preprints/GDBMeter.pdf (404); https://www.manuelrigger.at/publications/ (no GDBMeter PDF link); arXiv API title search (no hit)
local: none
code: https://github.com/gdbmeter/gdbmeter @ 1a743f762ee852db431d935f24986cb4d693bce9 (licence not checked: GitHub API rate-limited) - README only
read: inaccessible
read_parts: [repository README; Gamera's comparison (zhuang-2023-gamera §6.3)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: [zhuang-2023-gamera]
---
**Problem and contract.** Logic bugs in graph databases (Neo4j, RedisGraph, JanusGraph) found
by porting TLP to graph queries: partition a query's result by a predicate p into p, NOT p,
p IS NULL; the union must equal the unpartitioned result (README; Gamera §2.3).

**How it works (README only).** "Predicate Partitioning" for Cypher and a subset of Gremlin.
The README lists three *less successful* oracles it also implements: Empty Result (an empty
result stays empty if no nodes are added), Non-Empty Result (a non-empty result stays as long
as none of its nodes is removed), Refinement (matching on a subset of the values of a previous
result returns a superset of it). Logs allow replay; reduction is manual.

**Results, with their conditions.** Not read. Second-hand: Gamera reports that GDBMeter
"previously detected a total of 40 bugs on older versions" and, on newer versions in Gamera's
48-h setup, 5 logic bugs, all also found by Gamera (zhuang-2023-gamera §6.3).

**Limits.** Paper unread: no claim about its evaluation can be made here. The README's
ranking of its own oracles (partitioning more successful than empty/non-empty/refinement) is
the authors' statement without numbers.

**Takeaways for Everygraph.**
1. For views and queries, partitioning (TLP) is the relation with the best track record in
   both relational and graph databases (rigger-2020-tlp); refinement-style relations
   ("narrower filter ⇒ subset") were less productive for GDBMeter's authors - build TLP and
   fusion (zhuang-2023-gamera) first, subset relations (jiang-2024-graphgenie) after.
2. Nothing for kernels.

**Safe claims and do-not-claim.** Safe: "GDBMeter ports TLP to graph databases (Kamm et al.
2023)". Do not quote its bug counts from this card (second-hand from Gamera).

**Citation leads.** Missing-paper list: full text at dl.acm.org/doi/pdf/10.1145/3597926.3598044
(CC BY - a browser download is legal); Grand (Zheng et al. ISSTA 2022,
10.1145/3533767.3534409; Semantic Scholar marks it CLOSED, no open copy found).

**Decision proposed.** defer (read the CC BY paper by hand if m7's view tests need its
evaluation); no change to plans.
