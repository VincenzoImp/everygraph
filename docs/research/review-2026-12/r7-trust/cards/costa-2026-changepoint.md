---
id: costa-2026-changepoint
title: Evaluating Change Point Detection Methods for Software Performance Regression Analysis
authors: Diego Elias Costa, Michele Tucci, Luca Traini, Daniele Di Pompeo, Thomas Bach, Francois Farquet, David Daly, Simon Eismann, Petr Tůma, Vittorio Cortellessa, André van Hoorn
year: 2026
venue: arXiv preprint (manuscript submitted to ACM TOSEM)
arxiv: 2610.09023
record: arxiv:2610.09023
fulltext: https://arxiv.org/pdf/2610.09023 (v1, 6 Oct 2026)
local: /home/tux/graphlab/papers/r7-trust/2026-costa-changepoint.pdf sha256:bcd7d2530cd9f9adb78e501185f9dff0df1e75b17c10e4ffb0ad79e58261c605
code: https://doi.org/10.5281/zenodo.18889836 (data and scripts; not read)
read: partial
read_parts: [abstract, §1–5 (motivation, related work, study design, datasets, curation), §8 (CPD methods, metrics, RQ3 findings 1–6), §9 (discussion and implications), §10 (threats), §11; §6–7 (characterization, annotation process) skimmed; Tables 4–5 read through the text only]
retrieved: 2026-11-30
area: r7-trust
cites: [daly-2020-changepoint]
cited_by: []
---
**Why this work.** Found by the citation graph (r7-trust-seeds-measurement, a citer of
daly-2020-changepoint). It is the first broad test of the change-point methods that
synthesis § 5.1 proposes for the weekly series (m3-12).

**Problem and contract.** Which change point detection (CPD) methods find the changes that
performance engineers would flag in version-ordered series of benchmark results.

**How it works.** Three industrial datasets (GraalVM, MongoDB, SAP HANA); time and
throughput series only; series shorter than 50 points removed ("methods have been reported
to underperform in time series with fewer than 30 data points", §5.4). 14 experts labelled
1,500 series (up to 5 annotators each). 12 CPD methods (BINSEG, PELT, AMOC, BOCPD,
SEGNEIGH, KCPA, WBS, the MongoDB E-Divisive variant "MONGO", others) scored by F1 with a
±5-point margin, at default parameters and at an "Oracle" grid search per series (an upper
bound, not a practical tuning).

**Results, with their conditions.** (§8, RQ3)
- Default parameters: mean F1 0.84 on GraalVM (mostly stationary, one change point), 0.67
  on MongoDB and 0.65 on SAP; recall about 80%, precision much lower on the last two.
- Tuning raises mean F1 from 0.70 to 0.90, mostly through precision (72% → 92%).
- BINSEG is best overall at default parameters: 94% precision, 83% recall. MONGO
  (E-Divisive) reaches F1 0.86 at default and 0.91 tuned; its production use at MongoDB is
  "intentionally biased toward false positives".
- Series length is the strongest predictor of CPD accuracy (permutation importance 0.50);
  many methods report spurious change points early in a series.
- About one third of the series were hard or impossible for the experts to label; the
  authors place CPD "as tools for prioritization rather than full automation" (§9).

**Limits.** Ground truth is expert judgment, not confirmed regressions; three CI datasets;
time metrics only; the Oracle numbers are upper bounds. Not yet peer reviewed.

**Takeaways for Everygraph.**
1. Change-point detection for m3-12's weekly series needs a series of about 50 points
   before its output means much (their inclusion rule; < 30 is known to fail). At one
   point a week that is about a year. Until then, the paired in-run gate of § 5.1 is the
   only sound gate; the weekly series is a plot, not an alarm.
2. When the series is long enough, start with binary segmentation (BINSEG) at default
   parameters, and treat its output as a list to review, never as a failing check.
3. Cheapest test: none now (no series yet); when 50 weekly points exist, run BINSEG and
   E-Divisive on them and count flags against known code changes.

**Safe claims and do-not-claim.** Safe: "on three industrial datasets, binary segmentation
at default parameters reached 94% precision and 83% recall against expert labels (Costa et
al. 2026, preprint)". Do not claim that CPD finds real regressions with that accuracy (the
labels are expert judgments), or that it works on short series.

**Citation leads.** van den Burg and Williams (CPD benchmark, labelling tool); Fleming et
al. (modified E-Divisive); Reichelt and Kühne (t-test vs others for change detection);
Mühlbauer et al. (CUSUM for performance evolution).

**Decision proposed.** adopt for m3-12: weekly CPD only after about 50 points, BINSEG
first, as a review list.
