---
id: wang-2026-chunkgraph
title: High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation and Access
authors: Rui Wang, Weixu Zong, Shuibing He, Songhua Zhou, Xinyu Chen, Zhenxin Li, Zheng Dang
year: 2026
venue: ACM Transactions on Storage
doi: 10.1145/3829357
fulltext: none obtained (CC BY on the ACM DL, HTTP 403 to scripts)
local: none; the ATC'24 version is /home/tux/graphlab/sota-2026-11-26/papers/ooc/chunkgraph-atc24.pdf sha256:52154cd00ef9fa6b870ecea795d6f8375997ddf9a028b210a7b2e37a64128a60
code: ATC'24 artifact on Zenodo (earlier review; licence not checked)
record: S2:92c3f07e1ba3e4b986f19b772f06efa39511b5c0
read: abstract
read_parts: [TOS abstract (OpenAlex); the ATC'24 version was read in full by the earlier review (ooc.md § 0 Q3, § 2)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
---
**Problem and contract.** Graph processing with adjacency on NVMe SSDs, memory 64–128 GB for
a 144 GB graph (ATC'24, earlier review).

**How it works.** ATC'24: 4 levels of aligned chunks (4 KiB–2 MiB), tiny lists in the index,
hubs on huge pages, a locality order. TOS adds (abstract): user-space asynchronous I/O and a
hotness-aware chunk cache.

**Results, with their conditions.** ATC'24: 1.08–2.94× over Ligra on mmap; on PageRank level
or slower (earlier review). TOS: not read.

**Limits.** Raw 4-byte lists; the earlier review found the chunk layout solves problems
our compressed records do not have (a record straddles a 4 KiB boundary about 4% of the
time on Friendster, arithmetic).

**Takeaways for Everygraph.** The TOS additions (asynchronous I/O, a hotness-aware cache)
are the two levers of synthesis §§ 1–2. Their measured value on their machine is unknown
until the text is read.

**Safe claims and do-not-claim.**
- Safe: the TOS version adds user-space asynchronous I/O and a hotness-aware chunk cache
  (abstract).
- Do not claim: any TOS number.

**Citation leads.** The TOS reference list; hotness-aware caches (LAC, GoCache, from the
earlier review).

**Decision proposed.** monitor; full text in missing.md (priority 2). The chunk layout stays
rejected (earlier review); the cache policy is the open part.
