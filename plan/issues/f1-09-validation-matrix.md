---
title: Validation-matrix harness: guarantees in every cell, regret and gaps recorded
milestone: F1 · Foundations
labels: type:infra, area:bench, P0, risk:medium, size:L
---
**Goal.** A harness runs the validation matrix of REPORT § 8: graph families × sizes × budgets × machine shapes × operations. In every cell it checks the guarantees and records the comparisons. No default is accepted without it.

**Context**
- Almost every ratio of the review comes from four symmetric social graphs and one host. Nothing was measured on a web graph, a slow drive, NUMA, macOS or Windows, or above 2^27 nodes in the product (REPORT § 1 item 10; `docs/research/review-2026-12/coherence.md` § 4).
- The time model failed out of sample because it was calibrated and judged on the same graphs (r11 E3). The rule: name the calibration subset before the run, validate on the rest (REPORT § 8.1).
- The owner's rule: no numeric targets. The matrix checks guarantees and records comparisons (REPORT § 8.2).
- The runner probe ran PageRank and WCC on five machines from free GitHub runners and found the same hash everywhere and peaks under the estimate (`docs/research/review-2026-12/r11-architecture/experiments/runner-probe.md`). Its scripts are the seed of the runner side.
- The harness exists (`crates/everygraph-bench`, `bench/specs/`); datasets come from {{#m1-10-graph-families}}; synthetic graphs from the oracle's generators (`crates/everygraph-oracle/src/generators.rs`).

**Design.** REPORT § 8.1–8.3.
- **Axes.** Families: social/skewed, web in crawl order, road, bipartite, citation/DAG, natural weights, Kronecker/R-MAT with swept skew, uniform random, lattice and path, many components with none giant. Sizes: 10^3–10^5 edges, 10^6–10^7, 10^8, 10^9, above 2^27 nodes (2^29-node path and uniform, graph500-30 when {{#m8-11-graphalytics-eligibility}} has it). Budgets: estimates at 1% steps from the smallest feasible budget to 2× the in-memory need; about 8 measured points that include both sides of every switch; plus 2, 4, 8 and 16 GiB.
- **Guarantees, in every cell:** no OOM under `MemoryMax` = budget plus the headroom of {{#m2-19-allocator-policy}}; each refusal names a smallest budget, which then runs; the same bits for deterministic operations across budgets, thread counts, read modes and machine shapes; estimates monotone in the budget; a view never above its parent.
- **Recorded, in every cell:** the chosen plan's time against the best forced plan (regret, an in-job ratio), steps across neighbouring budgets, and the gap to the best known implementation like for like (`bench/specs/references.toml`). A large regret or step becomes an issue with its cause, not a failed bar.
- **Machine shapes:** this host restricted (thread count, `CPUQuota`, `MemoryMax`); a slow drive through a rate limiter in the read path (a lab-only wrapper of `ByteSource`); free GitHub-hosted runners on a schedule within the free quota: Linux x86-64, Linux arm64 where free for public repositories, macOS arm64 (16 KiB pages), Windows. No self-hosted runner. On runners only counts, peaks, bits, refusals, in-job ratios and measured rates are used, never absolute times.
- **The owner's laptop:** a probe-and-run script under `tools/` that runs the runner subset and writes one result file, for the owner to run (REPORT § 10 item 2).
- **Subsets:** the calibration subset and the validation subset are named in a file before any run; the F1 exit uses the validation subset.
- A fixed constant (segment, block, window, grain, default budget share) is accepted only where its result is flat across the matrix; the harness reports each constant's sweep.

**Acceptance criteria**
- [ ] One command runs a named subset and writes result rows with each guarantee checked and each comparison recorded
- [ ] The calibration and validation subsets are committed before their first run
- [ ] Scheduled workflows on the free runners run the runner subset and upload results; each fits the free quota (minutes recorded)
- [ ] The rate limiter reproduces a slow drive: bytes counted equal, measured read rate equal to the limit within its error (a test)
- [ ] The laptop script exists, is documented, and was run once on this host
- [ ] A report command prints guarantees per cell and the regret, step and gap tables
- [ ] The validation matrix ADR (written with the review) cites the harness

**Depends on** {{#m1-10-graph-families}}
