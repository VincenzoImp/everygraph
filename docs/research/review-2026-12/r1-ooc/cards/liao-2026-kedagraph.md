---
id: liao-2026-kedagraph
title: "Kedagraph: memory-efficient out-of-core graph processing system with high applicability"
authors: Bo-Cheng Liao, Shu-Chun Chou, Sun-Yuan Hsieh
year: 2026
venue: The Journal of Supercomputing 82(9), art. 530
doi: 10.1007/s11227-026-08638-8
fulltext: https://link.springer.com/content/pdf/10.1007/s11227-026-08638-8.pdf (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/liao-2026-kedagraph.pdf sha256:33efd1b1848031f7f6998b7a02da71f3b0e8f94a667df5e7b2153552293d5f69
code: none found (GitHub search "Kedagraph", 2026-11-30)
record: S2:8892ca23c03a4d97d25a23955d17e7feab89a20b (DBLP journals/tjs/LiaoCH26)
read: full
read_parts: [all 22 pages: §§ 1–6, Tables 1–7 (Tables 3–5 read with layout), Figs. 1–6]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph, vora-2019-lumos, xu-2023-losc]
cited_by: []
---
**Problem and contract.** One out-of-core system with three "streamers": a 2-D grid streamer
(WCC, SpMV), a primary–secondary streamer with LUMOS-style future values (PageRank), and a
vertex streamer (label-propagation community detection).

**How it works.** GridGraph-like p × p blocks cut into subgrids of at most 24 MB; ids
compressed by XOR of neighbours plus Simple-8b (Table 7: Friendster 6.86 GB against
GridGraph's 14.45 GB; Twitter 3.58 GB against 11.75 GB); the primary–secondary streamer
replaces LUMOS's per-shard barriers with per-subgrid prerequisites (§ 2.2); reindexing by
in/out-degree ratio; "if sufficient memory is available, block_ii can be pinned".

**Results, with their conditions.** i7-4790 (8 threads), 16 GB, one SSD and one HDD, cgroup
at 8 GB, cold page cache at start, 3 runs. **Table 3 verifies the handoff's numbers:**
Friendster PageRank, 10 iterations, SSD: KedaGraph 107.74 s, LUMOS 352.83 s (3.27×). Table 4
(Twitter, SSD): PageRank 118 / 79 / 71 / 70 / 70 s at 2 / 4 / 6 / 8 / 12 GB; WCC 76 / 35 / 35
/ 35 / 35 s. Table 5: PageRank on SSD 274 s with 1 thread, 70 s with 8.

**Limits.** No ablation (the authors list one as future work), so the 3.27× mixes
compression, scheduling and residency. The compressed graph mostly fits the limit
(Twitter 3.58 GB; Friendster 6.86 GB against an 8 GB cgroup), while LUMOS's GridGraph-format one (14.45 GB for Friendster, plus its secondary layout)
does not: within a run the page cache can hold most of KedaGraph's data. The time curve of
Table 4 flattens at 6 GB, about where the compressed Twitter plus state fits. Machine of
2014.

**Takeaways for Everygraph.**
- The handoff's 107.74 s and 352.83 s are correct as quoted, but they compare a compressed
  graph that nearly fits against an uncompressed one that does not; they say little about
  out-of-core technique. Not comparable with our 34.7 s in-RAM Friendster PageRank
  (different machine, threads and algorithm variant).
- Table 4 is one more smooth time-against-budget curve: compression raises the resident
  fraction for a given budget (as in G-Store and GraphMP).

**Safe claims and do-not-claim.**
- Safe: in their Table 3, KedaGraph ran 10 PageRank iterations on Friendster in 107.74 s
  against LUMOS's 352.83 s, on an i7-4790 with an 8 GB cgroup and an SSD.
- Do not claim: that the 3.27× comes from its streamers; no ablation separates compression.

**Citation leads.** LUMOS, Grafu, LOSC, HUS-Graph, GraphSD (its § 5).

**Decision proposed.** handoff claim verified (with the caveat above); codec stays rejected
(earlier review); no new technique.
