---
id: maricq-2018-variability
title: Taming performance variability
authors: Aleksander Maricq, Dmitry Duplyakin, Ivo Jimenez, Carlos Maltzahn, Ryan Stutsman, Robert Ricci, Ana Klimovic
year: 2018
venue: OSDI '18 (13th USENIX Symposium on Operating Systems Design and Implementation)
doi: none (USENIX open access)
record: s2:8656f70fa157ff0801b0160783ec932c62a78d06 (DBLP conf/osdi/MaricqDJMSRK18)
fulltext: https://www.usenix.org/conference/osdi18/presentation/maricq
local: /home/tux/graphlab/papers/measurement/2018-maricq-taming-variability.pdf sha256:0167078e2f7c5bf3023d519a4abeeabf40d4b39110e68cd98068e305415edc48
read: partial
read_parts: [abstract, §2 (statistics), §4 (variability, normality Fig. 3, stationarity), §5 (CONFIRM, Fig. 5-6, Table 4), §7.1-7.6 lessons; §3 dataset and §6 (outlier servers, MMD test) skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, georges-2007-rigorous, hoefler-2015-benchmarking]
cited_by: [duplyakin-2023-ordering, bulej-2020-duet]
---
**Problem and contract.** How variable are "identical" bare-metal servers, and how many
repetitions does an experiment need for a 95% CI of the median within r = 1%? Data: nearly
900,000 points from 835 CloudLab servers over 10 months; memory (STREAM), disk (fio),
network (ping, iperf3) microbenchmarks; `blkdiscard` before each disk run.

**How it works.** CONFIRM (§ 5): for subset sizes s = 10, 11, ..., draw c = 200 random
subsets without replacement, compute the nonparametric median CI of each, average the
bounds, and stop at the first s whose mean CI fits within +-r. No closed form; it needs a
large pilot data set.

**Results, with their conditions.**
- § 4, Fig. 3: Shapiro-Wilk rejects normality for 710 of 713 configurations - pooled across
  servers. Within one server (servers with >= 20 memory points, 42,680 points) roughly half
  (26,695 points) can be taken as normal.
- § 7.5 with Fig. 5: CoV 1.0% -> 12 repetitions; CoV 5.0% -> 121; CoV 8.1% -> 670 (HDD
  groups of 82-88 disks, random reads). § 5, Fig. 6: CoV and the needed count are not
  tightly linked, because outliers and multi-modal data slow the median CI.
- Table 4: one bad server among 10 raises the recommended count 2.1-5.9x.
- § 7.1: the order of benchmarks changed STREAM bandwidth up to 3x until reboot (physical
  memory placement on unbalanced DIMM channels).
- § 7.4, Fig. 8: an SSD showed a periodic pattern over months despite `blkdiscard`
  before every run; earlier runs affect later ones "through multiple reboots".

**Limits.** Microbenchmarks, not applications; pooled multi-server data drives the
normality and count results; CONFIRM requires many prior samples; CloudLab-specific.

**Takeaways for Everygraph.**
1. Our `repetitions_for` (stats.rs) uses (1.96 sqrt(pi/2) sigma / (h m))^2 with sigma from
   the MAD. For CoV 1/5/8.1% and h = 1% it gives 7 / 151 / 396 against CONFIRM's
   12 / 121 / 670 (my arithmetic). The MAD ignores the outliers and modes that drive
   Maricq's counts. Keep it labelled "estimate"; add an empirical check: subsample the
   counted repetitions of past official runs (CONFIRM-style) when >= 10 exist.
2. Memory-state carry-over (§ 7.1) is plausible for us: long boots, 50+ GB working sets,
   THP. Record per repetition `thp_fault_alloc` and `thp_fault_fallback` deltas from
   /proc/vmstat (no root needed) and test whether times correlate with fallback.
3. Drive state carries over for weeks (§ 7.4): supports the earlier review's challenge 1
   (record drive state) and interleaving writers with readers only by opt-in.
4. "Performance data is rarely normal" in sota-measurement.md § 2 overstates this paper:
   pooled data was non-normal; single-server data was often normal. Our nonparametric
   choice still stands (it is valid either way).

**Safe claims and do-not-claim.** Safe: "a 1% / 95% median CI needed 12 to 670
repetitions as CoV went from 1% to 8.1% (Maricq et al. 2018, § 7.5)". Do not say counts
follow from CoV alone, or that single-machine data is non-normal per this paper.

**Citation leads.** Duplyakin et al. 2023 (ordering); confirm.fyi service; Gretton et al.
kernel MMD two-sample test; Farley et al. (EC2 CoV, cited in § 7.5).

**Decision proposed.** adopt: vmstat THP counters per row; experiment: empirical
subsampling check of `repetitions_for`.
