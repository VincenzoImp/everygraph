---
id: lang-2007-grouping
title: Increasing Buffer-Locality for Multiple Relational Table Scans through Grouping and Throttling
authors: Christian A. Lang, Bishwaranjan Bhattacharjee, Tim Malkemus, Sriram Padmanabhan, Kwai Wong
year: 2007
venue: ICDE 2007, pp. 1136–1145
doi: 10.1109/ICDE.2007.368972
record: Crossref 10.1109/icde.2007.368972
fulltext: owner download from IEEE Xplore under the university licence (2026-11-30); the text is OCR with errors in places
local: /home/tux/graphlab/papers/r11-architecture/2007-lang-grouping.pdf sha256:2986a4fd73096f570a4e53942505d983587e8b7e4cf739cbc05ab3477e20c5f6 (licensed copy: keep local, do not redistribute)
read: full
read_parts: [§1–§7, Figs. 1–11, pseudocode of the scan, regroup and throttle procedures]
retrieved: 2026-11-30
area: r11-architecture
cites: [zukowski-2007-cscans, sacco-1982-hotset, chou-1985-dbmin]
cited_by: [switakowski-2012-pbm]
---
**Problem and contract.** Many concurrent table scans over the same large table, with a
shared buffer of about 5% of the table (§3.1). Make the scans share pages without a new
buffer manager: the buffer stays a "black box" with page priorities.

**How it works.**
- *Wrapping scans* (§3.2): a scan may start in the middle of the table, run to the end,
  wrap and stop at its start. Four calls into a "scan group management module": start
  scan (choose the start page), update location (about every 100 pages), get page
  priority (about every 500 pages), end scan.
- *Groups* (§3.3, §4): scans close together form a group; the leader reads pages in and
  releases them with high priority, the trailer releases them with low priority, so the
  pages between leader and trailer stay cached. The sum of the groups' spans must fit the
  buffer. When a scan cannot join a group, groups grow; if that fails, a regroup sorts
  scans by location and pairs them by increasing distance until the buffer is used up,
  O(n log n). Priority used: 10 for all scans but the trailer, 1 for the trailer, which
  "gave the most consistent results".
- *Throttling* (§5): when a leader is further than the allowed group size ahead of the
  median of its group, it waits for the others to catch up (time = distance / group
  speed). A scan is never throttled for more than 10% of its expected isolated time.
  The authors say the right rule weighs the delay against the extra reads, and that their
  10% rule is a simple heuristic.

**Results, with their conditions.** DB2 UDB V8 prototype, TPC-H 100 GB.
- Atomic test (4 machines, 16 logical nodes): five Q1/Q6 scans submitted 30 s apart; I/O
  wait falls from about 15% to about 5% (Fig. 5); the scans form three groups by speed
  (Figs. 6–7).
- Five-stream throughput run (4-way SMP, HP-UX): elapsed time −24%, disk reads −33% on
  average, seeks −36%, scan-buffer hit ratio 61% against 35% (Figs. 8–11).
- No numbers on a single scan, on CPU-bound runs or on the cost of throttling.

**Limits.** Many concurrent scans of one table; a shared buffer much smaller than the
table; disks where seeks matter. The 10% throttle cap and the priority values are tuned
by hand.

**Takeaways for Everygraph.**
- One Everygraph run is one scan per pass, so grouping does not apply today. It applies
  only if two kernels (or two sessions) ever share one adjacency stream (scan sharing,
  QUESTIONS.md "The engine"); then the design to copy is this one, because it needs only
  a start offset, a location report and a release priority from the reader.
- A detail that fits T3: in a cyclic scan over a buffer smaller than the data, the
  trailer's pages are the ones to drop first. This is the same "keep a fixed part, drop
  what was just read" rule that makes a resident prefix optimal for one cyclic scan
  (`belady-1966-min`, `chou-1985-dbmin`), seen from many scans.
- Throttling trades one scan's speed for fewer reads. A deterministic engine can use the
  same idea without changing bits (a pause changes timing, not order), but only with a
  cost rule; the paper does not give one.

**Safe claims and do-not-claim.** Safe: "In a DB2 prototype, grouping and throttling
concurrent scans cut elapsed time 24% and disk reads 33% on a five-stream TPC-H 100 GB
run (Lang et al. 2007, Figs. 8–11)." Do not claim gains for a single scan or for SSDs:
not measured.

**Citation leads.** QPipe (Harizopoulos 2005); Cooperative Scans (`zukowski-2007-cscans`);
Red Brick and Teradata scan synchronization (vendor material); DB2 index-scan sharing
(Lang et al., VLDB 2007, read in part).

**Decision proposed.** defer (only if scan sharing is ever built).
