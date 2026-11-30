---
id: pang-1993-pphj
title: Partially Preemptible Hash Joins
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: SIGMOD 1993, pp. 59–68
doi: 10.1145/170035.170051
record: Semantic Scholar 241cfb755f29a206819739c8e507fde39371584c
fulltext: not obtained (missing.md)
local: none
read: secondary
read_parts: [described in davison-1994-mcrhj §3]
cites: []
cited_by: [pang-1993-sort, zhang-1997-mergesort, davison-1994-mcrhj]
retrieved: 2026-11-30
area: r11-architecture
---
Known only through Davison and Graefe 1994: a hash join that adapts to memory loss by
spilling whole partitions and to memory gain by restoring them, with priority spooling;
restoration gave the largest gain. It is the origin of partition-level residency, whose
time falls in steps (dageville-2002-oracle Fig. 2). Cite only through the secondary
source until the full text is read. **Decision proposed.** monitor.
