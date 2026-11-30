---
id: shun-2015-ligraplus
title: Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: DCC 2015
doi: 10.1109/DCC.2015.8
record: openalex:W1543897857
local: /home/tux/graphlab/papers/kernels/2015-shun-ligraplus.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
code: ligra @ 8763202 (byte.h, byteRLE.h, nibble.h, byte-pd.h) (MIT)
read: full
read_parts: [all; Figs. 5–7 bar values illegible] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Gap codecs: byte, nibble, byte-RLE; "-pd" variants with restart points every T = 1000 entries for parallel decode of long lists.

**Results, with their conditions.** com-Orkut (Table 1): Ligra 950 MB, byte 440, RLE 466, nibble 421 (about 15 bits per edge). On average 8–14% faster than raw at 40 cores with hyper-threading; up to 13% slower on one thread.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our container spec says no list is ever split (eg-adjacency.md:213). Restart points would allow parallel decode of hub lists at one offset per T entries. Test first: the share of serial hub decode in top-down BFS on twitter-sym (shared with r5).

**Safe claims and do-not-claim.** Do not claim compression is faster in general: BYO (2024) measured it slower on a 64-core machine.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment, narrow (restart points only); the rest is decided by ADR 0004.
