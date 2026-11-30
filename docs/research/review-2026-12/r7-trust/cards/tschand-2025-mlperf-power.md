---
id: tschand-2025-mlperf-power
title: "MLPerf Power: Benchmarking the Energy Efficiency of Machine Learning Systems from µWatts to MWatts for Sustainable AI"
authors: Arya Tschand, Arun Tejusve Raghunath Rajan, Sachin Idgunji, et al. (28 authors), Vijay Janapa Reddi
year: 2025
venue: HPCA 2025
arxiv: 2410.12032
record: arxiv:2410.12032 (v2)
fulltext: https://arxiv.org/pdf/2410.12032
local: /home/tux/graphlab/papers/r7-trust/2025-tschand-mlperf-power.pdf sha256:865ab1673906550ab1500f93132c4761666581c94bc96e84ab75664f27598ec2
read: partial
read_parts: [abstract, §III measurement methodology (power analyzers, software telemetry, sampling and duration rules, reporting format), §V accuracy-target results (Fig. 9)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** A benchmark rule set for energy efficiency across devices from
microcontrollers to clusters, with results that others can audit.

**How it works.** Edge and single systems: AC wall power through a SPEC-approved power
analyzer (e.g. Yokogawa WT310) read by SPEC PTDaemon, with range settings for accuracy;
large systems: documented software telemetry with stated accuracy and calibration. At least
60 s of power data per scenario; a standard log format; review of every submission.
Energy is always reported with the quality target reached (e.g. 99% vs 99.9% accuracy).

**Results, with their conditions.** 1,841 submissions analysed; raising the accuracy target
(BERT 99% → 99.9%) changes energy efficiency markedly (Fig. 9); not re-derived here.

**Limits.** ML workloads; the rules assume hardware meters for anything not at cluster
scale.

**Takeaways for Everygraph.** For m9-17 and m8-03: (1) energy claims need a wall meter
or documented telemetry with its accuracy; RAPL on this AMD host does not meet that
(schone-2021-zen2); (2) report energy only beside the quality reached (for us: modularity,
or PageRank residual), as MLPerf ties energy to the accuracy target; (3) a minimum
measuring window (60 s) — our short kernels would need repeated runs inside one window.
The honest default for 0.1 is CPU-seconds and GiB·s, and no energy number.

**Safe claims and do-not-claim.** Safe: "MLPerf Power requires calibrated meters at the
wall for single systems and ties energy to a quality target." Do not cite it for graph
workloads' energy behaviour.

**Citation leads.** SPEC Power methodology; Green500 measurement rules; Raffin & Trystram.

**Decision proposed.** adopt the reporting rules (quality beside energy; meter or nothing).
