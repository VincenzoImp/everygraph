---
id: abedi-2017-rmit
title: Conducting repeatable experiments in highly variable cloud computing environments
authors: Ali Abedi, Tim Brecht
year: 2017
venue: ICPE '17 (8th ACM/SPEC International Conference on Performance Engineering), pp. 287-292
doi: 10.1145/3030207.3030229
record: crossref:10.1145/3030207.3030229 (s2:71662b0b173e160f4f994461552b65a3eace2f83)
fulltext: local copy from the earlier review (sota-measurement.md row 4); ACM PDF: https://dl.acm.org/doi/pdf/10.1145/3030207.3030229 (not fetched by script)
local: /home/tux/graphlab/papers/measurement/2017-abedi-rmit.pdf sha256:3c0bae161d5d48d0705cc4ffad04cb41d33d245646324d14bda2d85c10a94182
read: full
read_parts: [§1-5 (short paper), Table 2-3, Fig. 1, 3-7]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [laaber-2019-microbenchmarking, duplyakin-2023-ordering, bulej-2020-duet]
---
**Problem and contract.** Which trial order lets two alternatives be compared on a host
whose speed changes over time? Four designs (Fig. 1): single trial; multiple consecutive
trials (MCT: all of A, then all of B); multiple interleaved trials (MIT: ABAB rounds);
randomized multiple interleaved trials (RMIT: a new random order in each round).

**How it works.** No new runs. They replay 30-day hourly traces of Ubench (CPU, memory),
Bonnie++ (disk) and network benchmarks on EC2 small and large instances (US, EU) from
Schad et al. (2010). A and B are two labels on the same trace, so any significant
difference is false. An experiment = 20 trials per alternative; comparison = non-overlap
of 95% CIs of the means. RFE = share of flawed experiments.

**Results, with their conditions.**
- Survey: of 9 SoCC'16 papers on public clouds, 7 use a single trial and 4 MCT (§ 2).
- Single trial: consecutive hourly trials differ by > 50% in every trace; memory has 17%
  of consecutive pairs > 20% apart (Fig. 3).
- MCT (Table 3): RFE >= 4% for all but two disk traces; CPU small US RFE 10.2% and a
  maximum false difference of 37.8% ("a system is 37.8% better than itself"). Azure
  network trace: RFE 14.3%, max 16.6%.
- MIT fails when the disturbance has a period that matches the trial alternation (Fig.
  6-7: odd trials slower); RMIT gave no non-overlapping CIs on the same traces (Fig. 4c,
  5c, 6c).

**Limits.** Trace replay, not live runs; 2010 EC2; one trial per hour; mean with t-CIs and
the overlap test; RMIT's success is shown on a few traces, with no rate for RMIT in a table.
A short paper.

**Takeaways for Everygraph.**
1. Our `run --interleave` (crates/everygraph-bench/src/harness/run.rs, `schedule`) shuffles
   odd rounds and reverses each even round (A B | B A). That is a counterbalanced variant
   of RMIT: it cancels linear drift inside a pair of rounds, but the order of round 2k is
   fixed by round 2k-1, so a disturbance with a period of two rounds can still align with
   it. Low risk; note it in the README and the bootstrap's i.i.d. assumption (pairs of
   rounds are not independent draws).
2. The default (no `--interleave`) is MCT. Every official comparison and gate should use
   interleaved rounds; m3-26 already requires that for cross-tool ratios.
3. Cheapest test: the m3-26 experiment (kernels-orkut and ingest-text, consecutive vs
   interleaved, n = 10, same window).

**Safe claims and do-not-claim.** Safe: "consecutive trials reported up to 37.8% between
identical alternatives in replayed EC2 traces (Abedi-Brecht 2017, Table 3)". Do not say
37.8% of comparisons were wrong (RFE was 4-14%), or that RMIT was proven on bare metal.

**Citation leads.** Schad, Dittrich, Quiane-Ruiz, "Runtime measurements in the cloud",
PVLDB 2010; Abedi-Brecht's earlier wireless-network RMIT work (cited as their prior paper);
Leitner-Cito 2016 (TOIT, cloud performance variability).

**Decision proposed.** adopt (built); make interleaving the default for official
comparisons.
