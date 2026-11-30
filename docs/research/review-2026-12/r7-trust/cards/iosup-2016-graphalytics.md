---
id: iosup-2016-graphalytics
title: "LDBC Graphalytics: A Benchmark for Large-Scale Graph Analysis on Parallel and Distributed Platforms"
authors: Alexandru Iosup, Tim Hegeman, Wing Lung Ngai, Stijn Heldens, Arnau Prat-Pérez, Thomas Manhardto, Hassan Chafi, Mihai Capotă, Narayanan Sundaram, Michael Anderson, Ilie Gabriel Tănase, Yinglong Xia, Lifeng Nai, Peter Boncz
year: 2016
venue: PVLDB 9(13)
doi: 10.14778/3007263.3007270
record: crossref:10.14778/3007263.3007270
fulltext: https://www.vldb.org/pvldb/vol9/p1317-iosup.pdf
local: /home/tux/graphlab/papers/r7-trust/2016-iosup-graphalytics.pdf sha256:0ec3a034fd92d1259f70a710c5cb4b1eb1008547ee36ddc8156a2d2576634345
read: partial
read_parts: [abstract, §1–2 (requirements, workload, metrics, SLA, validation, renewal), §3 architecture, §4 experiment list (Table 6), §4.6–4.7 (stress test, variability; Tables 10–11)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** A graph-analysis benchmark for many platform types: six core
algorithms (BFS, PageRank, WCC, CDLP, LCC, SSSP), real and synthetic datasets in scale
classes, rules for what is timed, a validity check of outputs, and a renewal process every
two years.

**How it works.** Metrics (§ 2.3): upload time, makespan (whole job), processing time
T_proc (the algorithm only), EPS and EVPS (edges, or edges plus vertices, per second of
T_proc), and the coefficient of variation of T_proc for variability. **SLA**: a job
fails if its makespan exceeds 1 hour or it crashes (e.g. insufficient resources).
**Auto-validation**: every output is compared with a reference output under an
algorithm-specific rule (PageRank: 0.01% error in this version).

**Results, with their conditions.** Six platforms (Giraph, GraphX, PowerGraph, GraphMat,
OpenG, PGX) on a cluster and single machines; stress test = the smallest dataset that
breaks the SLA (Table 10); variability CV of T_proc 1.5–8.0% (Table 11, BFS, 1 and 16
machines; values read from the table, not re-derived).

**Limits.** 2016 platforms; the specification v1.0.5 (2023) has later match rules
(the earlier review read those). Single numbers per configuration; CV, not intervals.

**Takeaways for Everygraph.**
1. **A failure is a result**, by rule: the SLA turns OOM or timeout into "did not complete"
   that is reported. m8-03 and m3-12 already say so; profiles (dolan-2002-profiles) are a
   way to aggregate it.
2. **The stress test** ("smallest dataset that breaks") is the dual of our capacity curve
   ("smallest budget that works"): report both per tool.
3. Validation before timing is level with our references runner (PR #250 `validate`).
   Use the spec v1.0.5 rules, not this paper's 0.01%.
4. EVPS is the throughput figure Graphalytics readers expect; report it beside T_proc
   for the Graphalytics workload only (m8-11).

**Safe claims and do-not-claim.** Safe: "Graphalytics separates load, makespan and
processing time, validates every output and counts SLA breaks as failures." Do not call
our runs LDBC results (audited results only).

**Citation leads.** Graphalytics spec v1.0.5 (arXiv 2011.15028); Mehrotra et al. SoK 2024;
Meng et al. SIGMOD 2025; GAP (Beamer 2015); Graph500.

**Decision proposed.** adopt (already planned in m8-03/m8-11); add the stress-test dual to
the capacity curve.
