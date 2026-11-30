---
id: khaouid-2015-kcore-pc
title: K-Core Decomposition of Large Networks on a Single PC
authors: Wissam Khaouid, Marina Barsky, Venkatesh Srinivasan, Alex Thomo
year: 2015
venue: PVLDB 9(1)
doi: 10.14778/2850469.2850471
record: crossref:10.14778/2850469.2850471
fulltext: https://www.vldb.org/pvldb/vol9/p13-khaouid.pdf
local: /home/tux/graphlab/papers/r2-kernels/2015-khaouid-kcore-pc.pdf sha256:e147e57c593dc8407395004ef307a7b16418097a349947f9c9eaf5eccf83d199
read: full
read_parts: [§1–7, Alg. 1–7, Tables 1–3, Figs. 2–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [montresor-2013-distkcore]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Montresor's iteration on GraphChi and on WebGraph (in-RAM vertex array, compressed graph through mmap with forward skips, in-place updates); BZ on WebGraph.

**Results, with their conditions.** i7 2.2 GHz, 8 GB, HDD. Passes (Table 1): LJ 53, uk-2005 250, twitter-2010 63, BerkStan 243, roadNet-TX 122; under 1% of vertices updated after about 20 passes (Fig. 3). EMcore on TW 25,447 s at 6 GB, crash at 4 GB.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Independent pass counts close to SemiCore's (TW 63 vs 62). Test: our streamed h-index pass count on twitter within ±20% of 63 with in-place id-order updates.

**Safe claims and do-not-claim.** Do not quote the WebGraph Montresor times (figure only).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as corroborating evidence for m3-03.
