---
id: yang-2022-ioeorder
title: Practicably Boosting the Processing Performance of BFS-like Algorithms on Semi-External Graph System via I/O-Efficient Graph Ordering
authors: Tsun-Yu Yang, Yuhong Liang, Ming-Chang Yang
year: 2022
venue: FAST 2022
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast22/presentation/yang
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/recent/ioeorder-fast22.pdf sha256:5410d1fc90a5678bbf449dff60552af3229c431343095120cbed92600a2cd5cf
code: not checked
record: S2:392e208a701521d19c5561e1fc62a86667e4adb7
read: partial
read_parts: [§ 2.1 I/O cache and pre-caching, § 2.2 motivation with Fig. 2(b); the earlier review read it in full (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [yang-2024-seraph]
---
**Problem and contract.** BFS-like algorithms on a semi-external system: many small random
reads of edge lists.

**How it works.** A graph ordering (BFDS: breadth first, degree second) plus a **static
cache**: data "pre-loaded and … not evicted during the whole execution" (§ 2.1). The static
cache must be re-filled "whenever the available memory space for static cache changes"
(online pre-processing).

**Results, with their conditions.** Motivation (§ 2.2, Fig. 2(b), uk-2007 under Norder):
with GVS's static cache at 0–40% of the edge data, time keeps falling, but I/O efficiency
reaches 73.1% only at 40%. The earlier review reports BFS 17–22% faster than Norder+GVS
(SATA SSD).

**Limits.** BFS-like kernels; one author group (also Seraph and Grafu): see the
anti-echo-chamber note in queue.md.

**Takeaways for Everygraph.** A static cache is a pure function of the budget and the
graph, so its bytes are reproducible: the right kind of residency for a deterministic
engine (synthesis § 2.2, lesson 1). For frontier kernels, which records to keep matters
(degree bins); for whole scans it does not. Where: #46, m7-03.

**Safe claims and do-not-claim.**
- Safe: static caches pre-load edge data that stays for the whole run; the paper measures
  the I/O efficiency of one such cache against its size.
- Do not claim: that a static cache beats LRU in general.

**Citation leads.** GVS / Lee et al. (the static cache cited as [28]); Basc/Norder (ATC'19).

**Decision proposed.** experiment, inside E-R2 (choice of resident records for BFS).
