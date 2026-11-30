---
id: schloegel-2024-sok-fuzzing
title: "SoK: Prudent Evaluation Practices for Fuzzing"
authors: Moritz Schloegel, Nils Bars, Nico Schiller, Lukas Bernhard, Tobias Scharnowski, Addison Crump, Arash Ale-Ebrahim, Nicolai Bissantz, Marius Muench, Thorsten Holz
year: 2024
venue: 2024 IEEE Symposium on Security and Privacy (SP), 1974–1993
doi: 10.1109/sp54263.2024.00137
record: crossref:10.1109/sp54263.2024.00137 ; arxiv:2405.10220
fulltext: https://arxiv.org/pdf/2405.10220 (author version)
local: /home/tux/graphlab/papers/r7-trust/2024-schloegel-sok-fuzzing.pdf sha256:9d51d87a7c85b626d5bb020461bc344ae33c9f4d1cc55d3807c1b3582d3da020
read: partial
read_parts: [abstract, §1, §2 (Klees et al., FuzzBench and Böhme et al. guidelines), §3.1–3.2.6 (literature analysis: reproducibility, targets, baselines, setup, metrics, statistical evaluation, Fig. 4); not read: §3.2.7 onward, §4 case studies, §5–6 revised guidelines]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-fuzzing]
cited_by: []
---
**Why this work.** Found by the citation graph (r7-trust-seeds-testing, a citer of
klees-2018-fuzzing). A 2024 check of whether Klees et al.'s rules hold in practice; it bears
on what our fuzz campaigns and E7 can claim.

**Problem and contract.** How 150 fuzzing papers (2018–2023, top security and SE venues)
evaluate their claims, and whether eight of them reproduce.

**Results, with their conditions.** (§3.2)
- 63% of papers run no statistical test; 55% use fewer than 10 trials in at least one
  experiment; 73% give no measure of uncertainty; 88% give no effect size.
- With three trials per arm, the Mann–Whitney U test can never reject at α = 5% even for
  fully separated samples (worked example, §3.2.6). "A statistical evaluation should use a
  sufficient number of trials, ideally 10 or more, and use a robust test."
- 56% run at least one 24-hour experiment; 25% do not state the cores; 5% allocate
  resources unfairly, including preprocessing time not charged to the new tool.
- Benchmarks with injected bugs (LAVA-M, CGC) are still used though considered flawed.

**Limits.** Fuzzing research, not fuzzing in CI; we did not read the case studies or the
revised guidelines (§4–6).

**Takeaways for Everygraph.**
1. E7 (output-signature corpus against the fixed corpus) needs at least 10 trials per arm,
   a rank test with an effect size (Vargha–Delaney Â12) and seeded bugs from our own
   history, not injected ones; three trials cannot show a difference.
2. Our nightly 1-hour and PR 5-minute campaigns are regression checks, not evaluations;
   report them as "no crash in this time on this corpus" only (confirms § 4.3).
3. Charge any preprocessing (corpus distillation, dictionary build) to the arm that uses it.

**Safe claims and do-not-claim.** Safe: "in 150 recent fuzzing papers, 63% ran no
statistical test and 55% used fewer than 10 trials somewhere (Schloegel et al. 2024)". Do
not cite it for the reproduction outcomes (not read).

**Citation leads.** Böhme et al. "On the reliability of coverage-based fuzzer
benchmarking" (ICSE 2022); FuzzBench; Magma; the guidelines repository
github.com/fuzz-evaluator/guidelines.

**Decision proposed.** adopt: E7's design (≥ 10 trials, rank test plus effect size).
