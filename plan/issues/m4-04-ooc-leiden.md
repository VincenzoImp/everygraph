---
title: Leiden beyond RAM, deterministic, with the in-RAM bits
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:high, size:L, lab-evidence
---
**Goal.** Deterministic Leiden runs on a graph whose Leiden state and levels do not fit the budget, keeps the O(n) state in RAM (semi-external), reads the graph through the product source, and gives the same bits as in RAM at every budget the planner accepts. Bytes read fall smoothly as the budget grows.

**Context** (evidence that still holds).
- *Lab, async Leiden* (FINDINGS § M1-02; PR #143; `bench/results/ooc-leiden/20261125T160906Z-e501e2cf5727.jsonl` and `…20261125T174959Z-b61036e59740.jsonl`; Friendster, 1 iteration, 16 threads, f64 weights): against the same algorithm in RAM (74.8 s, nothing spilled), 1.17× at 16 GiB, 2.34× at 8 GiB, 2.88× at 5 GiB, 3.49× at 4 GiB; 0 disconnected communities. Below 16 GiB the cost is level-0 local moving re-reading the store 6.0×, 8.7× and 12.8× per sweep at 8, 5 and 4 GiB. The deterministic run under 16 GiB gave the in-RAM hash `2a12e5882874c38d`.
- *Product, deterministic Leiden*: 305–331 GB read at 8 GiB, against 263 GB for `MADV_RANDOM` (ADR 0029); about 70% of level-0 bytes come from per-node refinement draws (r3 T1). The schedule fix is {{#f3-02-leiden-schedule}}.
- *What the lab design gives*: sequential bucket aggregation (one pass in node order into range-partitioned buckets, spilled when the budget says so, then sort and combine; `lab/m1-02-ooc-leiden/src/seqagg.rs`); every quotient graph written as a compressed store and dropped from memory; accountant reservations for every large allocation (`src/acct.rs`); abort with a status on a violated invariant (`tests/fault.rs`); ENOSPC as a refusal. The review of #143 listed allocations the lab covered only by over-reservation: the next level's label array, the split-community assembly, the scatter positions, output growth beyond the estimate, the per-thread buffers of the final phase, and the quotient's file-backed record for its lifetime. Production reserves each by design.
- *Aggregation today* is member-order random access in RAM (`crates/everygraph-community/src/aggregate.rs` l. 13–17); the bucket aggregation was dropped without an A/B (REPORT § 3.1 D-06). Out of core it must be the bucket form (r3 T4).
- *Skew*: a giant community split over buckets by a hash of the target spreads targets, not records; split by measured record counts.
- *Weights*: identity across budgets holds for real weights because sums are i64 fixed point ({{#m4-02-weights-resolution}}); bucket records are 16 B with a 64-bit weight.
- *m1-14's out-of-core arm* was never run (audit `issues.md`, #146 notes): a seeded relabelled working copy (option E) kept async Friendster at 1.28× and 1.43× of in RAM under 8 and 4 GiB (FINDINGS § M1-02, L1). It is the escape hatch here (REPORT § 9.1, risk 1).
- *No published Leiden reaches in-RAM quality out of core* (REPORT § 4.3). Streaming clustering (CluStRE) stays 2–17 points of modularity below multilevel (r3 T19).
- C19, C20 (`audit/cliffs.md`): the Leiden peak grows with threads ({{#m4-19-leiden-thread-budget}}); coarse levels are held in RAM.

**Design.** Production practice first: operators that spill partitions under a memory limit (DuckDB's hash aggregate, Velox spilling), re-planning at stage boundaries from measured sizes (Spark AQE), memory estimated before the run and refused if it does not fit (Neo4j GDS). Papers second: semi-external label propagation (akhremtsev-2014-semiexternal), TeraPart.
- **State in RAM, graph streamed.** Level 0 runs over the product source in the schedule of {{#f3-02-leiden-schedule}}, so each sweep reads the store about once.
- **Resident share.** The frames left after the O(n) state hold a fixed set of blocks across sweeps (static partial residency, r3 § 2 "Using the budget smoothly"); bytes per sweep ≈ store × (1 − resident share). This is the resident share of the source ({{#f2-01-read-mode-residency}}), with direct reads, filling the leftover budget; it changes time, never bits.
- **If identity across budgets cannot hold.** ADR 0014 fixes the narrowing ladder in advance: identity across budgets and storage tiers yields first (an out-of-core run may give another partition of the same quality class, and its run facts name the schedule); identity across threads and platforms stays. Giving up the first rung needs an amendment of ADR 0014 with the measurement.
- **Levels.** Each quotient is produced by the bucket aggregation and written as a compressed store. At the level boundary the executor knows the level's exact size and decides in RAM or streamed for the next level, with the guards of the adaptation at pass boundaries ({{#f2-14-planner-adaptation}}). The quotient is a spillable holder (ADR 0032): its smallest working size is what feasibility counts. Memory does not grow with the number of levels.
- **Refusal and scratch.** The planner refuses before the run with the smallest budget that fits, from the registry's counted work ({{#f3-01-leiden-registry}}); scratch bytes (buckets, level stores) are counted and checked against free disk space; ENOSPC is a refusal; a stopped run leaves no scratch directory.
- **Escape hatch, a decision step.** Run r3 E2 and E3 (`r3-communities/synthesis.md` § 5): Friendster, the chosen schedule, cold, under 8 GiB, then with a resident share at 8, 12 and 16 GiB. If bytes per sweep do not follow the model (about one store per sweep, falling with the resident share), build option E: a seeded relabelled working copy written once per run, visited in storage order, with the result mapped back to graph ids. Record the decision in ADR 0029's amendment.
- Kept self-loops of the input go on the quotient diagonal (`docs/spec/graph-semantics.md` § 5.5, S6), with a test against the oracle.

**Acceptance criteria**
- [ ] Friendster, deterministic, one iteration, 16 threads, cold, at three budgets below its in-RAM need (for example 16, 8 and 4 GiB), each under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`: completes; the hash equals the in-RAM hash; bytes read per sweep and in total are recorded against the model; time is recorded as a ratio to the same algorithm in RAM in the same session.
- [ ] Below the smallest feasible budget the run is refused before it allocates, and the refusal names that budget; that budget then runs.
- [ ] The same on orkut and on one web and one road graph of the validation matrix ({{#m1-10-graph-families}}), at a budget below their in-RAM need.
- [ ] With real weights (f32 and log-uniform over 2^-20…2^20 on orkut): the same hash at two budgets and at 1, 4 and 16 threads.
- [ ] With the map hierarchy output on ({{#m4-07-map-hierarchy}}): completes under a budget below the in-RAM need, bytes read recorded.
- [ ] In the no-OOM suite on the product source ({{#m3-10-no-oom-ci}}) and the determinism grid ({{#m3-11-determinism-ci}}).
- [ ] Fault injection: a violated invariant ends the run with a status; ENOSPC is a refusal; no scratch is left (`m2-29-fault-injection-io` harness).
- [ ] Recorded comparison: Q against GVE-Leiden and NetworKit PLM in RAM on this host (references of {{#m4-05-quality-gates}}); time against the lab's async out-of-core rows above.

**Depends on** {{#f3-01-leiden-registry}}, {{#f3-02-leiden-schedule}}, {{#f1-07-planner-v2}}, {{#f2-01-read-mode-residency}}, {{#m4-19-leiden-thread-budget}}, {{#m4-02-weights-resolution}}, {{#f3-05-refinement-out-of-core}}
