---
id: li-2026-tva
title: "TVA: A Version-aware Temporal Graph Storage System for Real-time Analytics"
authors: Wenhao Li, Zhanhao Zhao, Jinhao Dong, Jiamin Hou, Wei Lu, Yunhai Wang, Xiaoyong Du
year: 2026
venue: arXiv preprint 2607.00406 (cited as PVLDB 2026 in Semantic Scholar)
arxiv: 2607.00406
record: arxiv:2607.00406
fulltext: https://arxiv.org/pdf/2607.00406
local: /home/tux/graphlab/papers/r9-dynamic/2026-tva.pdf sha256:ba4a48296954dd4bd342a5892565b844c3c3feca94f2c5663d682c2b37b9e1c2
code: none checked
read: partial
read_parts: [abstract, §1 challenges and contributions, §2 query model (snapshot queries by validity interval), storage overview, §6 setup line and summary numbers]
retrieved: 2026-11-30
area: r9-dynamic
cites: [hou-2024-aeong]
cited_by: []
---
**Problem and contract.** Temporal graph storage with versioned vertices, edges and
properties, for snapshot and time-range queries, with snapshot isolation.

**How it works.** Version metadata is separated from property values; per-vertex
"temporal tables" and hopscotch hashing hold the version metadata of adjacent edges;
"version skipping" reuses what earlier scans found; the store sits on an LSM-tree
whose ordering keeps history readable (abstract, §1, line 1465 of our text copy).

**Results, with their conditions.** Xeon Gold 5220, 128 GB (setup). Up to 9.9× lower
temporal query latency and 2.2× lower storage overhead than AeonG, Clock-G and T-GQL
(abstract, §6).

**Limits.** Transactional store with per-object versions; no analytic kernels at scale.

**Takeaways for Everygraph.** Confirms that the temporal-database line pays per-object
version metadata for updates and deletes that Everygraph does not sell. A snapshot query
there returns "all vertices and edges whose validity intervals intersect t_q" (§2):
interval semantics, which needs the end-time role reserved in `wu-2014-temporalpaths`.

**Safe claims and do-not-claim.** Safe: "TVA reports up to 9.9× lower temporal query
latency than AeonG and others (2026)." Do not treat it as peer-reviewed until the venue
is confirmed.

**Citation leads.** Clock-G; T-GQL; Aion (EDBT 2024).

**Decision proposed.** reject (OLTP); monitor.
