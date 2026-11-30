---
id: jiang-2024-graphgenie
title: Detecting Logic Bugs in Graph Database Management Systems via Injective and Surjective Graph Query Transformation
authors: Yuancheng Jiang, Jiahao Liu, Jinsheng Ba, Roland H. C. Yap, Zhenkai Liang, Manuel Rigger
year: 2024
venue: ICSE 2024
doi: 10.1145/3597503.3623307
record: crossref:10.1145/3597503.3623307 (DOI printed on the paper)
fulltext: https://yuanchengjiang.github.io/docs/GraphGenie-ICSE24.pdf (authors' copy)
local: /home/tux/graphlab/papers/r7-trust/2024-jiang-graphgenie.pdf sha256:a0eb8a4ac73c7ce2c6973a2b6739dda0778ecb440118037cd9ad4a87e358dbf3
read: partial
read_parts: [abstract, §1, §3 overview of the transformations, §4 research questions and comparison with Grand and GDBMeter]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp]
cited_by: []
---
**Problem and contract.** Logic bugs in graph databases (Cypher/Gremlin engines). From a
query Q with a graph pattern, derive Q′ by an injective or surjective mapping of the
pattern's directed edges, so that results are equal, or a subset or superset of Q's.

**How it works.** Pattern-level rewrites (split a path, generalize a label or a direction,
add a redundant pattern), schema-aware generation, result-set comparison.

**Results, with their conditions.** Six GDBMSs; 25 unknown bugs: 16 logic, 3 internal
errors, 6 performance issues (abstract). Against baselines: Grand (differential testing
across GDBMSs) had a false-alarm rate "over 80%"; GDBMeter (query partitioning) missed 6
logic bugs GraphGenie found (§ 1, § 4).

**Limits.** Declarative graph query languages only; the bug counts depend on campaign
length and on engine maturity.

**Takeaways for Everygraph.** Our query layer (ADR 0021, m7: traversal API, BFS between
nodes, k-hop neighbourhoods, views) has the same structure on a small scale: a query with
fewer constraints must return a superset (k-hop with k+1 ⊇ k; a view filter dropped ⊇;
undirected traversal ⊇ directed). These are one-line relations once m7's queries exist.
Differential testing across other graph systems gives many false alarms (Grand, > 80%) —
prefer self-relations over cross-system diffs for queries, and keep cross-system diffs
for kernels whose semantics we pinned (`oracle/SEMANTICS.md`).

**Safe claims and do-not-claim.** Safe: "pattern-transformation relations found logic bugs
in graph databases without false alarms, where cross-system differential testing had many."
Do not transfer bug counts to a kernel library.

**Citation leads.** Grand (ISSTA 2022); GDBMeter (ISSTA 2023); GDsmith (ISSTA 2023); Gamera
(PVLDB 2023); "Testing graph database systems with graph-state persistence oracle"?
(search); Kùzu's own testing.

**Decision proposed.** defer to m7 (queries); then adopt the superset relations.
