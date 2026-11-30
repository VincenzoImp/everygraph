---
id: klees-2018-fuzzing
title: Evaluating Fuzz Testing
authors: George Klees, Andrew Ruef, Benji Cooper, Shiyi Wei, Michael Hicks
year: 2018
venue: CCS 2018, 2123-2138
doi: 10.1145/3243734.3243804
record: crossref:10.1145/3243734.3243804 (arxiv:1808.09700)
fulltext: https://arxiv.org/abs/1808.09700 (v2; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2018-klees-evaluating-fuzz.pdf sha256:c81da4dfe2bf814e3121097f87ad478f5fde2d38bf44d4966fe882f53cef0acb
read: partial
read_parts: [abstract, §1, §3 (survey, Table 1 legend), §4 (statistics, Figs 2-3), §7 (ground truth, cxxfilt), §9 conclusions; §5-6, §8 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ba-2024-dqp]
---
**Problem and contract.** What experimental setup makes a claim "fuzzer A beats fuzzer B"
trustworthy? Survey of 32 fuzzing papers, plus experiments with AFL 2.43b vs AFLFast on nm,
objdump, cxxfilt, gif2png, FFmpeg; 24 h per trial, mostly 30 trials per configuration (§3).

**How it works.** Re-runs the common setups and shows how each shortcut changes the
conclusion: single runs, no statistical test, short timeouts, one seed choice, "unique
crashes" instead of bugs, hand-picked targets.

**Results, with their conditions.**
- Every one of the 32 evaluations lacked something (§1, §9).
- Variance: on nm one AFL run found ~1,200 crashing inputs and one AFLFast run ~800, while the
  medians of 30 runs were ~400 vs ~1,250 (§1). Mann-Whitney U and Â12 recommended (§4).
- Timeouts: with an empty seed, AFL had 0 crashes on gif2png at 13 h vs ~40 for AFLFast; at
  24 h 39 vs 52 (§1).
- Seeds: AFLFast found > 1,000 crashes on nm from an empty seed, 24 from a small non-empty
  seed (§1).
- Ground truth on cxxfilt: 57,142 "unique" crashes by AFL coverage profile were fixed by 9
  patches; stack hashes over-count (~46 per bug) and wrongly merge 16% of hashes; in 5 cases
  de-duplication would have hidden a bug (§1, §7).
- Recommendations: multiple trials and a test; ground-truth bug counts; several seeds;
  ≥ 24 h; a diverse benchmark with known bugs (§9).

**Limits.** Two fuzzers, five programs, one ground-truth study (cxxfilt); the authors say the
benchmark question is open. Recommendations are for *comparisons*, not for regression gates.

**Takeaways for Everygraph.**
1. *What fuzzing results can claim (decision 4).* Our CI fuzzing (`ci.yml` replay and 5-min PR
   runs, `fuzz.yml` 1 h nightly per target) can claim only: "these inputs and their
   descendants did not crash or trip an assertion in this time". It cannot claim absence of
   bugs, coverage of the format, or that one target/strategy is better than another. The
   header of `fuzz.yml` already says this. Keep that wording in release notes and SECURITY.md.
2. *Count bugs, not crashes.* If a nightly run reports many crashes, group by the fix that
   removes them (as §7 did), never by stack hash alone.
3. *Canaries are still missing.* To know the nightly run can find anything, keep 2-3 canary
   bugs behind a test-only cfg (a re-introduced codec off-by-one; a declared-length
   pre-allocation in a reader) and measure time-to-detect over ≥ 10 nightly trials; report the
   median and range, not one run. Where: `tools/fuzz.sh`, a weekly job. Cost: CI minutes on
   free runners; ~1 h per canary per trial.
4. *Any comparison we publish* (e.g. "structure-aware target finds X faster") needs ≥ 10-30
   trials, a Mann-Whitney test and canaries as ground truth. Otherwise do not publish it.

**Safe claims and do-not-claim.** Safe: "single fuzzing runs and crash de-duplication
heuristics can reverse conclusions (Klees et al. 2018)". Do not say "fuzzed for N hours
without crashes" implies robustness, or that 57,142:9 is a typical ratio.

**Citation leads.** Magma (Hazimeh et al. 2020) and FuzzBench (Metzman et al. 2021) as ground
truth benchmarks (from memory, verify); Böhme et al. on fuzzing as statistical estimation
(residual risk; verify); Schloegel et al. 2024 "SoK: Prudent evaluation practices for fuzzing"
(S&P 2024, from memory, verify) - a newer re-check of Klees' rules.

**Decision proposed.** adopt (claim wording, canaries with time-to-detect); reject publishing
fuzzer comparisons without the full protocol.
