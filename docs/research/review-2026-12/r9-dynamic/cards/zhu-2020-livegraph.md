---
id: zhu-2020-livegraph
title: "LiveGraph: A Transactional Graph Storage System with Purely Sequential Adjacency List Scans"
authors: Xiaowei Zhu, Guanyu Feng, Marco Serafini, Xiaosong Ma, Jiping Yu, Lei Xie, Ashraf Aboulnaga, Wenguang Chen
year: 2020
venue: PVLDB 13(7) 2020
doi: 10.14778/3384345.3384351
arxiv: 1910.05773
record: crossref:10.14778/3384345.3384351
fulltext: https://arxiv.org/abs/1910.05773
local: /home/tux/graphlab/papers/dynamic/2020-zhu-livegraph.pdf sha256:c345f84bba3c82d059510065438726171b87534731ffbf70dfdd091dbcf63b67
code: https://github.com/thu-pacman/LiveGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, Transactional Edge Log design overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph, su-2025-revisiting, huang-2025-bach]
---
**Problem and contract.** A transactional graph store whose adjacency scans stay purely
sequential, for real-time analytics on fresh data.

**How it works.** Each vertex's edges live in a Transactional Edge Log (TEL), an
append-only per-vertex log with per-edge creation/invalidation timestamps and a Bloom
filter; concurrency control uses the TEL layout (§1). Deleted vertex ids are recycled
(reported by `yu-2024-lsmgraph` §5.1).

**Results, with their conditions.** Not re-read in this pass. Third parties: LSMGraph is
36–51× faster at inserts on disk; Su et al. measure LiveGraph at 2.5× CSR on lj PageRank
single-threaded (11.88 vs 4.66 s, Table 5).

**Limits.** Per-edge timestamps and version checks on every scan.

**Takeaways for Everygraph.** Per-edge timestamps serve transactions; Everygraph's
per-event *time* column serves windows and is a different thing (data, not concurrency).
Do not merge the two notions. Id recycling, which LiveGraph introduced, is the practice
Everygraph must exclude (see `yu-2024-lsmgraph`).

**Safe claims and do-not-claim.** Safe: "LiveGraph keeps a per-vertex append-only edge log
with timestamps." Do not quote its own numbers (not re-read).

**Citation leads.** RisGraph (same group); Teseo; GFE driver.

**Decision proposed.** reject as a store.
