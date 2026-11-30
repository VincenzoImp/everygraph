---
id: chen-2025-acgraph
title: "ACGraph: An Efficient Asynchronous Out-of-Core Graph Processing Framework"
authors: Dechuang Chen, Sibo Wang, Qintian Guo
year: 2025
venue: PACMMOD 3(6), art. 290 (SIGMOD 2026)
doi: 10.1145/3769755
arxiv: 2511.07886
fulltext: https://arxiv.org/abs/2511.07886
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/acgraph-2511.07886.pdf sha256:ca3f97983b29b92e3628741eaed91dd0329da84742910905f977b219117d62ea
code: https://github.com/CUHK-DBGroup/ACGraph (no licence file, per the earlier review)
record: S2:e600c867fdc7896485e391b00e2da1c84a916727
read: partial
read_parts: [abstract, § 6.1 settings, Table 1; the earlier review (ooc.md) read it in full with io_engine.hpp, aio.hpp, config.hpp]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph, kim-2022-blaze, papon-2024-cave]
cited_by: []
---
**Problem and contract.** Out-of-core processing on one SSD with little memory; asynchronous
execution for algorithms that admit it (BFS, WCC by label propagation, k-core with k = 10,
single-source PPR, PageRank).

**How it works.** A block-centric priority scheduler, an online worklist that reuses active
blocks already in memory, and asynchronous I/O through io_uring with up to 8,192 4 KiB reads
in flight in batches of 64 (earlier review, `io_engine.hpp`). A synchronous mode exists
(§ 4.3).

**Results, with their conditions.** § 6.1: PageRank is the forward-push algorithm with a
uniform initial distribution and r_max = 10⁻¹⁰, not power iteration; SSPPR uses r_max =
10⁻⁹; WCC is label propagation; k-core is the 10-core. Cache pool 256 MB for ACGraph, CAVE and
Blaze; ACGraph "becomes insensitive to cache pool size once it exceeds a modest threshold
(e.g., 40 MB)". Machine: 2× Xeon Gold 5218, 377 GB RAM, one 1 TB PCIe SSD, kernel 5.8, 3
runs averaged. End-to-end time includes loading. Friendster in Table 1: 66 M vertices, 3.6 B
edges, 15 GB CSR, undirected: the SNAP variant we use. Times appear only on log-scale bar
charts. In synchronous mode the I/O pipeline alone gives 2.0–2.3× over Blaze on MIS (earlier
review, § 6.4).

**Limits.** Asynchronous execution changes results for order-sensitive kernels; no
licence file; its "PageRank" is not ours.

**Takeaways for Everygraph.**
- The handoff's "ACGraph about 20–25 s on Friendster PageRank" is a forward-push workload
  read off a log-scale chart: not comparable, and not quotable (synthesis § 9).
- Pool-size insensitivity: with enough reads in flight, a small cache suffices for these
  workloads. Supports "more memory is not always worth using" (synthesis § 2.2).
- The I/O pipeline is result-neutral for us (fixed reduction blocks, ADR 0012).

**Safe claims and do-not-claim.**
- Safe: ACGraph's PageRank is forward push to r_max = 10⁻¹⁰ on the SNAP Friendster; its
  synchronous-mode pipeline beat Blaze by 2.0–2.3× on MIS on their machine.
- Do not claim: a time in seconds for ACGraph on Friendster; that it computes global
  PageRank by power iteration.

**Citation leads.** Blaze, CAVE, Galois (baselines); forward-push PPR (Hou et al.); io_uring
studies (Jasny'26).

**Decision proposed.** monitor; its pipeline idea is covered by #178's `ReadPool` and by H2.
