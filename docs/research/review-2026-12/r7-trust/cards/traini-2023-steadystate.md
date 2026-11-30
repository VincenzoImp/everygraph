---
id: traini-2023-steadystate
title: "Towards effective assessment of steady state performance in Java software: are we there yet?"
authors: Luca Traini, Vittorio Cortellessa, Daniele Di Pompeo, Michele Tucci
year: 2023
venue: Empirical Software Engineering 28(1), article 13 (online Nov 2022). Not IEEE TSE as the task brief says.
doi: 10.1007/s10664-022-10247-x
record: crossref:10.1007/s10664-022-10247-x (arxiv:2209.15369 v2)
fulltext: https://arxiv.org/abs/2209.15369 (v2, accepted version)
local: /home/tux/graphlab/papers/r7-trust/2022-traini-steadystate.pdf sha256:04a8f4845aa893e7456c456fc9c16539e82da9b967275a0592d0148bd8952daa
read: partial
read_parts: [abstract, §1, §3 (RQ1-RQ4 design), §5.1 RQ1 results, §5.2-5.3 summaries and the numbers quoted below; §4 data collection and §5.4-5.5 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [barrett-2017-warmup, kalibera-2013-rigorous, laaber-2019-microbenchmarking]
cited_by: []
---
**Problem and contract.** Do JMH microbenchmarks reach steady state, and do developers'
warm-up settings (or JMH dynamic reconfiguration) pick its start well? 586 benchmarks from
30 Java systems, 10 forks each (5,860 time series). Steady state found per fork with
Barrett's changepoint method (PELT).

**Results, with their conditions.**
- § 5.1, Fig. 6: 89.1% of forks reach steady state (69% JCTools to 98.9% cantaloupe); no
  benchmark has all forks non-steady; 43.5% of benchmarks are inconsistent (mixed forks);
  per system, steady benchmarks range 20% (JCTools) to 95% (rdf4j).
- § 5.3 (RQ3): developer settings overestimate warm-up in 48% of forks (median error 33 s)
  and underestimate it in 32%; 57% of underestimated forks give potentially misleading
  results (RPD >= 5% per the text).
- § 5.2, Fig. 12: more forks (processes) reduce the deviation caused by non-steady forks.

**Limits.** JIT warm-up; microbenchmarks of seconds; steady state defined by one detector.

**Takeaways for Everygraph.** Our Rust kernels have no JIT, but they do warm up (page
cache, allocator, thread pool, drive state). The JVM findings do not transfer directly;
the method does: record every in-process iteration and check, once per case, that the
counted ones are steady (no changepoint at the start), rather than trusting `warmup = 1`.
More processes rather than more iterations is the cheaper fix (Fig. 12; Kalibera-Jones).

**Safe claims and do-not-claim.** Safe: "43.5% of 586 JMH benchmarks had forks with mixed
steady-state behaviour (Traini et al. 2023)". Do not apply its warm-up numbers to AOT code.

**Citation leads.** Traini et al. 2024, AI-driven Java performance testing (arXiv
2408.05100, ASE 2024 per the search snippet); arXiv 2506.04204 (kernel-based steady-state
detection); arXiv 2611.16566 (recommending steady-state detectors, 2026); Laaber et al.
(dynamic reconfiguration).

**Decision proposed.** monitor; adopt only the one-time steady-state check per case.
