---
id: nanayakkara-2022-vip
title: Visualizing privacy-utility trade-offs in differentially private data releases
authors: Priyanka Nanayakkara, Johes Bater, Xi He, Jessica Hullman, Jennie Rogers
year: 2022
venue: Proceedings on Privacy Enhancing Technologies 2022(2)
arxiv: 2201.05964
record: s2:ed5b2c4aab09d6536b6d8d1d97d9f9d708efe4c2 ; arxiv:2201.05964
fulltext: https://arxiv.org/abs/2201.05964
local: /home/tux/graphlab/papers/r10-users/2022-nanayakkara-tradeoffs.pdf sha256:93aec7f59e60803d8452a6512114497600af081abc5e5a9c7f2f6bfe5d8eba5f
read: partial
read_parts: [§1–2 (scenario, DP background), §3 related work and Table 1 header, §4 design goals and interface, §4.3 preliminary study, §5 evaluative study (protocol, tasks, results text for Fig. 6), §6 discussion opening]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Help a data curator without DP training choose and split ε across
COUNT queries, seeing accuracy, disclosure risk and confidence intervals. Clinical research setting.

**How it works.** ViP: per query, quantile dotplots of the likely noisy release (Laplace), animated
draws (HOPs), DP confidence intervals next to non-private ones, a disclosure-risk curve (upper bound
on an adversary's correct guess) with a dot per query, sliders per query. Preliminary think-aloud
with 6 clinical researchers; then a within-subjects study, **16** U.S. participants with sensitive-
data experience and no DP background, ViP vs. a spreadsheet with the same numbers, counterbalanced,
two task sets of 8 questions, 90-minute sessions.

**Results, with their conditions.** Questions answered: 7.8 (95% CI [7.6, 8.0]) with ViP vs. 6.4
([5.6, 7.2]) with the spreadsheet. Time: no reliable difference (19.4 vs. 23.1 min; CI of the
difference [−8.5, 1.1]). Probability judgements: absolute error 13 percentage points lower with ViP
(CI of difference [−.18, −.07]); CI-width comparison error 1.36 lower ([−1.73, −.98]); budget
splitting and equalizing accuracy show no clear difference (CIs include 0). In the pilot, all 6
met risk targets but only 3 met accuracy targets; 2 misread dotplots.

**Limits.** n = 16, one domain, COUNT queries with Laplace noise only; the risk curve is a bound,
which some participants found hard to trust; no long-term or real-release decisions.

**Takeaways for Everygraph.** For m9-12 only: if a `reveal="dp"` export appears, the export
dialog should show the error each level of counts will have (as distributions, not a single ε),
and the caption should state it. Not relevant to v0.1.

**Safe claims and do-not-claim.** Safe: "showing noise distributions helped 16 non-experts judge
DP releases more accurately than a spreadsheet". Do not generalise to choosing ε well.

**Citation leads.** Gaboardi et al. (PSI error estimates, their ref. [26]); their refs. [28] (ε from accuracy) and
[49] (ε from disclosure risk); hypothetical outcome plots (HOPs).

**Decision proposed.** defer (m9-12, after the go/no-go).
