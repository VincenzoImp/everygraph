---
id: johnson-1994-2q
title: "2Q: A Low Overhead High Performance Buffer Management Replacement Algorithm"
authors: Theodore Johnson, Dennis Shasha
year: 1994
venue: VLDB 1994, pp. 439–450
doi: none
record: Semantic Scholar 5fa357b43c8351a5d8e7124429e538ad7d687abc
fulltext: https://www.vldb.org/conf/1994/P439.PDF
local: /home/tux/graphlab/papers/r11-architecture/1994-johnson-2q.pdf sha256:98fa2c32a6ea1b1eb63522bf69a7ec2c63b6c863f1279e262ea2a765e4b329a7
read: partial
read_parts: ["Mixed Zipf/Scans" experiment, text of Figs. 3–4]
retrieved: 2026-11-30
area: r11-architecture
cites: [oneil-1993-lruk]
cited_by: [megiddo-2003-arc]
---
Read by a helper agent of this area. **Problem and result.** A FIFO admission queue and a
ghost list keep one-time scan pages out of the main LRU. With a third of the references
from scans (50,000 pages; Zipf 0.5 with 10,000 slots or 0.86 with 5,000), 2Q kept about
70% of its scan-free hit rate and LRU about 60%. **For us.** A cyclic reuse distance
longer than the ghost list plus the cache never promotes a page (inference): no help for
repeated full passes. **Safe claims.** The numbers above; no cyclic-scan benefit.
**Decision proposed.** reject.
