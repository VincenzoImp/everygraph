---
id: xue-2024-aqe
title: Adaptive and Robust Query Execution for Lakehouses at Scale
authors: Maryann Xue, Yingyi Bu, Abhishek Somani, Wenchen Fan, et al. (23 authors)
year: 2024
venue: PVLDB 17(12), pp. 3947–3959
doi: 10.14778/3685800.3685818
record: Crossref 10.14778/3685800.3685818
fulltext: https://www.vldb.org/pvldb/vol17/p3947-bu.pdf
local: /home/tux/graphlab/papers/r11-architecture/2024-xue-lakehouse-aqe.pdf sha256:4a6bde795d79c0c47f7c2b273658f23c5b5224f5e1302d072dd3fbbf1cdc7f38
read: full
read_parts: [§1–§8 (§8 to the end of its dynamic re-optimization paragraph), Listings 1–4, Figs. 1–9, Table 1; §9 conclusion not read]
cites: [behm-2022-photon]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
First read by a helper agent of this area. Read in full by the area on 2026-11-30
(continuation round); two numbers of the helper's card were corrected (overhead range;
the 64 MB target, which is in Spark's documentation, not in this paper).

**Problem and contract.** Spark and Databricks adaptive query execution: re-plan at run
time with exact statistics at materialization points (shuffle stages), for speed and for
graceful degradation instead of failure. The only peer-reviewed source on Spark's AQE the
helper found.

**How it works.**
- The plan is cut into QueryStages at shuffle boundaries. A completed stage becomes a leaf
  with exact statistics; plans are immutable and rules return new plans (§4.1).
- An event loop (Listing 2) waits for an event (stage done, stage failed, or a metric of a
  running stage), re-optimizes the unfinished logical plan with the same static rules,
  re-plans it physically, and cancels running stages that are no longer needed (§4.2–4.3).
  Completed stages are never re-run (idempotence).
- Rules: dynamic join filters by a benefit-to-overhead test (§5.1); empty and one-row
  relations folded away (§5.2); join algorithm re-selection both ways (§5.3); coalescing
  of small shuffle partitions, a logical merge with no data moved (§5.4).
- Robustness (§6): the metric framework "proactively raises a re-optimization event,
  before executors actually run out of memory" when a broadcast build side grows (§6.1);
  a fallback that adds a shuffle when effective parallelism is 2 instead of 200 (§6.2);
  skew splitting (§6.3). "The crucial step is to identify signs of distress early and
  frame them as re-optimization events."
- Operations (§7.3): users see the plan's evolution history; internal logs record stage
  statistics and each rule decision; new rules ship gradually.

**Results, with their conditions.** Table 1, Photon with AQE on against off: TPC-H SF1000
up to 9× per query and 1.56× in total; SF3000 12× and 1.72×; TPC-DS SF3000 without
statistics 25× and 1.33×. Re-optimization overhead 0.1–0.9% at the median and 0.5–3.2% at
P95 on those rows.

**Limits.** A distributed engine with stage barriers; plans may change join algorithms.
No ablation per rule; no numbers for the robustness rules of §6 (described, not measured).

**Takeaways for Everygraph.** Re-plan only at natural barriers: pass and phase boundaries.
Raise a "distress" event before failure (the ledger near its budget, or the read rate
below plan) and fall back to a physical plan that needs less memory (a smaller resident
fraction, no raw copy). Log every re-plan with its trigger in the provenance (#295), and show the plan's history
to the user, as §7.3 does. The barrier must be a natural one: AQE needs "synchronous
pipeline breakers" (§3.3); our pass boundaries are such barriers.

**Safe claims and do-not-claim.** Safe: "Databricks reports up to 25× per query and
1.2–1.7× in total from stage-boundary re-optimization (Photon on in both arms)." Do not
claim open-source Spark reaches these numbers.

**Citation leads.** Kabra and DeWitt, mid-query re-optimization (SIGMOD 1998); Lyu et al.,
PVLDB 17 (arXiv 2403.00995).

**Decision proposed.** adopt barrier-only re-planning of physical choices, logged.
experiment with the distress fallback.
