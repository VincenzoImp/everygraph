---
id: chen-2016-robust
title: Robust benchmarking in noisy environments
authors: Jiahao Chen, Jarrett Revels
year: 2016
venue: arXiv preprint (cs.PF), 15 Aug 2016; no later version or journal reference in the arXiv record
arxiv: 1608.04295
record: arxiv:1608.04295
fulltext: https://arxiv.org/abs/1608.04295 (v1)
local: /home/tux/graphlab/papers/measurement/2016-chen-robust-benchmarking.pdf sha256:bff7960511b9bb113618cddfd61917a671aaa05ce16ee08413a06729dd393965
read: partial
read_parts: [abstract, §I-III (delay model, eq. 5-9, justification of the minimum, Fig. 2-4), §IV (Alg. 1, oracle function, Fig. 5), §V conclusion and benchmark list]
retrieved: 2026-11-30
area: r7-trust
cites: [barrett-2017-warmup, mytkowicz-2009-wrongdata]
cited_by: []
---
**Problem and contract.** Timing of short (ns-us) benchmarks under timer error and OS
jitter, for Julia's CI (BenchmarkTools). Model (§ III): measured time = true time + a sum
of non-negative delays; so noise only adds. Footnote 2: effects that speed a program up,
"such as frequency scaling", are assumed controlled (performance power profile).

**How it works.** Alg. 1 picks, per benchmark, the number of executions per measurement
(an "oracle" lookup table tuned so that the minimum converges), then repeats measurements
and uses the minimum as the location estimate (§ IV). Justification: under the additive
model the minimum is the least-biased estimator; its distribution across trials is
unimodal while the mean and median can be multi-modal (Fig. 3-4).

**Results, with their conditions.** Julia micro-benchmarks (sumindex, etc.); no CPU,
memory or OS is named in the text I read. Julia's CI ran > 1,300 benchmarks and caught
"dozens of serious performance regressions", defined as "a 30% or greater increase in a
benchmark's minimum execution time" (§ V).

**Limits.** Additive-delay model excludes boost, SMT and frequency coupling (which speed up
or slow down), multithreaded scheduling, and layout effects (a bias in every run, not a
delay); 30% is a coarse gate; no false-alarm rate reported; not peer reviewed.

**Takeaways for Everygraph.** The report shows median [x(j), x(n+1-j)]; at n = 6 the low end
is the minimum. That is enough; never gate on the minimum. Our kernels run seconds on 16 threads with turbo on: the
additive model does not hold, and the minimum is the run with the most favourable boost
and layout. Their 30% Julia threshold is a reminder that coarse gates are what min-based CI
systems can afford.

**Safe claims and do-not-claim.** Safe: "for short single-threaded benchmarks under an
additive-noise model, the minimum is a robust estimator (Chen-Revels 2016)". Do not cite it
as support for minimum-based comparisons of parallel kernels.

**Citation leads.** BenchmarkTools.jl documentation; Nanosoldier (Julia CI bot); Tsafrir
2007 (interrupt overhead).

**Decision proposed.** reject as a decision statistic; keep the minimum as a displayed
column.
