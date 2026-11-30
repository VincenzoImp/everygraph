---
id: mhembere-2019-graphyti
title: Graphyti: A Semi-External Memory Graph Library for FlashGraph
authors: Disa Mhembere, Da Zheng, Carey E. Priebe, Joshua T. Vogelstein, Randal Burns
year: 2019
venue: arXiv
arxiv: 1907.03335
fulltext: https://arxiv.org/abs/1907.03335
local: /home/tux/graphlab/papers/communities/2019-mhembere-graphyti.pdf sha256:d2bd568e5b45318ecce2b904a105d89f918a71210ec3efa4b7f5e8672f42409d
code: https://github.com/flashxio/graphyti (not read)
read: partial
read_parts: [abstract, §1–2, §4.6 Louvain, Fig. 8]
retrieved: 2026-11-30
record: openalex W2954861081
cites: []
cited_by: []
area: r3-communities
---
**Problem and contract.** Semi-external (O(n) in RAM, O(m) on SSD) graph algorithms on
FlashGraph, with asynchronous I/O and a page cache of its own.

**How it works.** Louvain (§4.6) never rewrites the graph: "Avoid graph structure
modification". Lazy deletion with a partitioned bitmap and a community representative
per community; higher levels are messages and metadata over the level-0 edges.

**Results, with their conditions.** Fig. 8: twice as fast as a version that writes each
level to a RAM disk. No modularity, no graph sizes for Louvain in the section read.

**Limits.** No quality evidence; deeper levels pay growing messaging cost (stated).

**Takeaways for Everygraph.** M1-02 rejected "never build level 1" (L4) on arithmetic
(about 3× the spill path). Nothing here changes that: Graphyti gives no Friendster-scale
number. The design rule that matters is the one already adopted: a sub-round's reads must
be known ahead (FlashGraph's selective, asynchronous reads), as ADR 0029's read-ahead does.

**Safe claims and do-not-claim.** Safe: "a semi-external Louvain exists that avoids
rewriting levels". Do not claim it reaches in-RAM quality: not reported.

**Citation leads.** FlashGraph (FAST'15); Zheng et al., SAFS.

**Decision proposed.** reject (L4 already rejected; nothing new).
