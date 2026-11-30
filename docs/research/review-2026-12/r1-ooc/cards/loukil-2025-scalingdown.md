---
id: loukil-2025-scalingdown
title: "Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment"
authors: Mariem Loukil, Lilia Sfaxi, Riadh Robbana
year: 2025
venue: Computing 107, art. 152 (Springer)
doi: 10.1007/s00607-025-01510-2
fulltext: https://link.springer.com/content/pdf/10.1007/s00607-025-01510-2.pdf (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/scaling-down-2025.pdf sha256:b0179e7448edd85505460f0e03d3845f981d47ddbbed7e3b4594e97f94047a09
code: https://github.com/mariemloukill/Graph-Benchmark (not checked); data 10.5281/zenodo.14921891
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 25 pages: §§ 1–7, Tables 1–8, Figs. 1–3]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
---
**Problem and contract.** An independent benchmark of GraphChi, Ligra, X-Stream, MMap,
GridGraph and GPOP on one consumer machine.

**How it works.** 6 cores / 12 threads, 16 GB, **one HDD**; five graphs up to twitter-2010
(larger than memory); PageRank (10 iterations), CC, triangle counting; 5 runs; default
settings of each framework; time by `time`, CPU and memory by system-wide `sar` (§ 4).

**Results, with their conditions.** twitter-2010 PR10: GraphChi 365.57 s, MMap 39.47 s,
GridGraph 1017.77 s (Table 5, read with the paper's caveats). Converting twitter-2010 to
binary CSR or Ligra's adjacency format failed for lack of memory (§ 5.1). Ligra and X-Stream
never exceeded about 8.4% CPU (Table 7), i.e. ran single-threaded.

**Limits.** Methodological: Ligra at about 8% CPU on 12 threads points to a build without its
parallel runtime; X-Stream ran only the smallest graph; memory is measured system-wide, page
cache included; default configurations only; an HDD. The numbers say more about setup than
about the designs.

**Takeaways for Everygraph.**
- Anti-echo-chamber check: an outside group could not reproduce the frameworks' claimed
  behaviour on a small machine, mostly from build and setup problems. Our harness's rule
  "check what a reference tool actually ran" (CLAUDE.md § 3) applies to any baseline we use.
- Preprocessing that needs the whole graph in memory fails exactly where out-of-core
  processing is needed; ingest must be out of core too (r6/r10, not this area).

**Safe claims and do-not-claim.**
- Safe: on their 16 GB HDD machine, CSR conversion of twitter-2010 failed for lack of memory,
  and GraphChi completed every workload.
- Do not claim: any framework ranking from this paper; its Ligra and X-Stream runs were not
  configured for parallelism.

**Citation leads.** GPOP; Graphalytics; GAP; GBBS.

**Decision proposed.** context only (anti-echo-chamber check); no change.
