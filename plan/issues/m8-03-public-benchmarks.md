---
title: Public, reproducible benchmark report and the comparison protocol
milestone: F5 · Packages and v0.1 launch
labels: type:docs, area:bench, P0, risk:medium, size:L, lab-evidence, later
---
**Goal.** Every kernel of 0.1 has an official like-for-like comparison with the best known implementation, every gap is recorded with its cause and an issue, and anyone can reproduce the tables with one kit. This issue owns the comparison protocol for the whole project.

**Context**
- The 0.1 exit criteria (REPORT § 9.1) ask for exactly this; there are no numeric targets (REPORT § 8.2).
- Where we stand on orkut, 16 threads, official (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): PageRank 1.11× GAP, components 1.43×, SSSP 1.25×, k-core 1.26× of Parallel-KCore, BFS with parents 5.4× GAP (REPORT § 4.2). These cover one graph family and one host.
- The validation matrix ({{#f1-09-validation-matrix}}, REPORT § 8) records, per cell, regret, steps across budgets and the gap to the best known implementation. The report publishes these, not a speed claim from one graph.
- The paired-round gate replaces the regression gate that alarmed on 47% of unchanged cases (r7 E5; {{#m3-12-perf-tracking}}).
- Machine shapes (REPORT § 8.3): official numbers only from this host, idle, through the harness. On GitHub runners only counts, peaks, bits, refusals and in-job ratios. The owner's laptop through a run script (owner's hands). Rented servers only with the owner's payment.
- Published Friendster runs under a few GB are often not comparable as reported (KedaGraph uses a 6.86 GB compressed graph; ACGraph's PageRank is forward push; REPORT § 4.1).

**Design**
- Production practice: GAP's and Graphalytics' run rules; the SoK of Mehrotra et al. 2024; McSherry's COST; Papadopoulos et al.'s eight principles as the outline of the methods page (r7 § 5.3).
- The protocol, written once in `bench/PROTOCOL.md`, applied to every published comparison:
  1. the same input file (by hash and DOI) and the same vertex order for every tool, with results in at least three orders (input, degree, reverse degree); preprocessing and its time stated per tool;
  2. n with and without isolated vertices; every tool fed the packed graph;
  3. BFS and SSSP from 64 seeded non-zero-degree sources, the same for every tool;
  4. PageRank in f64 with a stated tolerance: time to convergence as the headline, fixed iterations beside it, edges traversed from our work counters; triangles exact, with the triangle type on directed graphs;
  5. load and build (T_l), kernel (T_p) and end to end (T_m) apart; per-kernel relabelling and any adaptive choice timed; only the graph reused between trials;
  6. a 1-thread line and COST for every tool, plus the budget form of COST (the smallest budget at which our run beats the one-thread in-RAM COST code); each tool at its best thread count and at a common one; SMT stated;
  7. outputs validated (Graphalytics' match rules; GAP's checks), never called "LDBC results";
  8. tools interleaved in randomized rounds; ratios with intervals; geometric means only across cases; performance profiles (Dolan–Moré) that count a failure instead of dropping it, with the tool set stated;
  9. peak memory through the cgroup for every tool;
  10. each tool's recommended configuration, checked with its maintainers; hot and cold runs apart;
  11. drive and CPU state recorded (the harness fields of {{#m1-21-drive-state}}).
- The report, generated from `everygraph-bench` result files: ingest, kernels, communities (speed and quality), out of core under cgroup limits, point queries, map build and transfer sizes; the matrix tables (regret, steps, gaps); the capacity curve (time or OOM per kernel against the budget, with the COST line) and its stress-test dual (the smallest graph that breaks each tool).
- Comparison runners still missing from the harness: Neo4j + GDS (a server-lifecycle runner bound to 127.0.0.1, stopped by PID) and DuckPGQ (a DuckDB release that loads the extension).
- A "where we lose" section.
- The Graphalytics table from {{#m8-11-graphalytics-eligibility}} where it exists, with "These are not LDBC Benchmark Results".

**Acceptance criteria**
- [ ] `bench/PROTOCOL.md` exists and each published comparison's result file names the protocol version.
- [ ] Every 0.1 kernel has an official like-for-like row against the best known implementation on at least one graph of each matrix family the kernel applies to, with a result file under `bench/results/`.
- [ ] Every gap is in the report with its measured cause and an open issue.
- [ ] The matrix tables of {{#f5-04-v01-acceptance}} are in the report.
- [ ] A one-command kit with dataset fetchers reproduces the tables. A run of the kit on a GitHub runner gives the same rankings and ratios within their published intervals; absolute times are not compared.
- [ ] No number in the README or the launch post is absent from the report.
- [ ] Every official result file carries the machine fingerprint r7 § 5.2 lists: energy-performance preference, scaling driver, effective frequency, temperatures, THP fallbacks, drive firmware, SMT state and boost setting, beside the drive state of {{#m1-21-drive-state}}; the report refuses a row without it (2026-12-06)
- [ ] A steady-state check once per case (barrett-2017-warmup, traini-2023-steadystate): the per-iteration times of each published case are tested for a trend before the warm-up is cut, and a case that never reaches a steady state is reported as such (2026-12-06)

**Depends on** {{#m3-12-perf-tracking}}, {{#f1-09-validation-matrix}}, {{#m4-04-ooc-leiden}}, {{#m5-03-tile-builder}}
