---
id: dindoost-2026-wcc
title: Well-Connected Community Detection at Extreme Scale: Shared- and Distributed-Memory Parallel Algorithms
authors: Mohammad Dindoost, Oliver Alvarado Rodriguez, Asif Uddin, Bartosz Bryg, Haotian Yi, Minhyuk Park, George Chacko, Tandy Warnow, David A. Bader
year: 2026
venue: Applied Network Science (2026)
doi: not recorded (article in press; open access)
fulltext: https://davidbader.net/publication/2026-drubypcwb/2026-drubypcwb.pdf (author copy, "Article in Press")
local: /home/tux/graphlab/papers/r3-communities/2026-dindoost-wcc-extreme.pdf sha256:d55ab9af78df2baf89abd61d75d6e8603d1ddc8751c3271fd3e40ef72f46f982
code: https://github.com/Bears-R-Us/arkouda-njit (Arachne; not read)
read: full
read_parts: [whole article in press: §1–§7, Algorithms 1–5, Tables 1–9, Fig. 1]
retrieved: 2026-11-30
record: none (no DOI; author page)
cites: [park-2024-wellconnected]
cited_by: []
area: r3-communities
---
Parallel WCC and CM (well-connectedness post-processing by recursive min-cut bisection),
shared and distributed memory, on graphs up to about 2 B edges (Open-Alex). Leiden-CPM
inside CM. **Takeaway.** The well-connectedness check scales; the metric belongs in the
quality protocol (park-2024-wellconnected). **Do not claim** numbers: not read past the
abstract. 
**Safe claims and do-not-claim.** See the body.

**Citation leads.** CM++ (JOSS 2024); arXiv 2509.02590 (shared-memory WCC/CM).

**Decision proposed.** monitor.

**Full read (round 2, 2026-11-30).** Whole article in press read (§1–§7, Algorithms 1–5, Tables 1–9). It prices the
well-connectedness check (E6). On 128 cores of a dual EPYC 7713, Chapel shared memory,
WCC on Leiden-CPM clusterings takes 78–109 s on LiveJournal, 72–85 s on Orkut and
1,130–1,963 s on Open-Alex (2.1 G edges); the original C++ pipeline needed more than
250 GB and failed on every billion-edge graph. The minimum cut (VieCut) is the dominant
per-cluster cost, is sequential per cluster, has a **non-deterministic early exit**
(8% run-to-run time spread) and **memory leaks and data races** that crash it on
Open-Alex, Open-Citations and Wikipedia-Links. Clusterings were CPM at 0.001 and 0.01
(many small clusters); modularity clusterings have fewer, larger clusters, so the cost
per cluster rises (park-2024 Fig. 1) [I]. The load lesson: sort clusters by n + m and
deal them round-robin; LPT by any weight left one worker idle. For our protocol: run E6
on all communities of lj and orkut (minutes), and on a sample on Friendster; a min-cut
code with a determinism guarantee would be needed before it becomes a product feature.
