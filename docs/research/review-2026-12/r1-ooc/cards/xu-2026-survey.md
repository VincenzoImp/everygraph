---
id: xu-2026-survey
title: A Survey of Large-Scale Out-of-Core Graph Processing
authors: Xianghao Xu, Fang Wang, Yongli Cheng, Yucheng Zhang
year: 2026
venue: ACM Computing Surveys 58(15), art. 399
doi: 10.1145/3838595
fulltext: https://dl.acm.org/doi/pdf/10.1145/3838595 (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/xu-2026-survey.pdf sha256:06fcca08f0ef17570ad6759efcf3a81fb70f3830da0011f7182833ea8d196097
code: none
record: S2:d5d04b02dd23887f2719ee06a1dfb19b941e2bca (DBLP journals/csur/XuWCZ26)
read: full
read_parts: [all 36 pages: §§ 1–9, Tables 1–6, Figs. 1–6; reference list skimmed]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, yang-2024-grafu, zhu-2015-gridgraph, zheng-2015-flashgraph, liu-2017-graphene, lee-2019-basc, yang-2022-ioeorder, wang-2026-chunkgraph, papon-2024-cave, kim-2022-blaze, chi-2016-nxgraph, kumar-2016-gstore, xu-2023-losc]
cited_by: []
---
**Problem and contract.** A survey of about 70 out-of-core graph systems, organized by
"dimensions of optimization".

**How it works.** Taxonomy (Fig. 1, Tables 1–4): preprocessing (static and dynamic
partitioning; degree-, locality-, future-propagation-aware, global and hardware ordering;
adjacency, id and global compression; reduction and approximation); execution model (BSP,
asynchronous, bounded asynchronous, block-centric); programming model (vertex, edge,
hybrid); access pattern (partition-sequential, page-random); storage (I/O parallelism,
merging, amplification, caching static and dynamic, multi-tier); application-specific,
distributed and GPU out-of-core. § 7 gives a compatibility table (Table 5) and per-pattern
recommendations (Table 6): frontier kernels → source-based or dynamic partitions,
asynchronous, page-random access, caching; global iteration (PageRank) → 2-D partitions,
BSP, sequential access, merging, future values.

**Results, with their conditions.** No new measurement. Numbers are quoted from the papers
(for example GridGraph's preprocessing pays off after 9 PageRank and 27 WCC iterations over
X-Stream on Twitter, § 3.5.2).

**Limits.** Same group as LOSC, HUS-Graph and GraphSD, which it cites prominently; its
recommendations restate the systems' own claims. It has **no section on memory budgets**:
how a system splits or adapts its memory, cost models for a resident fraction, or memory
arbitration do not appear.

**Takeaways for Everygraph.**
- **Saturation check (PROTOCOL coverage 2):** every technique family in its taxonomy is
  already covered by a card, the earlier review, or a routed area (r5 for ordering and
  compression, r9 for dynamic graphs, r8 for GPU and distributed). No new family that
  bears on a decision of this area.
- The gap it leaves (budget use, arbitration, adaptation) is exactly where this area's
  evidence comes from databases (DuckDB, Kuiper'24, Pang'93) and a few graph systems
  (GraphMP, NXgraph, G-Store, TurboGraph++). This is a finding about the literature, and it
  is the anti-echo-chamber result: the graph-systems view and the database view agree on
  scan forms, but only the database side studies budget smoothness.

**Safe claims and do-not-claim.**
- Safe: the survey classifies out-of-core graph systems by preprocessing, execution,
  programming model, access pattern and storage techniques, and recommends source-based
  random access for frontier kernels and 2-D sequential access for PageRank-like kernels.
- Do not claim: its quoted speed-ups as independent measurements.

**Citation leads.** GAC (adaptive caching), KLA (bounded asynchrony), TaijiGraph, PathGraph,
V-Part, MultiLogVC, DynamicShards (its Tables 1–4); all triaged in queue.md.

**Decision proposed.** used for the saturation check; no technique to adopt.
