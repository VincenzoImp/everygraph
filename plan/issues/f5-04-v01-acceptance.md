---
title: v0.1 acceptance on the validation matrix and the owner's end-to-end cases
milestone: F5 · Packages and v0.1 launch
labels: type:experiment, area:bench, P0, risk:medium, size:M, later
---
**Goal.** Show, with result files, that the release candidate meets the exit criteria of 0.1 (REPORT § 9.1): the guarantees hold on every machine shape we can reach, and the owner's 0.1 works end to end.

**Context**
- The validation matrix and its harness are built in F1 ({{#f1-09-validation-matrix}}): graph families × sizes × budgets × machine shapes (REPORT § 8.1, § 8.3). F2–F4 use it per kernel. This issue runs it once on the release candidate, for every 0.1 operation and for the map.
- REPORT § 8.2: there are no numeric targets. Guarantees, in every cell: no OOM, and every refusal names a smallest budget that then runs; the same bits for deterministic operations on every machine, budget and thread count; memory estimates monotone in the budget; a view never needs more than its parent. Recorded, in every cell: regret (the chosen plan's time against the best measured alternative), steps across budgets, and the gap to the best known implementation.
- Machine shapes: this host restricted (threads, `CPUQuota`, `MemoryMax`); a lab rate limiter for a slow drive; free GitHub runners for Linux x86-64 and arm64, macOS arm64 (16 KiB pages) and Windows. On runners only counts, peaks, bits, refusals, in-job regret ratios and the rates each run measured are used, never absolute times (REPORT § 8.3).

**Design**
- Production practice: DuckDB and Polars gate releases on their full test and benchmark matrix, run on the release candidate, not on the last feature branch.
- Use the validation subset that {{#f1-09-validation-matrix}} names, with the calibration subset kept apart.
- End-to-end cases, each a script under `bench/` with a result file:
  1. a file becomes a graph (text, gzip, Parquet) on this host under a budget;
  2. every 0.1 operation on a graph of more than 2^27 nodes (the path and uniform graphs of 2^29 nodes, REPORT § 5.1 r8 E1);
  3. deterministic communities on Friendster under a budget smaller than the in-memory need;
  4. the map of a 10^9-edge graph built under a budget, opened from a static URL in a headless browser.
- The certificates of the oracle run against r7 E3's ten wrong outputs; the paired-round gate runs on a benchmark change.

**Acceptance criteria**
- [ ] A result file per machine shape under `bench/results/matrix/` with every cell's guarantees (pass or a finding with an issue) and its recorded regret, steps and gaps.
- [ ] The four end-to-end cases pass on this host; their result files are linked from the epic.
- [ ] The certificates reject all ten wrong outputs of r7 E3 (test name in the PR).
- [ ] Every finding has an open issue or is fixed before {{#m8-08-release}}.
- [ ] The ten user stories of `docs/api-sketch.md` § 1 run their 0.1 steps as written, through the command line and Python, each a script with its output checked (the sketch named #81, now 0.2, as their acceptance test; the steps the sketch marks 0.2 run in {{#m7-10-tutorials}}) (2026-12-06)
- [ ] The test hooks of `docs/ux-contract.md` § 8 that no open 0.1 issue holds (their owners #98 and #81 are closed or 0.2): golden transcripts of every surface in four renderings at widths 80 and 60 (S-6 – S-9, W-1 – W-6, G-14); the same bytes under two locales (S-5); every command complete with standard input closed (S-4, P-4); the exit-status table (§ 6.4, M-11); the lints of the catalogue (T-2 – T-5, T-7, T-8). Each runs in CI (2026-12-06)
- [ ] Each operation's stability tier rests on the gates of ADR 0032 (an oracle or metamorphic relation, a certificate where one exists, the determinism grid, a mutation audit, a recorded like-for-like comparison): `pagerank`, `components`, `kcore`, `bfs` and `degrees` are marked `stable` today (`Sheet::STABLE`) without that evidence; each gets it, or goes back to `experimental`, before {{#f5-02-api-stability}} freezes the names (2026-12-06)

**Depends on** {{#f1-09-validation-matrix}}, {{#f5-01-python-core}}, {{#f5-06-rust-embedding-api}}, {{#m8-12-cli-rest}}, {{#f4-04-map-entry-points}}, {{#m4-04-ooc-leiden}}, {{#m5-09-static-export}}, {{#f0-11-close}}, {{#f1-12-close}}, {{#f2-99-close}}, {{#f3-99-close}}, {{#f4-99-close}}
