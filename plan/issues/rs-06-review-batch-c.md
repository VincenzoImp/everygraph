---
title: Review batch C: generality runs, Leiden schedule experiment r3 E1, Icebug against ours
milestone: Research
labels: type:experiment, area:engine, P0, risk:medium, size:L
---
**Goal.** The last experiments of the review of 2026-12 run, are written up, and fill REPORT § 5.2. Their results decide the Leiden schedule ({{#f3-02-leiden-schedule}}) and say which mechanisms of the review hold beyond four social graphs and one host.

**Context**
- REPORT § 5.2 is a placeholder until this batch ends; §§ 6.11, 9 and 11 name the decisions its rows gate. The batch is running in its own worktree (branch `research/r11-architecture-g1-generality`).
- Nearly every ratio of the review comes from four symmetric social graphs on one host (`docs/research/review-2026-12/coherence.md` § 4).
- Deterministic Leiden reads 305–331 GB at 8 GiB on Friendster, about 70% of it from per-node refinement draws; the remedy (option B) has no source and no run (REPORT § 1, `r3-communities/synthesis.md` § 2, § 5).
- Our PageRank lead over NetworKit covers one graph and one host, with NetworKit called from Python; Icebug is not measured (REPORT § 4, `r6-systems/synthesis.md` § 6, E-r6-1).

**Design.** Three experiments, each exploratory (CLAUDE.md § 3), interleaved, under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`:
1. **G1, generality.** The key experiments (r1 P1, r11 E2, E3, C17, r5 E1) repeated on web, road and synthetic graphs, at 4 threads and through a slow-drive limiter. For each mechanism: holds everywhere, flips, and which count predicts the flip. Write-up: `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md`, raw outputs in `g1/` beside it.
2. **r3 E1, the Leiden schedule.** E-entry blocks with E ∈ {2^10, 2^12, 2^14}, options A and B, with and without swap prevention, on lj, orkut, roadNet-CA, web-google and twitter-sym; 7 seeds; 1 and 3 iterations; 16 threads; Q, sweeps, capped levels, refined community count, the hash at 1, 4 and 16 threads; a phase profile of today's rule against the fast mode (`r3-communities/synthesis.md` § 5, row E1). Write-up: `docs/research/review-2026-12/r3-communities/experiments/e1.md`.
3. **r6 E-r6-1, Icebug.** Icebug's wheel on orkut and Friendster through `Graph.fromCSR` on a u64 export of our raw CSR: PageRank (20 iterations, f64), WCC, k-core, parallel Leiden; 1 and 16 threads; interleaved with ours; outputs validated (`r6-systems/synthesis.md` § 6). Write-up: `docs/research/review-2026-12/r6-systems/experiments/e-r6-1.md`.

Lab code stays in the experiment's branch or under `lab/`; nothing enters product code.

**Acceptance criteria**
- [ ] The three write-ups exist at the paths above, each number with its command, label and case
- [ ] REPORT § 5.2 holds one row per experiment (question, result, decision, generality) in the form of § 5.1, and the placeholder is gone
- [ ] Each decision the rows gate is written into the issue it changes ({{#f3-02-leiden-schedule}}, and any other the rows name)

**Depends on** no other issue.
