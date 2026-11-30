---
id: koohi-2021-locality
title: Locality Analysis of Graph Reordering Algorithms
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: IISWC 2021, pp. 101–112
doi: 10.1109/IISWC53511.2021.00020
record: crossref:10.1109/iiswc53511.2021.00020
fulltext: author copy supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2021-koohi-locality.pdf sha256:7c76eab048eb518b17690cb642b2adf233d606df87ac8f23155bd189c38fb874
code: none read
read: full
read_parts: [§I–X, Tables I–VII, Figs. 1–6]
retrieved: 2026-11-30
area: r2-kernels
cites: [koohi-2021-ihtl]
cited_by: []
---
**Problem and contract.** How three reordering algorithms (SlashBurn, GOrder, Rabbit Order)
change the locality of a pull SpMV (PageRank's inner loop), per degree class. Same
arithmetic; only vertex ids change.

**How it works.** A trace-driven L3 simulator (SimpleScalar, BRRIP/SRRIP) per degree
class; a spatial metric (N2N AID, the mean gap between consecutive in-neighbour ids);
"effective cache size" (the share of L3 that holds randomly read vertex data); real runs
with PAPI counters.

**Results, with their conditions.** 2 × Xeon Gold 6130 (16 cores each, 22 MB L3), no
hyper-threading, 8-byte vertex data, own pull SpMV with edge-balanced partitions and work
stealing (1.2–2.1× faster than GraphGrind, GraphIt and Galois on PageRank, §III-B).
- Table IV, ms per pull SpMV, baseline / SlashBurn / GOrder / Rabbit Order:
  Friendster (65 M, 1.8 B) 771 / 761 / 578 / 667; Twitter MPI (41 M, 1.5 B) 354 / 339 /
  299 / 366; WebCC 438 / 414 / 311 / 297. Web graphs in their own order gain little or
  lose (SlashBurn makes them 1.3–1.7× slower).
- Table II, preprocessing on Friendster: SlashBurn 75 s, GOrder 4,894 s (one thread),
  Rabbit Order 139 s with 108 GB of memory.
- Reordering does not improve the locality of hubs (§VI-D); RO raises thread idle time on
  some graphs (Table IV, UU).
- Table VI: social networks traverse faster in pull (CSC), web graphs in push (CSR).

**Limits.** Their Friendster is NetworkRepository's ordering, which may differ from SNAP's.
One SpMV kernel; time per iteration excludes preprocessing. Two-socket machine.

**Takeaways for Everygraph.** On Friendster, the best reordering buys 1.33× per pull
iteration (GOrder) at 81 minutes of one-thread preprocessing; Rabbit Order buys 1.16×
for 139 s and 108 GB. This is smaller than what blocking gives on the same graph class
(DPB 1.75×, beamer-2017-propagation). It supports T3 and T10 of the synthesis: on social
graphs, change the access pattern (blocking, partition-centric), not the ids.
- Where: P1 expectations; the r5 ordering decision (m1-14).
- Cheapest test: none needed for r2; r5 owns orderings.

**Safe claims and do-not-claim.**
- Safe: "On a 2 × 16-core Skylake, GOrder sped a Friendster pull SpMV from 771 to 578 ms
  after 4,894 s of preprocessing (Koohi Esfahani et al. 2021, Tables II and IV)."
- Do not claim: the factor for SNAP's Friendster order or for our machine.

**Citation leads.** iHTL (carded); Thrifty Label Propagation (Cluster'21, missing);
SlashBurn, GOrder, Rabbit Order (r5).

**Decision proposed.** monitor (supports existing takeaways; no new experiment).
