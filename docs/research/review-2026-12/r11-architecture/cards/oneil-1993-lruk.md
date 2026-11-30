---
id: oneil-1993-lruk
title: The LRU-K Page Replacement Algorithm for Database Disk Buffering
authors: Elizabeth J. O'Neil, Patrick E. O'Neil, Gerhard Weikum
year: 1993
venue: SIGMOD 1993, pp. 297–306
doi: 10.1145/170035.170081
record: Crossref 10.1145/170035.170081
fulltext: read by a helper from a university course-site copy; deleted (licence unclear); ACM copy in missing.md
local: none
read: partial
read_parts: [§1, Examples 1.1–1.2, the DBMIN discussion]
retrieved: 2026-11-30
area: r11-architecture
cites: [chou-1985-dbmin, sacco-1982-hotset]
cited_by: [johnson-1994-2q, megiddo-2003-arc]
---
**Problem and contract.** LRU lets one-time scans flush hot pages; LRU-K ranks pages by
their K-th most recent reference, so scan pages go first.

**Limits for us.** Its scan resistance protects a hot set from a one-time scan. In a
cyclic scan longer than the cache, every page is evicted before its second reference, so
LRU-K behaves as LRU: no hits (the helper's inference).

**Takeaways for Everygraph.** It does not address our case, where the scanned file is the
working set. Relevant only if a cache ever holds hot lists beside a scan.

**Safe claims and do-not-claim.** Safe: "LRU-K resists one-time scans." Do not claim it
helps cyclic scans larger than the cache.

**Decision proposed.** reject for this problem.
