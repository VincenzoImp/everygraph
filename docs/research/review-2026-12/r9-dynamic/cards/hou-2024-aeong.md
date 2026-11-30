---
id: hou-2024-aeong
title: "AeonG: An Efficient Built-in Temporal Support in Graph Databases"
authors: Jiamin Hou, Zhanhao Zhao, Zhouyu Wang, Wei Lu, Guodong Jin, Dong Wen, Xiaoyong Du
year: 2024
venue: PVLDB 17(6) 2024
doi: 10.14778/3648160.3648187
arxiv: 2304.12212
record: s2 citegraph row (DOI 10.14778/3648160.3648187); arxiv:2304.12212v2
fulltext: https://arxiv.org/pdf/2304.12212
local: /home/tux/graphlab/papers/r9-dynamic/2023-hou-aeong.pdf sha256:aa035114f32ad6b98f290a99dd75b03a79a4b25e03742fb14dc7fa50d1a3ec6d
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §2 related work on snapshot+delta, §3 overview of the hybrid storage]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [li-2026-tva]
---
**Problem and contract.** A transactional graph database (built on Memgraph) that keeps
the whole history of vertices, edges and properties and answers temporal queries.

**How it works.** Current storage holds the newest versions; historical storage holds
older ones, moved there asynchronously. History is stored as "anchor + delta": a full
version of an object periodically, and the changes between anchors (§1, §3).

**Results, with their conditions.** 5.73× lower storage and 2.57× lower temporal query
latency than the systems it compares against (abstract).

**Limits.** OLTP database; per-object versions; not an analytics engine.

**Takeaways for Everygraph.** Anchor + delta per object is Chronos's snapshot groups at
object granularity. For Everygraph's append-only events no per-object versions are
needed; the only "modified value" case is a property that is overwritten (see
`han-2014-chronos`), which could later be stored as events with "last value"
semantics. No reservation.

**Safe claims and do-not-claim.** Safe: "AeonG keeps current and historical versions
apart and stores history as anchors plus deltas." Do not compare its latencies with
analytics engines.

**Citation leads.** TVA (2026, same group); Clock-G; T-GQL; Aion.

**Decision proposed.** reject (OLTP); monitor.
