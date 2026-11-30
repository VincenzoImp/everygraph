---
id: dhulipala-2020-sage
title: "Sage: Parallel semi-asymmetric graph algorithms for NVRAMs"
authors: Laxman Dhulipala, Charles McGuffey, Hongbo Kang, Yan Gu, Guy E. Blelloch, Phillip B. Gibbons, Julian Shun
year: 2020
venue: PVLDB 13(9):1598–1613, 2020 (read as arXiv 1910.12310)
doi: 10.14778/3397230.3397251
arxiv: 1910.12310
record: arXiv:1910.12310
fulltext: https://arxiv.org/abs/1910.12310
local: /home/tux/graphlab/papers/r8-scale/2020-dhulipala-sage.pdf sha256:8b25a76c16bcb8551bd2ce6b7c360900094787a55e3064af6de9df9c7a3a394b
code: https://github.com/ParAlg/gbbs/tree/master/sage
read: partial
read_parts: [abstract, §1, §3 PSAM model summary, §5.1–5.2 (graph layout in NVRAM, per-socket copies), §5 results text (1.17×, 1.87×, comparisons with Galois)]
retrieved: 2026-11-30
area: r8-scale
cites: [dhulipala-2018-gbbs]
cited_by: []
---
**Problem and contract.** Graph algorithms where the graph sits read-only in a large,
slower memory (Optane NVRAM, writes ~4× costlier than reads) and mutable memory is O(n)
words in DRAM: the Parallel Semi-Asymmetric Model (PSAM). The same contract as
Everygraph's semi-external regime, with a byte-addressable slow tier instead of an SSD.

**How it works.** Algorithms rewritten so all mutable state is per vertex (graph filters
instead of edge deletion, for example). The graph is never written. Because the graph is
read-only, **one copy is stored on each socket** and threads read the local copy (§5.2).

**Results, with their conditions.** 48-core 2-socket Cascade Lake with Optane (§5).
- §5.2 micro-benchmark (degree count over ClueWeb in CSR on NVRAM): one socket 7.1 s;
  both sockets reading one socket's copy with `numactl -i all` 26.7 s (3.7× worse);
  per-socket copies 4.3 s, 6.2× faster than cross-socket reads.
- Sage in DRAM is 1.17× faster than GBBS (§1); on NVRAM 1.87× faster on average than
  GBBS in Memory Mode across 18 problems; 1.04–3.08× faster than Galois's reported times.
- Hyperlink2012 (3.56 B nodes, 225.8 B edges) runs although it does not fit in DRAM.

**Limits.** The 6.2× replication gain is on Optane, whose 256-byte internal granularity
the authors suspect; on DRAM the gain of replication is not measured here. Optane is
discontinued.

**Takeaways for Everygraph.**
1. *A read-only graph can be replicated per NUMA node.* Our `.eg` file is read-only and
   memory-mapped; the page cache holds one copy, placed where pages are first faulted. On
   a 2–8 socket server, per-socket copies (anonymous, or a per-node mapping with `mbind`)
   trade memory for local reads. Where: m9-13 NUMA scope, as an option the planner
   chooses only when the budget holds k copies. Test: PageRank pull with one mapped copy
   vs one copy per socket on a 2-socket DRAM server.
2. *The semi-asymmetric model is our semi-external contract under another name*, and it
   scaled to 3.56 B nodes. The O(n) state is the limit: at 3.56 B nodes and 32 B/node
   (PageRank f64) it is ~114 GB (arithmetic).

**Safe claims and do-not-claim.** Safe: "with the graph on NVRAM, per-socket copies were
6.2× faster than cross-socket reads in Sage's micro-benchmark (Dhulipala et al. 2020,
§5.2)". Do not claim a DRAM gain of that size.

**Citation leads.** Gill et al. 2020; Izraelevitz et al. (Optane characterization);
semi-external and semi-streaming models (Abello et al., Feigenbaum et al.).

**Decision proposed.** experiment (per-socket replication of the mapped graph, on a rented
server, inside m9-13).
