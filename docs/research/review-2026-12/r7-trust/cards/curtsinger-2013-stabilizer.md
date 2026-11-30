---
id: curtsinger-2013-stabilizer
title: "STABILIZER: statistically sound performance evaluation"
authors: Charlie Curtsinger, Emery D. Berger
year: 2013
venue: ASPLOS '13, pp. 219-228
doi: 10.1145/2451116.2451141
record: crossref:10.1145/2451116.2451141 (s2:1144370d5899f9826c37db7dc1a63711262f6be1)
fulltext: https://people.cs.umass.edu/~emery/pubs/stabilizer-asplos13.pdf (per sota-measurement.md row 8)
local: /home/tux/graphlab/papers/measurement/2013-curtsinger-stabilizer.pdf sha256:819c930cc8f51a65a24cdc46452a29ec2c872391724974d21589a8729dac9c49
read: partial
read_parts: [abstract, §1, §2 (why re-randomization gives normal times), §3 design (code/stack/heap, 500 ms re-randomization), §5 evaluation (Fig. 5 Q-Q, Fig. 6 overhead), §6 (Fig. 7, ANOVA), §7 Table 2]
retrieved: 2026-11-30
area: r7-trust
cites: [mytkowicz-2009-wrongdata, georges-2007-rigorous]
cited_by: [kalibera-2013-rigorous]
---
**Problem and contract.** Remove layout bias by randomizing code, stack and heap layout,
and re-randomizing during the run, so that one run averages many layouts and run times
become close to normal (CLT); then use t-tests / ANOVA.

**How it works.** LLVM pass plus runtime (C, C++ via dragonegg, Fortran; LLVM 3.1):
functions relocated to random addresses; random stack padding per frame; a shuffling
layer over a size-class heap; every 500 ms (default) traps are placed at function entries
and functions are moved on next call (§ 3, Fig. 3).

**Results, with their conditions.** SPEC CPU2006, 18 C/Fortran benchmarks.
- § 1: "simply changing the link order of object files can cause performance to decrease
  by as much as 57%" - stated without a figure or table in what I read.
- Fig. 5: with re-randomization, times are normal for all but three benchmarks (hmmer,
  wrf, zeusmp fail Shapiro-Wilk at 0.05) (§ 6).
- Fig. 6: "a median overhead of 6.7%, and below 40% for all benchmarks", relative to runs
  with randomized link order.
- § 6, Fig. 7 with ANOVA over 18 benchmarks: -O2 over -O1 p = 0.0898 (significant at 90%,
  not 95%); -O3 over -O2 F = 1.335, p = 0.264 - not significant.

**Limits.** LLVM 3.1 only; C++ exceptions unsupported; single-threaded programs; overhead
up to 40% changes what is measured (TLB pressure from a sparse address space); the tool
is not maintained for current toolchains (not checked here).

**Takeaways for Everygraph.**
1. Not usable for Rust today as is; do not port it. The idea that transfers: randomize the
   cheap layout factors per repetition (environment padding, ASLR left on, link or section
   order per build) so layout becomes variance in our CIs.
2. Correction to sota-measurement.md § 6: the 6.7% is a median overhead (Fig. 6), not an
   average.
3. The ANOVA result is a reminder for D-claims: an effect inside the layout noise cannot be
   called real from one build.

**Safe claims and do-not-claim.** Safe: "with layout re-randomization, -O3 over -O2 was
not significant on SPEC CPU2006 (p = 0.264, Curtsinger-Berger 2013 § 6)". Do not cite the
57% link-order figure as a measured result of this paper without its source data.

**Citation leads.** DieHard (Berger-Zorn 2006, shuffled heap); Bhatkar et al. (address
obfuscation); Coz (Curtsinger-Berger, SOSP 2015, causal profiling); lld section shuffling
options (check the current linker manual).

**Decision proposed.** reject the tool; adopt the cheap per-repetition randomization idea
(see mytkowicz-2009-wrongdata).
