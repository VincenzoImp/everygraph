---
id: bulej-2020-duet
title: "Duet benchmarking: improving measurement accuracy in the cloud"
authors: Lubomir Bulej, Vojtech Horky, Petr Tuma, Francois Farquet, Aleksandar Prokopec
year: 2020
venue: ICPE '20 (ACM/SPEC International Conference on Performance Engineering), pp. 100-107
doi: 10.1145/3358960.3379132
record: crossref:10.1145/3358960.3379132 (arxiv:2001.05811)
fulltext: https://arxiv.org/abs/2001.05811 (v2)
local: /home/tux/graphlab/papers/measurement/2020-bulej-duet.pdf sha256:0d444a081b0ca28410d285cceff5e9763c3fafaa261e10f82c822fc65ea39abe
read: full
read_parts: [§1-6, Table 1, Fig. 1-6, appendix tables (relative 99% CI widths per benchmark and platform)]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, laaber-2019-microbenchmarking, maricq-2018-variability, kalibera-2012-effectsize]
cited_by: []
---
**Problem and contract.** On shared cloud VMs, interference hits A and B at different times,
so A/B ratios are noisy. Duet runs A and B at the same time, each on one of two vCPUs,
started together by a shared-memory barrier, so interference hits both; the paired ratio
cancels it.

**How it works.** § 3: paired samples s_{r,i} = x_{r,i} / y_{r,i}; geometric mean per run,
grand geometric mean over runs; percentile bootstrap (10,000 replicates) drawing per-run geometric means with replacement - resampling at the run level only. Winsorization of at most one value per run.
Compared against the standard method: a 99% bootstrap CI of the difference of means of
separately run A and B. Runs: ~20-100+ per workload, random samples of 10 runs used.
Workloads: SPEC CPU2017 rate (23) and ScalaBench/DaCapo (20).

**Results, with their conditions.**
- Table 1 (geomean reduction of relative 99% CI width, duet vs standard, public clouds):
  ScalaBench 2.3x (m5.large) to 12.5x (GitLab CI), average 5.03x; SPEC CPU2017 23.8x to
  82.4x, average 37.4x.
- § 4.2 RQ2: shuffling the pairing (destroying synchronisation) removes most of the gain.
- § 4.3 RQ3, Fig. 5: on a private Proxmox cloud, shuffling matters with a competing SPEC
  JBB load and has "almost no effect" without it - so the gain comes from shared-resource
  interference.
- § 4.4 RQ4, Fig. 6: synthetic A/B with a true ratio 2.0 measured close to 2.0; slightly
  lower under memory-bandwidth contention.
- Fig. 1: min-max range ~16% of the mean on an idle bare-metal server vs ~150% in the cloud.

**Limits.** Each workload gets one core; A and B compete with each other for caches and
memory bandwidth (RQ4 shows a small bias); the bare-metal rows in the appendix are a
reference, not a duet-vs-standard test on bare metal.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2/§ 6: "no gain on idle bare metal (RQ3)" is not what
   RQ3 tested; RQ3 compared idle and loaded hosts of a private cloud. The conclusion (no
   reason to use duet on our quiet host) still holds by inference.
2. Do not adopt duet for engine kernels: our cases use all 16 cores; halving them changes
   the workload. Interleaved rounds remain the design.
3. Their paired-ratio estimator over runs (geometric mean per run, bootstrap over runs) is a
   good model for our `--compare-by` within interleaved runs: pair A and B of the same
   round, take log-ratios, bootstrap over rounds. It uses the pairing that our independent
   two-sample bootstrap (stats.rs `ratio_interval`) throws away. Test: on an interleaved A/A
   run, compare CI widths of paired vs unpaired.

**Safe claims and do-not-claim.** Safe: "synchronised duet runs narrowed 99% CIs 5.03x
(ScalaBench) and 37.4x (SPEC CPU2017) on average on cloud VMs (Bulej et al. 2020, Table 1)".
Do not claim duet helps (or was shown useless) on bare metal.

**Citation leads.** Bulej et al. 2017 (stochastic performance logic); Horky et al. on
performance unit testing; Laaber et al. 2019; Abedi-Brecht 2017.

**Decision proposed.** reject duet for kernels; experiment with a paired-by-round ratio
estimator in `report --compare-by`.
