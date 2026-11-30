---
id: daly-2020-changepoint
title: The use of change point detection to identify software performance regressions in a continuous integration system
authors: David Daly, William Brown, Henrik Ingo, Jim O'Leary, David Bradford
year: 2020
venue: ICPE '20, pp. 67-75
doi: 10.1145/3358960.3375791
record: crossref:10.1145/3358960.3375791 (arxiv:2003.00584, s2:79503c47b956bd7faf774febade46be648e62a1a)
fulltext: https://arxiv.org/abs/2003.00584 (v1; arXiv title "Change Point Detection in Software Performance Testing")
local: /home/tux/graphlab/papers/r7-trust/2020-daly-changepoint.pdf sha256:bd996e0049a8c731ef4612028790912fccd17a5fa9d1457a2744637e05819e73
code: https://github.com/mongodb/signal-processing-algorithms (named in the paper; not read)
read: full
read_parts: [§1-8; Fig. 1-9 described in text]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** MongoDB's CI runs thousands of benchmarks every 2 or 24 hours on
cloud test beds (EC2, per ref [13]; not detailed in this paper). Goal: find the commit that changed performance, with few false
alarms. Run-to-run noise: worst case < 10% for most tests, 20% or more for some (§ 1).

**How it works.** The old system (§ 1.1) compared each result with the previous run, a run
a week ago and the last stable release; alert if the change exceeded X% (10% default;
later tuned per test). The new one (§ 2-3) runs E-Divisive means (Matteson-James) on each
test's history (up to ~500 points): hierarchical bisection into clusters with a permutation
test for significance; change points are grouped by commit and triaged by a human
("Build Baron"), who first checks canary workloads that measure only the test system.
Recomputing all series takes < 10 s.

**Results, with their conditions.**
- POC (§ 5.1, 5 months): the old system gave 2,393 first-level tickets, 160 second-level,
  24 "useful" - about 100 alerts per useful one. Change points found all tracked
  regressions; of 10 sampled unmatched change points, 2 were real, 4 noise, 4 unclear
  ("false positive rate between 40% and 80%").
- Production (§ 5.2, 3 months of 2019): 12,321 change points on 178 commits; 126 of 178
  have a Jira ticket; "from 100 notifications leading to 1 tracked issue, to 9
  notifications leading to 6 worth follow-up and 4 tracked issues".

**Limits.** No ground truth; counts depend on triage practice; E-Divisive needs several
points after a change, so it "cannot tell you anything about the most recent test run"
and misses a change reverted soon after (§ 6, Fig. 9). Industrial experience report.

**Takeaways for Everygraph.**
1. Our m3-12 gate compares a PR with a baseline run, a static rule like MongoDB's old
   system (per-case delta is their "adjust the thresholds separately" band-aid). Their data
   says such systems drown in alerts. For the weekly tracked series (m3-12 "weekly run"),
   add change-point detection over history; keep a PR-time A/B (interleaved, both
   binaries in one run) for the merge decision.
2. Canary cases: one or two fixed, code-independent workloads (e.g. a memory-bandwidth
   pass and a sequential-read of a fixed file) in every official run; a significant change
   in a canary marks the run, not the code. Cheap: one spec case each.
3. Licence and code not checked; the algorithm is published (Matteson-James 2014) and a
   few hundred lines; no dependency needed.

**Safe claims and do-not-claim.** Safe: "a threshold-based CI alerting system produced
about 100 alerts per useful one at MongoDB (Daly et al. 2020, § 5.1)". Do not quote the
40-80% as a measured false-positive rate; it is from 10 sampled points.

**Citation leads.** Matteson-James 2014 (E-Divisive, JASA 109(505), doi 10.1080/01621459.2013.849605); Ingo-Daly 2019 (reducing
variability in performance tests on EC2, a blog post - ref [13], the canary reference); later MongoDB
change-point papers (not checked); Google's "window deviation analyzer" (§ 7).

**Decision proposed.** adopt canary cases; experiment with change-point detection on the
weekly series; keep interleaved A/B for PR gating.
