---
id: beamer-2015-gail
title: "GAIL: The Graph Algorithm Iron Law"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IA^3 2015 (5th Workshop on Irregular Applications: Architectures and Algorithms), pp. 1–4
doi: 10.1145/2833179.2833187
record: Crossref 10.1145/2833179.2833187
fulltext: http://www.scottbeamer.net/pubs/beamer-iaaa2015.pdf (author's copy, accepted version)
local: /home/tux/graphlab/papers/found/10_1145_2833179_2833187.pdf sha256:abc1bda7b95907f620f9edd3d7219a2564b04861f63774e14ee6e8fffdcf6a9c
read: full
read_parts: [§1–§5, Table 2, Fig. 1, FAQ]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [beamer-2016-thesis]
---
Obtained by the owner's download pass (found.tsv). Was in missing.md (low priority).

**Problem and contract.** A way to explain graph kernel time, not to predict it.

**How it works.** time/kernel = edges/kernel × memory requests/edge × seconds/memory
request (§2). Count traversed edges, not vertices; count prefetches as requests; the last
term is inverse bandwidth, not latency. "The memory bottleneck is due to memory latency
much more often than it is due to memory bandwidth", because a modest hit rate leaves too
few misses in flight (§2).

**Results, with their conditions.** GAP BFS on kron (128 M vertices), 16 cores, 2-socket
Ivy Bridge (Table 2): the bitmap version is 1.75× faster with the same edges and fewer
requests per edge (0.243 against 0.780); direction-optimizing traverses 23× fewer edges
but is only 5.3× faster, because requests per edge rise to 1.140. Strong scaling (Fig. 1):
road slows down past one socket as requests per edge rise.

**Limits.** Explanatory; needs hardware counters; four pages, three graphs, one kernel.
The FAQ says that for semi-external implementations "counting blocks read from storage
could be more useful" as the middle term.

**Takeaways for Everygraph.**
- `cost.rs` charges time per entry as one constant from orkut. GAIL shows the middle term
  (requests per edge) changes with locality, so a constant per entry is the wrong shape
  across graphs. This is the cause offered for the 6.3× miss on Friendster (state larger
  than the last-level cache; synthesis § 2.3).
- For the streamed regime the middle term becomes bytes read per entry, which the planner
  already knows exactly. So the model has two well-measured terms (work, bytes) and one
  rate to calibrate per machine and state size (E3).
- Where: `planner/cost.rs`. Cost: a recalibration, not new code. Test: E3.

**Safe claims and do-not-claim.** Safe: "GAIL factors time into work, memory requests per
edge and time per request." Do not claim GAIL predicts time, or that it gives our
constants.

**Citation leads.** "Locality exists in graph processing" (IISWC 2015; covered by the
thesis Ch. 5); GAP benchmark suite.

**Decision proposed.** adopt as the shape of the recalibrated time model (with E3).
