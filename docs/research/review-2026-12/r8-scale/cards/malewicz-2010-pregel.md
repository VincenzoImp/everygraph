---
id: malewicz-2010-pregel
title: "Pregel: a system for large-scale graph processing"
authors: Grzegorz Malewicz, Matthew H. Austern, Aart J. C. Bik, James C. Dehnert, Ilan Horn, Naty Leiser, Grzegorz Czajkowski
year: 2010
venue: SIGMOD 2010, pp. 135–146
doi: 10.1145/1807167.1807184
record: crossref:10.1145/1807167.1807184
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r8-scale/2010-malewicz-pregel.pdf sha256:fecb9886958d217ef5130026014aa7a58050415dead62572e0aab7940a779f0e
read: full
read_parts: [§1–§8, Figs. 1–9]
retrieved: 2026-11-30
area: r8-scale
cites: [daly-2006-checkpoint]
cited_by: [schelter-2013-optimistic, shen-2014-recovery]
---
**Problem and contract.** A vertex-centric BSP model for graphs on thousands of
machines: in superstep S each active vertex reads messages from S−1, changes its value,
its out-edges or the topology, and sends messages for S+1; the job ends when all vertices
have voted to halt and no message is in flight (§2–§3).

**How it works.** Hash partitions of vertices with their out-edges; one master, many
workers; two copies of the message queues and active flags (current and next superstep);
combiners and aggregators (commutative and associative only); topology mutations applied
at the next superstep in a fixed order (removals, then additions; edges before vertices
for removal) with user handlers for remaining conflicts (§3.4, §4).
*Fault tolerance (§4.2):* at the start of a superstep the master tells workers to save
vertex values, edge values and incoming messages; the master saves aggregators. On a
failure, all workers reload the latest checkpoint and repeat the lost supersteps. The
interval comes from a mean-time-to-failure model — the paper cites Daly 2006.
*Confined recovery* (then under development): workers also log outgoing messages, so only
lost partitions recompute; it requires a deterministic algorithm, and randomized ones are
made deterministic by seeding the generator from the superstep and the partition.

**Results, with their conditions.** 300 multicore PCs, 800 worker tasks, SSSP with unit
weights; checkpointing *disabled* in all experiments (§6). 1 B-vertex binary tree: 174 s
at 50 workers, 17.3 s at 800 (Fig. 7); log-normal graphs up to 1 B vertices and 127 B
edges in a little over 10 minutes (Fig. 9). No checkpoint cost is reported.

**Limits.** No measurement of checkpoint or recovery cost; whole state in RAM (§8).

**Takeaways for Everygraph.**
- *The checkpoint unit is the superstep boundary, with the state and the in-flight
  messages.* For a single process this is "per-node state at an iteration boundary",
  which synthesis § 6 already proposes; Pregel adds that buffered messages (or, for us,
  partial accumulators) belong to the snapshot if a boundary is not clean.
- *Replay of a partition is safe only for deterministic algorithms*, and randomness is
  made deterministic by seeding from (superstep, partition). This is D14's rule (seeded,
  deterministic kernels) arrived at for recovery. Where: m9-18 note ("a resumed phase
  reproduces the same bits because seeds are functions of the iteration and the
  partition, not of time or thread"). Cost: text. Test: kill and resume a seeded
  kernel; compare bits.
- No cost number to import: their experiments switched checkpoints off.

**Safe claims and do-not-claim.** Safe: "Pregel checkpoints at superstep boundaries and
chooses the interval from a mean-time-to-failure model (§4.2)." Do not quote a Pregel
checkpoint overhead: none was measured.

**Citation leads.** Daly 2006 (carded); Schelter et al. 2013 and Shen et al. 2014
(carded, both build on this scheme); Zorro (frontier).

**Decision proposed.** adopt the seeding rule as text in m9-18; nothing else.
