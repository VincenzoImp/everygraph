---
id: kalibera-2013-rigorous
title: Rigorous benchmarking in reasonable time
authors: Tomas Kalibera, Richard Jones
year: 2013
venue: ISMM '13 (International Symposium on Memory Management), pp. 63-74
doi: 10.1145/2464157.2464160
record: crossref:10.1145/2464157.2464160 (s2:c4c780508a99d4b8307d49774201d16c875bd62a)
fulltext: https://kar.kent.ac.uk/33611/ (Kent Academic Repository author copy)
local: /home/tux/graphlab/papers/measurement/2013-kalibera-rigorous-benchmarking.pdf sha256:b50fb85079cbaea9524eb202393a60807dd3fc270d91eb80de5dba0faf02dbab
read: full
read_parts: [§1-11 text; Tables 3, 6, 7 described in text; Fig. 1-2; equations of § 9-10 partly garbled in the text extract]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous, mytkowicz-2009-wrongdata, curtsinger-2013-stabilizer, kalibera-2012-effectsize]
cited_by: [barrett-2017-warmup, laaber-2019-microbenchmarking, bulej-2020-duet]
---
**Problem and contract.** How to repeat benchmarks so that a CI of the result (and of a
ratio of two systems) is honest, at the least cost. Model: an experiment has levels
(build -> process execution -> in-process iteration); each level may add random variation.

**How it works.**
- § 3: "repetition must be done at the highest level that has random variation to avoid
  bias"; lower levels may be repeated only to save time.
- § 6: check independence of iterations once per benchmark/VM/platform by run-sequence,
  lag and ACF plots against a shuffled copy (Fig. 1). Automatic warm-up heuristics (DaCapo
  harness, Georges) err; choosing other iterations changes results "by tens of percent".
- § 8: layout as a build-level factor, via a patched gcc that shuffles function and module
  order (with LTO).
- § 9: a dimensioning experiment estimates variance per level (unbiased estimators T_i^2)
  and gives optimal counts for all but the top level; the top level is added until the CI
  is narrow enough. CI with t on (r_n - 1) degrees of freedom of the top level only.
- § 10: CI of the ratio of means by Fieller's theorem. For similar systems the ratio CI
  half-width is about sqrt(2) times the single-system relative half-width.

**Results, with their conditions.** DaCapo 9.12/2006 on OpenJDK 7 and Jikes RVM, SPEC
CPU2006 with gcc; platforms P1-P5 (hardware table not checked here).
- Survey: 90 papers measured time, 65 gave ratios, 3 tried a CI for the ratio (§ 10).
- Layout, SPEC CPU reference sizes, 30 randomised builds on P3 (§ 8, Fig. 2): variation
  1.7% (xalancbmk), 1.6% (mcf), below 1% for the rest; randomised layouts were
  consistently slower by 3.3% (xalancbmk) and 6.8% (mcf). Training sizes with random link
  order: xalancbmk 4% vs 1%, libquantum 1.9% vs 0.3%.
- DaCapo: variation over 30 binaries larger than over executions for 8 of 24 benchmarks,
  by at most one point except antlr6 (9% vs 3%).
- Tables 6-7: "We do not show counts of fewer than 5 executions" - 5 at the top level is
  their floor for a variance estimate.

**Limits.** JVM-centred; normal-theory intervals at the top level; dimensioning is
expensive (they call it a one-off per system); the layout check is gcc-only. The 6.8%
mcf shift means the default layout was not neutral - a bias, not noise.

**Takeaways for Everygraph.**
1. Our levels: build -> official run (a day, a boot, drive state) -> process repetition
   -> in-kernel iteration. The harness repeats processes. `report --compare` across runs
   treats process repetitions of each run as the whole sample, so run-level variance is
   ignored (the error § 3 warns against). Fix: gate only on within-run interleaved A/B
   (`--compare-by`), or estimate run-level variance from several A/A runs and add it.
   Test: 4 official A/A runs of `headline`; if the between-run variance of case medians is
   above the within-run variance / n, the across-run CI is too narrow.
2. Build level: never randomised. Claims of "no cost" within ~±3% (D4 compressed vs raw)
   need 3-5 builds with different code layouts (Rust: link order or a section shuffle in
   the linker, environment size). Cost: build time; no product risk.
3. Warm-up: a one-time run-sequence check per case (repetition index vs time, shuffled
   copy), not a fixed `warmup = 1` taken on faith (§ 6 recommendation).

**Safe claims and do-not-claim.** Safe: "repeat at the highest level that varies; report
ratio CIs (Kalibera-Jones 2013)". Do not claim they found layout effects negligible in
general: they found them small in variance but up to 6.8% in bias on one platform.

**Citation leads.** Kalibera-Jones TR 4-12 (2012, arXiv 2007.10899); Fieller 1954;
Davison-Hinkley 1997 (bootstrap); Ren et al. 2010 (hierarchical bootstrap); Kalibera-Tuma
2006 (EPEW, earlier counts with biased estimators); Maxwell-Delaney (random effects).

**Decision proposed.** adopt: run-level awareness in the gate and a one-time
independence check per case; experiment: build-level layout randomisation for small-effect
claims.
