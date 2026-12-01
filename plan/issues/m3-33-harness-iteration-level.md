---
title: Harness: record every in-process iteration, name the measurement level, report CPU-seconds and GiB-seconds
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P0, risk:low, size:S
---
**Goal.** Every number the harness reports says its level and statistic, keeps all iterations, and comes with the resources the run used.

**Context**
- {{#m3-18-harness-statistics}} gave intervals over the processes the harness starts. Inside each process the kernel binaries report the best of their repetitions (`edge_map_bench --reps 5` in `kernels`), so a spec's `seconds` is a median of minimums; the level is stated only in a spec comment. Best-of misleads (Georges et al., OOPSLA'07); levels should be named (Kalibera and Jones, ISMM'13).
- Review r7 T7 (`docs/research/review-2026-12/r7-trust/synthesis.md`): energy on this host needs root and is modelled without DRAM; report CPU-seconds and GiB-seconds instead. This is the harness part of {{#m9-17-resource-efficiency}}.
- The paired-round gate of {{#m3-12-perf-tracking}} reads these arrays.

**Design.** The practice of criterion and JMH: keep every sample, reduce in the report, name the reduction.

**Scope**
- [ ] Runners print every in-process iteration time as an array (the kernel bench binaries, the comparison runners).
- [ ] Specs read the array with `reduce = "median"` and record the minimum as a second metric; drop best-of.
- [ ] Each row records CPU-seconds (user and system) and GiB-seconds of resident memory, from the cgroup.
- [ ] The report names the level of every metric.

**Acceptance criteria**
- [ ] No shipped spec reports a best-of statistic without saying so in its metric name.
- [ ] The report states the level of every number it prints; every row has CPU-seconds and GiB-seconds (a harness test).
- [ ] `kernels` re-run exploratory, medians and interval widths against the best-of-5 rows, labelled exploratory.

**Depends on** {{#m3-18-harness-statistics}}
