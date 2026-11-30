---
id: fan-2015-caseagainst
title: "The case against specialized graph analytics engines"
authors: Jing Fan, Adalbert Gerald Soosai Raj, Jignesh M. Patel
year: 2015
venue: CIDR 2015
doi: none (CIDR)
fulltext: https://www.cidrdb.org/cidr2015/Papers/CIDR15_Paper20.pdf
local: /home/tux/graphlab/papers/r1-ooc/2015-fan-caseagainst.pdf sha256:b93099f6d9014138dc80db0d84661f2f1a4797bdc6903762e98a64ccda8a5451
code: none
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 10 pages: §§ 1–7, Tables 1–5, Figs. 1–4 (bar values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
---
**Problem and contract.** Whether an RDBMS can run vertex-centric graph analytics as well
as GraphLab and Giraph on one node. Grail translates a vertex program into SQL (tables
`edge`, `vertex`, `next`, `cur`, `message`; a join for "send", a group-by for "combine").

**How it works.** T-SQL generated per iteration; indexes on `edge(src, dest)` or
`edge(dest, src)` by message direction; the message table is not materialized (join and
aggregate fused) (§ 4.7). The RDBMS's buffer pool handles data larger than memory.

**Results, with their conditions.** One node per system, 16 cores, 96 GB; SQL Server 2014
on Windows, GraphLab 2.2 and Giraph 1.1 on Linux. PageRank (10 iterations), SSSP, WCC on
web-Google, Orkut, Twitter (24 GB) and uk-2007-05 (56 GB) (§ 5). Specialized engines win
on the small graph (GraphLab 2.5× on GO SSSP); Grail catches up as the graph grows;
"neither Giraph or GraphLab can run the UK dataset which is only 56GB", and GraphLab
needs "about 90GB of working memory" for the 24 GB Twitter file (§ 5.2, 5.4). The SQL load
times are warm buffer pool times; cold adds "about 10%".

**Limits.** A position paper: bar charts without tables, different operating systems for
the two sides, baselines that are distributed engines run on one node, no out-of-core
graph engine in the comparison, a commercial RDBMS.

**Takeaways for Everygraph.**
- The argument for a buffer-managed design is **graceful behaviour past memory**, not peak
  speed: the engines that need everything in memory fail outright. This supports the
  plan's "refuse before work, never crash" promise and the no-cliff goal (synthesis § 2,
  Kuiper'24), from a different community (relational).
- No technique here is better than what the area already has (scan forms, explicit
  residency). It is an anti-echo-chamber check: the relational view agrees with the
  out-of-core view on what matters.

**Safe claims and do-not-claim.**
- Safe: on their node, GraphLab and Giraph could not run uk-2007-05 (56 GB on disk) with
  96 GB of memory, while SQL Server finished.
- Do not claim: that an RDBMS is faster than a native out-of-core engine; none was tested.

**Citation leads.** Vertexica (Jindal et al.); "Of hammers and nails" (Najork et al.);
Han et al. on Pregel-like systems (PVLDB 2014); later GRFusion and DuckPGQ (r12).

**Decision proposed.** context only (anti-echo-chamber check); no change.
