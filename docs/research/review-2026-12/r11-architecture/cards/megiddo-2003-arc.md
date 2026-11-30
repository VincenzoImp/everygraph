---
id: megiddo-2003-arc
title: "ARC: A Self-Tuning, Low Overhead Replacement Cache"
authors: Nimrod Megiddo, Dharmendra S. Modha
year: 2003
venue: USENIX FAST 2003, pp. 115–130
doi: none (related: IEEE Computer 2004, 10.1109/MC.2004.1297303)
record: Crossref 10.1109/mc.2004.1297303 (Computer version)
fulltext: https://www.usenix.org/legacy/events/fast03/tech/full_papers/megiddo/megiddo.pdf
local: /home/tux/graphlab/papers/r11-architecture/2003-megiddo-arc.pdf sha256:e3c6ca6287121136051f159a34a18aa4cb01f4209326f789e1eae143b8862c33
read: partial
read_parts: [abstract, §III-D scan resistance, Table VIII]
retrieved: 2026-11-30
area: r11-architecture
cites: [oneil-1993-lruk, johnson-1994-2q]
cited_by: []
---
Read by a helper agent of this area. **Result.** Table VIII, SPC1-like trace (long
sequential scans mixed with random requests), 4 GiB cache: LRU 9.19% hits, ARC 20.00%,
the best offline fixed policy 20.11%. **For us.** Scan resistance for one-time scans;
a cyclic file longer than twice the cache gains nothing (inference). ZFS's ARC will not
make repeated passes cheaper. **Decision proposed.** reject.
