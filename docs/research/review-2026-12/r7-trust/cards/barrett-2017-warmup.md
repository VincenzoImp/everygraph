---
id: barrett-2017-warmup
title: Virtual machine warmup blows hot and cold
authors: Edd Barrett, Carl Friedrich Bolz-Tereick, Rebecca Killick, Sarah Mount, Laurence Tratt
year: 2017
venue: Proceedings of the ACM on Programming Languages 1 (OOPSLA), article 52, pp. 1-27
doi: 10.1145/3133876
record: crossref:10.1145/3133876 (arxiv:1602.00602, v6)
fulltext: https://arxiv.org/abs/1602.00602 (local copy is the arXiv draft dated October 2017)
local: /home/tux/graphlab/papers/measurement/2017-barrett-vm-warmup.pdf sha256:e26ae78a4f31f4f499020a08b2edeab615b5447b6eacadab4893c3aca72f5336
read: partial
read_parts: [abstract, §1, §3 (benchmarks, VMs, hardware, Krun), §4 (outliers, changepoints, classification), §5 results text (Tables 1-2 described; table cells garbled in extract), §7 threats (APERF/MPERF), §9.1.2; appendix skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [kalibera-2013-rigorous, georges-2007-rigorous]
cited_by: [traini-2023-steadystate, chen-2016-robust]
---
**Problem and contract.** Do JIT VMs (and a C baseline) reach a steady state of peak
performance after warm-up? Hypothesis H1 (they do) is tested on 6 small benchmarks (binary
trees, spectralnorm, n-body, fasta, fannkuch redux, Richards), 2000 in-process iterations x
30 process executions, on GCC 4.9.3 (C) and Graal, HHVM, JRuby+Truffle, HotSpot, LuaJIT,
PyPy, V8; machines Xeon E3-1240 v5 and i7-4790 (Debian 8) and i7-4790 (OpenBSD 6.0),
turbo boost and hyper-threading off.

**How it works.** Krun (§ 3.5) controls the machine: reboot before every process
execution, 3-minute wait, then wait until all temperature sensors return to the
first-boot base (+-3 C, abort after 1 h), governor `performance`, fixed ulimits, dmesg
checks. § 4: outliers flagged by a Tukey rule in a sliding window, then PELT changepoints (R cpt.meanvar, penalty 15 log n) on each
run sequence; classify each process execution as flat, warmup, slowdown or no steady state;
a <VM, benchmark> pair is consistent if all 30 executions agree. § 7: APERF/MPERF ratio of
every active core must lie in 1 +- 0.03.

**Results, with their conditions.** 3,660 process executions, 7.32 M iterations.
- § 1 / Table 1: "Only 30.0-43.5% (depending on the machine and OS combination) of <VM,
  benchmark> pairs consistently reach a steady state of peak performance"; 'bad'
  inconsistent is the largest class on Linux1240v5 (43.5%), 70.0% on OpenBSD.
- C is not exempt: App. C.4 shows a C binary-trees process execution with no steady state
  (Table 2 cells not legible in my extract).
- § 7: of 5,520,000 in-process iterations on the two Linux machines, 225 (0.004%) failed
  the APERF/MPERF check; 216 (98%) were also caught as outliers.
- § 9.1.2, Fig. 11 (bootstrap over n of 30 executions): diminishing returns begin at
  n = 6; "very similar results ... with just 10 process executions and all but identical
  results with 15".

**Limits.** Microbenchmarks; single-threaded; turbo off (unlike our runs); reboots per
process are not affordable in our windows.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2: "all but identical at 10" is wrong; it is "very
   similar" at 10 and "all but identical" at 15 (§ 9.1.2).
2. Frequency and temperature: the harness records governor and boost but not EPP, the
   scaling driver, effective frequency or temperatures (crates/everygraph-bench/src/harness/
   machine.rs). Add per repetition: k10temp Tctl and NVMe temperature at start and end
   (hwmon, no root); a "return to base +- 3 C" wait in the settle window (Krun's rule);
   effective frequency = cycles / task-clock of the child via perf_event_open (allowed at
   perf_event_paranoid = 2 for own processes, user space) - turbo is on for us, so use it
   as a recorded covariate and a disturbance flag, not a 1 +- 0.03 rule.
3. Warm-up: our repetitions are processes with few kernel iterations; a full changepoint
   analysis is overkill. Record every in-process iteration and flag cases whose first
   counted repetition or iteration is a changepoint-like outlier.

**Safe claims and do-not-claim.** Safe: "30-43.5% of VM/benchmark pairs reached a
consistent steady state (Barrett et al. 2017)". Do not say AOT-compiled code is immune
(the C rows were not all flat), nor that 10 processes are always enough.

**Citation leads.** Killick et al. 2012 (PELT); Killick-Eckley 2014 (R changepoint); Eckley et al. 2011; the Krun tool;
Traini et al. 2023 (steady state in JMH); Bolz-Tereick/Tratt follow-ups.

**Decision proposed.** adopt: temperature and effective-frequency recording with a
temperature settle rule; adopt the correction; defer changepoint analysis.
