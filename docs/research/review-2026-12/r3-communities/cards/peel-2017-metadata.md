---
id: peel-2017-metadata
title: The ground truth about metadata and community detection in networks
authors: Leto Peel, Daniel B. Larremore, Aaron Clauset
year: 2017
venue: Science Advances 3(5): e1602548
doi: 10.1126/sciadv.1602548
arxiv: 1608.05878
record: openalex W2513567506
fulltext: https://arxiv.org/pdf/1608.05878
local: /home/tux/graphlab/papers/r3-communities/2017-peel-metadata.pdf sha256:5279dfe594b63f2c04bd63a7db108254ac1013809c362f50015b2c506a80d17d
code: BESTest and neoSBM re-implemented in clust-libreville-rs `src/assess.rs` (MIT; not Peel's code)
read: partial
read_parts: [abstract, introduction, Theorems 1 and 3 statements (no uniqueness; No Free Lunch), BESTest and neoSBM outlines]
retrieved: 2026-11-30
cites: [yang-2012-groundtruth]
cited_by: [clustlibreville-2026]
area: r3-communities
---
**Problem and contract.** Is it valid to score community detection by agreement with node
metadata treated as ground truth?

**How it works.** Theorem 1: for a fixed network, many generative partitions can produce
it, so no algorithm can uniquely recover "the" communities. Theorem 3: a No Free Lunch
theorem — no method is best over all community detection tasks. Two tools relate metadata
to structure: BESTest (a likelihood test of the metadata partition under the DC-SBM,
p-value by permuting labels) and neoSBM (how many nodes leave their metadata group as
leaving gets cheaper).

**Results, with their conditions.** Synthetic and real networks (small to medium).

**Limits.** Model-based tests; at our scale only the closed-form statistics are cheap.

**Takeaways for Everygraph.** The quality protocol must not treat SNAP ground-truth groups
(yang-2012-groundtruth) as truth: report precision/recall as agreement with one kind of
metadata, never as accuracy. BESTest's statistic is closed form from block edge counts,
so "does this metadata explain the graph as well as our level?" is cheap for a user's
attribute column (m4-08 community tools). Where: m4-05, m4-08.

**Safe claims and do-not-claim.** Safe: "metadata are not ground truth; no community
detection method is best for every task (Theorems 1 and 3)". Do not use it to dismiss
ground-truth comparisons altogether.

**Citation leads.** Newman and Clauset 2016 (structure and inference with metadata);
Hric, Darst, Fortunato 2014.

**Decision proposed.** adopt (protocol wording; metadata comparison as a tool later).
