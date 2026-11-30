---
id: laaber-2019-microbenchmarking
title: Software microbenchmarking in the cloud. How bad is it really?
authors: Christoph Laaber, Joel Scheuner, Philipp Leitner
year: 2019
venue: Empirical Software Engineering 24(4), pp. 2469-2508
doi: 10.1007/s10664-019-09681-1
record: crossref:10.1007/s10664-019-09681-1 (s2:5ad6b2439fc13afcc78e9e2bde8d4f557c6c722c)
fulltext: author post-print (the PDF says "post-peer-review, pre-copyedit version"); open preprint also at doi.org/10.7287/peerj.preprints.3507v1 (per S2)
local: /home/tux/graphlab/papers/measurement/2019-laaber-microbenchmarking-cloud.pdf sha256:57b57c4eb128cb9db9ce30483d2ecc48b77338fa269770c884e9028c8e9d0724
read: full
read_parts: [abstract, §1, §2, §3, §4 (prose; Table 5 per-benchmark values not checked one by one), §5.1–5.4, §6.1–6.3, §7, §8; online appendix not read]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, kalibera-2012-effectsize, kalibera-2013-rigorous, georges-2007-rigorous, mytkowicz-2009-wrongdata]
cited_by: [bulej-2020-duet, daly-2020-changepoint, traini-2023-steadystate]
---
**Problem and contract.** Can microbenchmarks detect slowdowns when run on public clouds?
19 Java (JMH) and Go benchmarks from 4 projects, AWS/GCE/Azure (3 instance types each) and
one IBM Bluemix bare-metal server; > 4.5 M data points; 10 trials per instance on 50
instances. Two tests: Wilcoxon rank-sum (with effect size) and overlap of bootstrapped CIs.

**How it works.** A/A tests: 100 random draws of test and control groups from the same
data; a benchmark-environment pair is "too unreliable" above 5% false positives (FPs),
Bonferroni-corrected over the 100. Two sampling strategies: instance-based (different
instances for A and B) and trial-based (A and B on the same instances, trials in random
order - RMIT). CIs use a hierarchical bootstrap at instance, trial and iteration level
"similar to Kalibera and Jones" with 100 bootstrap iterations (a stated cost compromise).
Minimal detectable slowdown (MDS) by injecting known slowdowns into one group.

**Results, with their conditions.**
- CoV ranges from 0.03% to > 100% across benchmarks and instance types (abstract).
- Table 6 (bleve-3, overlapping-CI test): 1 instance x 1 trial gives about 40% FPs even on
  the Bluemix bare-metal server; same-instance (trial-based) sampling with 3 instances x 5
  trials brings all but one cloud environment to 0%.
- § 5.3.2, Fig. 7: with 1 instance x 1 trial only 18/190 (Wilcoxon) and 8/190 (CI)
  configurations stay below 5% FPs; with 5 instances x 5 trials trial-based, 185/190 and
  189/190 do. Overall 75 (0.4%) and 106 (0.6%) FPs in 19,000 simulated tests at that size.
- § 6.1.3: to find slowdowns of 10% or less, "20 instances with five trials each"; some
  benchmarks (log4j2-5) never detect realistic slowdowns.

**Limits.** Microbenchmarks of ms scale, not multi-second multithreaded kernels; 100
bootstrap iterations; 2017-2018 clouds; no bare-metal machine under the authors' control.

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2/§ 3.1: Laaber § 6.1.3 does not propose a per-case
   threshold calibrated from one A/A run. It says to always run A/A tests to validate a
   setup, to keep FPs <= 5% over 100 draws, and to tune repetitions per benchmark. Our
   `--write-deltas` (one A/A comparison sets delta = the observed interval extent) is our
   own design, not Laaber's.
2. What to copy: measure the gate's FP rate and its minimal detectable slowdown, per case,
   by resampling A/A data and by seeded slowdowns (Laaber's MDS). Where: a
   `bench`-crate test or a `report --calibrate` mode; issue m3-12. Cost: compute only once
   A/A rows exist. Falsifiable: on 2 x 6 A/A repetitions of headline, does any case exceed
   5% FPs at our delta?
3. Same-host randomized trials are the strong design (their trial-based sampling = our
   `run --interleave` with both binaries in one run).

**Safe claims and do-not-claim.** Safe: "same-instance randomized trials with 5 x 5 samples
kept A/A false positives below 5% for 185-189 of 190 configurations (Laaber et al. 2019,
Fig. 7)". Do not say Laaber recommends a 1-run A/A calibration of thresholds.

**Citation leads.** Laaber et al. 2020 on dynamic reconfiguration of microbenchmarks
(cited by Traini; venue not checked); Bulej et al. 2017 (Unit testing performance with stochastic performance
logic); Leitner-Bezemer 2017 (ICPE, Java microbenchmark practice); Ren et al. 2010.

**Decision proposed.** adopt the A/A-FP and seeded-slowdown validation; correct the
attribution in our docs.

**Round 2 (2026-11-30), full read.** §5.1–5.4 and §6 confirm the card: A/A tests use
100 random test/control draws per configuration and call a configuration unreliable above
5% false positives (§5.3); trial-based sampling (test and control on the same instances,
"ideally in randomized order") "leads to substantially better slowdown detection" (§6.1.2);
with 20 instances and trial-based sampling, a slowdown below 10% is reliably detectable in
77–83% of configurations (§8). §5.1.2: their bootstrap is Kalibera–Jones' hierarchical one
(instance, trial, iteration levels), 100 iterations per interval. §6.1.3 gives no general
rule for repetition counts and asks tool chains to track variability per benchmark. These
support paired rounds in one run and per-case validation on held-out A/A draws.
