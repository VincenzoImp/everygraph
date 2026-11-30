---
id: grimes-2026-qpid
title: "Brief Announcement: QPID: A Scalable, Strict Concurrent Priority Queue"
authors: Olivia Grimes, Matthew Rodriguez, Ahmed Hassan, Michael Spear, Roberto Palmieri
year: 2026
venue: SPAA 2026 (brief announcement), 474–477
doi: 10.1145/3816782.3819208
record: crossref:10.1145/3816782.3819208
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2026-grimes-qpid.pdf sha256:936eb9b49fcd4911bf192c8528cf3a18067beb7d5e9788af8b80fb8b87420344
read: full
read_parts: [§1–5, Figs. 1–2]
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2024-mbq, postnikova-2022-smq, rihani-2015-multiqueues]
cited_by: []
---
**Problem and contract.** A strict (linearizable extract-min) concurrent priority queue
for workloads with few distinct priorities and mostly low-priority inserts.

**How it works.** A skip list of distinct priorities plus a hash table from priority to
a multi-bag of job chunks, all under a software transactional memory. Inserts and
extract-min usually touch only the bag (constant expected time).

**Results, with their conditions.** 2 × Xeon Platinum 8160 (96 hardware threads),
LiveJournal only, BFS and PageRank with delta relaxation, MBQ's code base. BFS: over 35×
faster than the Lindén–Jonsson strict queue, close to the relaxed MBQ and SMQ. PageRank:
only QPID and MBQ finished in reasonable time.

**Limits.** Brief announcement; one graph; results as plots only.

**Takeaways for Everygraph.** None. Our kernels are bulk-synchronous with deterministic
buckets; a concurrent scheduler queue of any kind makes the schedule, and with it
float results and tie-breaks, depend on timing. Strictness of the queue does not fix
that.

**Safe claims and do-not-claim.** Do not cite for deterministic scheduling.

**Citation leads.** PIPQ (DISC'25); the full version.

**Decision proposed.** reject (scheduler model we do not use).
