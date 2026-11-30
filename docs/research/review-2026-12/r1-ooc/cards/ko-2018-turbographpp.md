---
id: ko-2018-turbographpp
title: "TurboGraph++: A Scalable and Fast Graph Analytics System"
authors: Seongyun Ko, Wook-Shin Han
year: 2018
venue: SIGMOD 2018
doi: 10.1145/3183713.3196915
fulltext: https://dl.acm.org/doi/pdf/10.1145/3183713.3196915 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/ko-2018-turbographpp.pdf sha256:f4b10293947bc3e27d6323ce375d60e2c6fc06b0e7b800fb23d791b1a0bf26a4
code: not checked
record: S2:56241bcabdcc8094ec7f6cc5a919fafd98e2c900 (DBLP conf/sigmod/KoH18)
read: full
read_parts: [all 16 pages: §§ 1–7 and the appendix text, Algorithms 1–4, Tables 1–2, Figs. 1–14 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [papon-2024-cave, chen-2025-acgraph]
---
**Problem and contract.** Distributed external-memory graph analytics (25 machines) that never
runs out of memory, including **k-hop neighbourhood queries** (triangle counting, local
clustering coefficient) under a fixed memory budget.

**How it works.** Nested windowed streaming: for k-hop queries, k nested pairs of vertex
and adjacency streams, each cut into windows that fit the budget; "mark-and-backward-
traversal" loads each next level by two sequential scans (§ 2). Balanced buffer-aware
partitioning (BBP): degree-sorted round robin across machines, then q × pq edge chunks,
**q computed from the memory budget** (§ 3). Before each query it computes the minimum q
for the query's memory need (a theorem in § 4.2 with the total budget, vertex attribute
bytes, the "vertices of interest" ratio and the page size) and **repartitions if the
current q is too small** (Algorithm 1). Memory policy: fixed budgets for vertex windows,
gather buffers and vertices of interest; **all remaining memory to the adjacency-list
windows** (§ 5). Updates that do not fit the gather buffer spill to disk by partition.
Three-level overlap of CPU, disk and network.

**Results, with their conditions.** 25 machines with 32 GB each, PCIe SSD (1.5 GB/s) or HDD
(300 MB/s). Against Chaos and HybridGraph 163.9× and 44.6× faster on average; against
Pregel+ and GraphX 20.1× and 102.7×; in-memory systems fail by out-of-memory on the large
graphs (§ 6). The OS page cache's policy "is not useful for graph access patterns" for the
external baselines.

**Limits.** A cluster system; the single-machine case is not evaluated separately.
Comparisons include weak baselines (GraphX, Chaos).

**Takeaways for Everygraph.**
- The same planner contract as ours (DESIGN § 2, #45): compute the query's minimum memory
  from the budget before work, change the layout parameter instead of failing, give the
  rest of the budget to the largest reusable buffer. Independent support for "refuse or
  adapt before work" and for a plan-time split (synthesis § 3).
- Nested windowed streaming is the known way to run triangle counting and LCC under a fixed
  memory budget: relevant to Graphalytics LCC out of core (#114, r2).

**Safe claims and do-not-claim.**
- Safe: TurboGraph++ derives the minimum partition count from the memory budget before each
  query and gives the remaining memory to adjacency windows.
- Do not claim: single-machine numbers; it reports cluster runs.

**Citation leads.** TurboGraph (KDD'13; not obtained, missing.md); Chaos; HybridGraph; PTE
(triangle counting); TurboFlux.

**Decision proposed.** evidence for § 3 (plan-time split, refuse-or-adapt); route nested
windowed streaming to #114 and r2 (LCC).
