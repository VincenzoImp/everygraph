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
read: partial
read_parts: [abstract, §4.2–4.3, §5, §6.1–6.3, §7.1–7.3, Table 1]
cites: [behm-2022-photon]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. The coordinator of the area checked Table 1 in the text copy.

**Problem and contract.** Spark and Databricks adaptive query execution: re-plan at run
time with exact statistics at materialization points (shuffle stages), for speed and for
graceful degradation instead of failure. The only peer-reviewed source on Spark's AQE the
helper found.

**How it works.** An event loop re-optimizes the unfinished plan when a stage completes or
a metric fires, and cancels stages no longer needed (§4.2–4.3). Rules: coalesce small
shuffle partitions toward 64 MB; split skewed partitions; fall back from a broadcast hash
join when the build side grows, before running out of memory (§6.1); fall back when too
little parallelism is left (§6.2).

**Results, with their conditions.** Table 1, Photon with AQE on against off: TPC-H SF1000
up to 9× per query and 1.56× in total; SF3000 12× and 1.72×; TPC-DS SF3000 without
statistics 25× and 1.33×. Re-optimization overhead 0.1–0.9% at the median and 0.5–3.2% at
P95 on those rows.

**Limits.** A distributed engine with stage barriers; plans may change join algorithms.

**Takeaways for Everygraph.** Re-plan only at natural barriers: pass and phase boundaries.
Raise a "distress" event before failure (the ledger near its budget, or the read rate
below plan) and fall back to a physical plan that needs less memory (a smaller resident
fraction, no raw copy). Log every re-plan with its trigger in the provenance (#295).

**Safe claims and do-not-claim.** Safe: "Databricks reports up to 25× per query and
1.2–1.7× in total from stage-boundary re-optimization (Photon on in both arms)." Do not
claim open-source Spark reaches these numbers.

**Citation leads.** Kabra and DeWitt, mid-query re-optimization (SIGMOD 1998); Lyu et al.,
PVLDB 17 (arXiv 2403.00995).

**Decision proposed.** adopt barrier-only re-planning of physical choices, logged.
experiment with the distress fallback.
