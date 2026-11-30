---
id: hao-2025-rapidstore
title: "RapidStore: An Efficient Dynamic Graph Storage System for Concurrent Queries"
authors: Chiyu Hao, Jixian Su, Shixuan Sun, Hao Zhang, Sen Gao, Jianwen Zhao, Chenyi Zhang, Jieru Zhao, Chen Chen, Minyi Guo
year: 2025
venue: arXiv preprint 2507.00839 (venue not confirmed in this pass)
arxiv: 2507.00839
record: arxiv:2507.00839
fulltext: https://arxiv.org/abs/2507.00839
local: /home/tux/graphlab/papers/dynamic/2025-rapidstore.pdf sha256:b8fec00762ab68d23e3f14d1c84c12b38f8defc8e01422dfbc0ae7c589a7963b
code: none checked
read: partial
read_parts: [abstract, §1 problem statement (per-edge versioning cost), design overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [su-2025-revisiting]
cited_by: []
---
**Problem and contract.** In-memory dynamic graph storage for read-heavy workloads with
concurrent writes.

**How it works.** Decouples read and write management and keeps version data apart from
graph data, instead of per-edge MVCC versions whose checks slow every scan (§1).

**Results, with their conditions.** "Fast and scalable concurrent graph queries"
(abstract); tables not read in this pass.

**Limits.** In memory; venue not confirmed.

**Takeaways for Everygraph.** The same group that measured the 2.4–11× CSR gap
(`su-2025-revisiting`) concludes that per-edge versions must go and versions must be
coarse and separate. Everygraph's commit-level versions (whole runs) are the extreme of
that direction. Evidence only.

**Safe claims and do-not-claim.** Safe: "RapidStore separates version data from graph
data to avoid per-edge version checks." No numbers quoted.

**Citation leads.** su-2025-revisiting; GTX; Spruce.

**Decision proposed.** monitor.
