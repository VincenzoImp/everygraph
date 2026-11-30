---
id: georges-2007-rigorous
title: Statistically rigorous Java performance evaluation
authors: Andy Georges, Dries Buytaert, Lieven Eeckhout
year: 2007
venue: OOPSLA '07, pp. 57-76
doi: 10.1145/1297027.1297033
record: crossref:10.1145/1297027.1297033 (s2:3fcb3cc3aa4d419bf71078f8ed8e927705a0ab94)
fulltext: https://biblio.ugent.be/publication/417084/file/448219.pdf (open copy per S2; the local file came from buytaert.net per sota-measurement.md row 9)
local: /home/tux/graphlab/papers/measurement/2007-georges-statistically-rigorous.pdf sha256:3b8c18d3fc1e30502772a7303300d3961f13a3fadd25aa5fa3986456ec528726
read: partial
read_parts: [abstract, §1-2 (survey of prevalent methods), §3 statistics (CIs, comparing alternatives, ANOVA), §4 (start-up and steady-state methods), §6.2 classification (Table 4, Fig. 4 text); figures garbled in the extract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [kalibera-2013-rigorous, kalibera-2012-effectsize, hoefler-2015-benchmarking, laaber-2019-microbenchmarking]
---
**Problem and contract.** Java papers summarise runs by best, mean, median or worst with
no CI. The paper shows how often these "prevalent" methods mislead and proposes CIs of the
mean over VM invocations (start-up) and over invocations of steady-state windows.

**How it works.**
- Start-up: n VM invocations, one iteration each, CI of the mean (t or z for n >= 30).
- Steady state (§ 4.2): per invocation, run iterations until the CoV of the last k
  iterations falls below a threshold (e.g. 0.01 or 0.02); later used with k = 10 and CoV
  < 0.02; CI over the invocations' means.
- Classification (§ 6.2, Table 4): a prevalent method's verdict with a threshold theta is
  "misleading" if the rigorous method finds overlapping CIs, "incorrect" if it ranks the
  other way.

**Results, with their conditions.** GC comparisons; JVMs, benchmarks and machines are listed in § 5
(setup not checked here).
- Survey: of 50 papers, the most used summaries were average (8) and best (10).
- § 6.2.1, Fig. 4 (start-up): prevalent methods are misleading in up to 16% of GC
  comparisons for theta = 1% and 2%, and sometimes incorrect.
- § 6.2.2 (steady state): misleading in more than 20% of cases for theta = 1%, > 10% for
  2%, > 5% for 3%; incorrect "a few percent" for small theta.

**Limits.** Normal-theory CIs of means; the steady-state CoV window is exactly the kind
of heuristic Kalibera-Jones (2013, § 6) and Barrett (2017) show to fail; JVM-specific.

**Takeaways for Everygraph.**
1. "Best of N" misleads: our `glab run` reported the best of 2 in-process iterations and
   the harness then took the median over processes (sota-measurement.md § 3.1, levels).
   Any remaining best-of inside product commands should be replaced by per-iteration
   output, with the harness reducing. Where: kernels' JSON output; issue: the earlier
   review's challenge 10.
2. A fixed threshold without a CI (the old 7% gate) is what this paper measured as
   misleading; we already moved to intervals.

**Safe claims and do-not-claim.** Safe: "summaries without intervals misled in up to 16%
(start-up) and > 20% (steady state, theta = 1%) of comparisons (Georges et al. 2007, § 6.2)".
Do not cite its CoV-window warm-up rule as reliable.

**Citation leads.** Lilja 2000; Jain 1991; Blackburn et al. (DaCapo 2006; "Wake up and
smell the coffee", CACM 2008); Georges et al. 2008 (replay compilation).

**Decision proposed.** adopt (already done for the gate); finish removing best-of inside
commands.
