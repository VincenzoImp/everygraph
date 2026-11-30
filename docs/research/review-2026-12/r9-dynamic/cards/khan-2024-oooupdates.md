---
id: khan-2024-oooupdates
title: "Dynamic Graph Databases with Out-of-order Updates"
authors: Angelos Christos Anadiotis, Muhammad Ghufran Khan, Ioana Manolescu
year: 2024
venue: PVLDB 17(13) 2024, pp. 4799–4812
doi: 10.14778/3704965.3704984
record: crossref:10.14778/3704965.3704984
fulltext: https://www.vldb.org/pvldb/vol17/p4799-khan.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-khan-ooo-updates.pdf sha256:52ffe36cf72255e121b5ed16fa5748afb9d30e569c2adee8b0a0e19174a6678b
code: none checked
read: full
read_parts: [all sections §1–§9, Tables 2–3, Figures 2–13 as text; technical report not read]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [zhu-2020-livegraph, kumar-2019-graphone]
cited_by: []
---
**Problem and contract.** An in-memory dynamic graph database (HAL, "History Adjacency
List") that accepts insertions and deletions arriving out of order relative to their
source ("stream") time, and still answers snapshot queries by stream time.

**How it works.** Each update has a stream time ST (when the source emitted it) and a
database time WT (when it arrived). An update is out of order if it is a deletion
without a received insertion, or if an update with a later ST already arrived (§3).
Insertions and deletions of an edge are paired by a best guess from their stream times;
a late update may "steal" its partner (§3). Per-source history lists keep versions.

**Results, with their conditions.** Dual-socket Xeon E5-2640 v4, 40 threads, 256 GB
(§8.1); graph500 SF 22–26 and three real graphs. Up to 73× higher update throughput and
357× faster analytics than comparable systems (abstract).

**Limits.** In memory; transactional single-update design.

**Takeaways for Everygraph.**
- *Real feeds arrive out of order in event time.* An appended segment may hold events
  older than events of earlier segments. Everygraph's manifest keeps `t_min`/`t_max` per
  run (eg-container § 13), so "as of T" in event time stays correct (filter the runs with
  `t_min ≤ T`), but late data widens the overlap and erodes the "whole runs" shortcut.
  m9-04's design note should measure how many runs a typical feed makes "boundary" runs.
- *Two clocks again*: ST = event time, WT = batch (version) time. An as-of-T result
  depends on both: a later batch can add events before T. Rule to write: a stored
  windowed or as-of result is keyed by the graph identity (version), and may be *carried
  forward* to a later version when every appended run has `t_min > T` (a check on the
  manifest alone). This is a cheap, exact reuse test.
- Retraction pairing (a deletion without its insertion yet) is a real problem for
  retraction runs; if they are ever built, a retraction must name the event it retracts
  (by edge id), not only the pair.

**Safe claims and do-not-claim.** Safe: "Out-of-order arrival in event time is common in
multi-stream feeds and needs explicit handling (Anadiotis et al. 2024, §1, §3)." Do not
quote the 73×/357× without the systems compared.

**Citation leads.** "Catching up with Disorder" (SIGMOD 2025 demo, same group);
bitemporal graph models; stream processing watermarks (Akidau et al., Dataflow model).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 4 data structures, § 5
insertions, § 6 deletions and garbage collection, § 7 queries, § 8.2–§ 8.8 results, § 9)
were read now; the paper is read in full (the technical report [2] was not).
New points: (1) *Both clocks are stored per entry*: every edge entry metadata holds the
write (transaction) time WT and the stream time ST, and a deletion's invalidation record
holds both again (§ 4.2). Snapshot reads filter on WT, while the order of entries
follows ST (§ 7). Direct evidence for R5. (2) *Why the design is hard: deletions name only
the pair.* A deletion of s→d must be paired with "the most likely" insertion of s→d; a
later out-of-order update may "steal" that pairing, and unpaired operations wait in a
staging area (§ 3, § 5.2, § 6, Table 2's ten cases). If a retraction names the edge id it
retracts, as R6 proposes, this ambiguity disappears; R6's "naming the edge id" is thus
not a detail but the rule that keeps retractions deterministic. (3) *Results can depend
on arrival time.* An out-of-order update older than the last garbage-collected version
of its edge is ignored, because it "had already been assumed" (§ 5.2.2, § 6); garbage
collection runs when no running query is older (§ 6.1). The stored state therefore
depends on when updates arrived relative to queries, which Everygraph's contract cannot
accept; batch files with a deterministic order avoid it. (4) *Costs*: per-edge
metadata about 15 GB at the end of the g500-24 update run, and memory keeps growing
because hash-table records are never removed (§ 8.4, Fig. 10); out-of-order insertions
cost up to 20% of insert throughput and 1.3× PageRank time at 90% out-of-order (§ 8.7,
Fig. 13). The out-of-order workloads are synthetic swaps, not a real feed (§ 8.7–8.8).
(5) Setup: 2× E5-2640 v4, 40 threads, 256 GB; GAP kernels through Teseo's LDBC driver
(§ 8.1). Takeaways stand; R6 and R5 gain direct support.

**Decision proposed.** adopt the two rules (carry-forward test by `t_min`; retractions
name events); no format change.
