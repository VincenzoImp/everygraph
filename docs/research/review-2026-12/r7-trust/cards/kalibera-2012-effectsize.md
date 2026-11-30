---
id: kalibera-2012-effectsize
title: Quantifying performance changes with effect size confidence intervals
authors: Tomas Kalibera, Richard Jones
year: 2012
venue: Technical Report 4-12, School of Computing, University of Kent (June 2012); posted as arXiv 2007.10899 (2020)
arxiv: 2007.10899
record: arxiv:2007.10899
fulltext: https://arxiv.org/abs/2007.10899 (v1); also https://www.cs.kent.ac.uk/pubs/2012/3233/content.pdf (not fetched)
local: /home/tux/graphlab/papers/r7-trust/2012-kalibera-effectsize.pdf sha256:5f3e5519a1bccb21f6da49a88902443ff4d7326eda056537e283146c96eca329
read: full
read_parts: [all of §1–9 read (round 2, 2026-11-30: §2.1–2.2, §3–6, §8.2, §8.4–8.6, §9 added); §7.1 and §7.4–7.6 proofs and derivations skimmed, not checked line by line]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous]
cited_by: [kalibera-2013-rigorous, laaber-2019-microbenchmarking]
---
**Problem and contract.** Give a performance change as an effect size with a CI ("A is
faster than B by 5.5% +- 2.5%, 95% confidence") instead of a yes/no test. Ratio of mean
times; random-effects model with n levels (build, execution, iteration). Survey: 65 of 122
papers (ASPLOS, ISMM, PLDI, TACO, TOPLAS, 2011) quantified a change by a time ratio.

**How it works.**
- § 7.2.1/7.3.1: hierarchical percentile bootstrap. Resample with replacement at every
  level ("RRR"); this "seems to work best" and is the default (§ 8.3.3 summary).
- § 7.3.2: asymptotic interval from Fieller's theorem on the top-level means.
- A change is declared only if the CI lies entirely outside [1 - t, 1 + t] for a threshold
  t of practical interest; "false alarm" = that happens when both systems are identical
  (§ 8.3, e.g. "lower bound of the interval was above 1.02").
- § 8: false alarm rates and coverage measured by resampling large real data sets (Mono
  .NET; FFT, Rijndael, TCP ping, HTTP benchmarks, 10 tests).

**Results, with their conditions.**
- § 8.3.1, Fig. 3: a non-zero threshold cuts the cost sharply: "For a threshold of 2%, we
  can reach a 2% false alarm rate with only 3 binaries"; with 1% threshold and 2 binaries
  non-FFT benchmarks give up to 1% false alarms.
- § 8.3.2, Fig. 4: ignoring the build level (one binary) makes false alarms grow with
  more executions: "nearly 60% for 100 executions" at threshold 0 (FFT NA OPT); a flat
  experiment gives about 95%; FFT needs a threshold of nearly 9% for 5% false alarms.
- § 8.4.1: asymptotic coverage about 99% at 3 binaries, 95-96% at 50; bootstrap coverage
  differs by benchmark; "the repetition count at the highest level is most important for
  coverage".

**Limits.** One managed runtime (Mono, 2011); ratio of means, not medians; tests and
data from the authors' lab; arXiv copy is the 2012 report, not peer reviewed.

**Takeaways for Everygraph.**
1. The key fact for our gate: if a level that varies is left out of the resampling, more
   repetitions make the CI narrower and the false alarm rate higher, not lower. Our
   across-run `compare` resamples only process repetitions inside each run
   (crates/everygraph-bench/src/harness/compare.rs, `ratio_interval` in stats.rs); the
   run is a level (our own A/A: 13 of 68 cases moved >= 2% between two idle runs).
   Use within-run interleaved A/B for the gate, or resample at the run level as well.
2. Decision rule: Kalibera-Jones alarm only when the CI is wholly outside 1 +- t. Our gate
   fails when the CI is not wholly inside 1 +- delta - an equivalence rule. Under no change
   it fires whenever noise widens the CI past delta. Proposal: three verdicts - regression
   (low > 1 + delta), within (CI inside), inconclusive (else: add rounds).
3. Cheapest test: simulate our rule and theirs on the two existing A/A result files by
   resampling (no machine time); count alarms per 68 cases.

**Safe claims and do-not-claim.** Safe: "ignoring a varying level inflates false alarms
with more repetitions (Kalibera-Jones TR 2012, § 8.3.2)". Do not quote the 60%/95% numbers
as general: they are FFT on Mono with strong build-level variance.

**Citation leads.** Fieller 1954; Davison-Hinkley 1997; Ren et al. 2010 (nested
bootstrap); von Luxburg-Franz 2009 (ratio CIs); the preliminary version at the "Third European Performance Engineering Workshop" (year not checked).

**Decision proposed.** adopt: the CI-outside-threshold alarm rule and run-level awareness.

**Round 2 (2026-11-30), full read.** Nothing read in §3–6 or §8.4–9 changes the card.
Additions: §6.1 gives the optimal repetition counts per level from pilot variances and
repetition costs (n_i = ceil(sqrt(c_{i-1} T_i^2 / (c_i T_{i+1}^2)))); §8.5 shows the
multi-level design halves the interval width against one measurement per build at equal
time (Table VIII). §8.6: "choosing a non-zero threshold for comparisons ... reduces the
necessary experimentation time ... and/or the false alarm rate". The "nearly 60%" of §8.3.2
is the case where a varying level (the build) is ignored: the same mechanism as our
across-run compare, which ignores the run level. Data: Mono 1.1.13 on a Pentium 4.
