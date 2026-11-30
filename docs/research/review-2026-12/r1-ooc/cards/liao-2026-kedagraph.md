---
id: liao-2026-kedagraph
title: "Kedagraph: memory-efficient out-of-core graph processing system with high applicability"
authors: Bo-Cheng Liao, Shu-Chun Chou, Sun-Yuan Hsieh
year: 2026
venue: The Journal of Supercomputing 82(9), art. 530
doi: 10.1007/s11227-026-08638-8
fulltext: none obtained this time (CC BY; link.springer.com answers a "Client Challenge" page; the PDF URL redirects to idp.springer.com)
local: none
code: none found (GitHub search "Kedagraph", 2026-11-30)
record: S2:8892ca23c03a4d97d25a23955d17e7feab89a20b (DBLP journals/tjs/LiaoCH26)
read: abstract
read_parts: [abstract (NCKU research portal, OpenAlex); the earlier review read the method text from the publisher's HTML without its tables (ooc.md § 1)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph, vora-2019-lumos]
cited_by: []
---
**Problem and contract.** An out-of-core system with three "streamers" (grid,
primary-secondary, vertex) for WCC, PageRank and community detection, compared with
GridGraph, LUMOS and GraphChi.

**How it works.** The user picks the streamer per algorithm; a compression scheme (XOR of
consecutive ids, which the earlier review showed is never smaller than gaps for sorted
lists).

**Results, with their conditions.** Not verified. The handoff quotes KedaGraph 107.74 s and
LUMOS 352.83 s for 10 PageRank iterations at an 8 GB limit (i7-4790, SSD, 16 GB), "Tab. 3".
The table could not be read.

**Limits.** Commodity desktop of 2014; the comparison set is old (GraphChi, GridGraph,
LUMOS).

**Takeaways for Everygraph.** None until the tables are read. The handoff's numbers must not
be quoted.

**Safe claims and do-not-claim.**
- Safe: KedaGraph offers three streamers chosen per algorithm and a compression scheme
  (abstract).
- Do not claim: 107.74 s or 352.83 s, or any ratio to LUMOS.

**Citation leads.** None new.

**Decision proposed.** reject its codec (earlier review); tables in missing.md (priority 3:
they only verify a handoff number).
