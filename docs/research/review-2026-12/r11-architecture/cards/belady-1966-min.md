---
id: belady-1966-min
title: A Study of Replacement Algorithms for a Virtual-Storage Computer
authors: L. A. Belady
year: 1966
venue: IBM Systems Journal 5(2):78–101
doi: 10.1147/sj.52.0078
record: Crossref 10.1147/sj.52.0078
fulltext: read by a helper from a university course-site copy; the copy was deleted because its licence is unclear (missing.md)
local: none
read: partial
read_parts: [MIN algorithm, efficiency definition]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [switakowski-2012-pbm]
---
**Problem and contract.** MIN: an offline replacement policy that minimizes misses given
the whole future reference string; efficiency = MIN misses / a policy's misses.

**Takeaways for Everygraph.** A pass over the adjacency in node order is fully known in
advance, so the optimal policy is computable. The helper's simulation (100 pages with 40
cached, 1,000 with 400; 4 and 11 passes) gave the same hits per pass after the first for
MIN, MRU, a pinned set and LRU with alternating direction (the cache size, when misses
bypass the cache), and 0 for forward LRU. That is our derivation, not Belady's text; the
script was not kept. Arithmetic check: for a pinned set of C bytes out of D, a pass reads
D − C; MRU on a cyclic string keeps C − 1 or C pages for the same reason.

**Safe claims and do-not-claim.** Safe: "MIN is optimal for misses given the future." Do
not claim that Belady states the cyclic-scan result.

**Citation leads.** Mattson, Gecsei, Slutz, Traiger 1970 (stack algorithms, doi
10.1147/sj.92.0078, not fetched).

**Decision proposed.** adopt as the bound the cost model and its tests use.
