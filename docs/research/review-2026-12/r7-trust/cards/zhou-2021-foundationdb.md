---
id: zhou-2021-foundationdb
title: "FoundationDB: A Distributed Unbundled Transactional Key Value Store"
authors: Jingyu Zhou, Meng Xu, Alexander Shraer, Bala Namasivayam, Alex Miller, Evan Tschannen, Steve Atherton, Andrew J. Beamon, Rusty Sears, John Leach, Dave Rosenthal, Xin Dong, Will Wilson, Ben Collins, David Scherer, Alec Grieser, Young Liu, Alvin Moore, Bhaskar Muppana, Xiaoge Su, Vishesh Yadav
year: 2021
venue: SIGMOD 2021, 2653-2666
doi: 10.1145/3448016.3457559
record: crossref:10.1145/3448016.3457559
fulltext: local copy in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2021-zhou-foundationdb.pdf sha256:ce786e9965dbc04f3e5ae1d57d6a895ee2dafb1b89f8f9c82355502895562b26
read: partial
read_parts: [§1 contributions, §4 (simulation testing, Fig. 6), §6.2 (lessons on simulation)]
retrieved: 2026-11-30
area: r7-trust
cites: [groce-2012-swarm]
cited_by: []
---
**Problem and contract.** Test a distributed transactional store whose bugs can silently
corrupt data. Approach: run the real database code, single-threaded, inside a deterministic
discrete-event simulator with injected faults; any failure replays exactly from its seed (§4).

**How it works (§4).** All nondeterminism - network, disk, time, random numbers - sits behind
interfaces; production uses a thin shim to system calls. Code is written in Flow (actors over
C++); multithreading is avoided (one process per core). Workloads with built-in invariant
checks are the oracles; recoverability is checked by restoring the simulated hardware and
waiting for recovery. Faults: machine/rack/datacenter failures, network partitions, latency,
corruption of unsynced writes on reboot. "Buggification": code-level hooks that return
rare-but-legal behaviour (spurious errors, delays, odd tuning values). Swarm testing
(groce-2012-swarm) picks per run the cluster size, workloads, fault parameters, tuning values
and the subset of enabled buggify points. `TEST(cond)` macros count how many runs reached a
condition, to find untested states.

**Results, with their conditions.** Field evidence only (§6.2): CloudKit ran FDB for more
than 0.5 M disk-years without a data-corruption event; replica checks never found an
inconsistency; the team rewrote subsystems it would not have dared to otherwise. No controlled
comparison, no bug counts.

**Limits.** Authors: cannot find performance issues; cannot test third-party code or code not
written in Flow; OS and file-system contracts weaker than believed caused bugs (§4). Mine: the
0.5 M disk-years figure mixes test quality with design and operations; it is not evidence that
simulation found the bugs.

**Takeaways for Everygraph.**
1. *We have the seams already.* `ByteSource`/`ByteSink` and the memory accountant are FDB's
   "abstracted nondeterminism"; `everygraph_io::faults` (`Faulty`, k-th op fails, two
   after-failed-sync behaviours) is a narrow simulator. Level for I/O.
2. *Buggify inside the engine.* Missing: rare-but-legal behaviour inside our code under a test
   cfg - a spill forced at the smallest buffer, `try_reserve` failing at the k-th call, a chunk
   size of 1, a read pool returning short reads, the planner choosing the out-of-core regime
   on tiny graphs. Each hook is a one-line `if buggify!(site)`; a seeded run enables a random
   subset (swarm). Where: `everygraph-core` (macro), sites in io, ingest, kernels' planner.
   Cost: ~50 lines + sites; zero in release builds. Cheapest test: three sites, run the oracle
   CI corpus with random subsets; count new failures.
3. *`TEST(cond)` counters* are cheap and answer Goldstein's adequacy gap (goldstein-2024-pbt):
   count how many oracle runs hit "chunk boundary inside a hub", "spill happened",
   "budget refusal". Add to the oracle report.
4. *Not a model for kernels' threads.* FDB avoids multithreading; our kernels use threads.
   Determinism (ADR 0014) gives equal results, not a replayable schedule; races still need
   Miri/TSan/loom, not simulation.

**Safe claims and do-not-claim.** Safe: "FDB tests its real code in a deterministic simulator
with fault injection, buggification and swarm-chosen configurations". Do not cite the 0.5 M
disk-years as a measured effect of simulation testing.

**Citation leads.** FDB's open swarm framework [7]; Will Wilson's talks on deterministic
simulation (no paper); TigerBeetle's VOPR and Antithesis (industry, no peer-reviewed paper -
verify before citing); Jepsen analyses.

**Decision proposed.** experiment (buggify hooks + TEST counters at 3-5 sites); keep thread
races out of scope of this method.
