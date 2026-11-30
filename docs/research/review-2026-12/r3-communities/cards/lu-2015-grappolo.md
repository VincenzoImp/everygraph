---
id: lu-2015-grappolo
title: Parallel heuristics for scalable community detection (Grappolo)
authors: Hao Lu, Mahantesh Halappanavar, Ananth Kalyanaraman
year: 2015
venue: Parallel Computing 47
doi: 10.1016/j.parco.2015.03.003
arxiv: 1410.1237
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2015-lu-grappolo.pdf sha256:e6bf688c04e6e56561d1b43e520ec17e70a6adf3a0b3c46243e329369b423adb
code: none read here
read: secondary
read_parts: [results read by the first review; § 5.4 re-read by the second review (sota-2026-11-26/communities.md § 1)]
retrieved: 2026-11-30
record: openalex W2558632230
cites: []
cited_by: [sahu-2024-gveleiden]
area: r3-communities
---
Parallel Louvain with vertex following, colouring (conflict-free moves by colour class) and minimum-label tie rules. Without colouring, fully synchronous rounds plus the minimum-label rule are stable 'regardless of the number of cores' (§ 5.4). Colour classes give soc-LiveJournal 0.7514 vs 0.7268 for serial Louvain (8 threads).
**Takeaway.** Colouring removes adjacent conflicts, which block-granular sub-rounds create; but colour classes scatter in storage, so a colour-class sub-round has the I/O shape of today's sub-rounds. Prefer swap prevention or the afterburner for conflicts (synthesis § 2). **Safe claims:** 'synchronous Louvain with a min-label rule is thread-count independent (Grappolo § 5.4)'. 
**Citation leads.** Halappanavar et al. 2017 (Grappolo on Intel/ARM); Vite (ghosh 2018).

**Decision proposed.** reject colouring for the out-of-core path.
