---
title: Test audit of the product crates: mutants, property and oracle tests, tests where they belong
milestone: F0 · Rework to the new design
labels: type:infra, area:foundations, P0, risk:low, size:L
---
**Goal.** Every test in the product crates that F1 does not rewrite (core, io, format, ingest) can fail. Tests that no mutation can make fail are rewritten or removed. Lists of hand-written cases that check one property become one property or oracle test. Tests live where CLAUDE.md § 6 says.

**Context**
- Test lines today (`tests/` + in-source `tests.rs`, `wc -l` at `45aa0d7c`): format 5,610 + 403; kernels 5,454 + 812; community 4,250 + 452; ingest 890 + 3,101; query 2,195; CLI 1,962; io 1,646; map 1,573; core 168 + 1,475.
- The mutation tooling exists (`tools/mutants.sh`, `.github/workflows/mutants.yml`, CONTRIBUTING.md "Mutation testing"; built by {{#m3-17-cargo-mutants}}). No product crate has had a full audit; the M2 cleanup ({{#m2-31-cleanup-audit}}) planned one for core, format, io and ingest and did not run it.
- REPORT § 6.13 (Tests: "many hand-written cases" → "oracle, metamorphic and property tests; mutation audit removes tests that check nothing"); § 9.1 F0: "with the tests moved to the oracle and property style".
- The oracle's checkers accepted 10 of 10 wrong outputs (r7 E3, `docs/research/review-2026-12/r7-trust/experiments/e3.md`). Certificates that fix that are {{#m3-16-metamorphic-oracle}}'s; this issue does not add new oracles.

**Scope.** Core, io, format and ingest. Kernels, community, the CLI and Python are rewritten in F1 (the registry, the planner, the CLI and Python derived from the registry), so their audit is the mutation audit of the F1 close ({{#f1-12-close}}); map and query are audited at the close of the milestone that changes them. Ingest's `ids/` is audited by {{#f0-07-ingest-ids}} when it lands.

**Design.** Per crate in scope, after the F0 rework of its code:
1. Run `cargo mutants` (`tools/mutants.sh crate CRATE`, or `gh workflow run mutants.yml -f package=CRATE`). Keep each run's `missed.txt`. The py crate's tests are Python (`crates/everygraph-py/tests/`), which cargo-mutants does not run: its audit runs them as the test command, or records why it is skipped.
2. Every surviving mutant: killed by a new or changed test, or explained in the pull request (equivalent mutant, unreachable code to delete).
3. A test that no mutant makes fail is rewritten to check something, or removed.
4. A run of hand-written cases that checks one property becomes one `proptest` or one oracle comparison, where that is shorter and checks more.
5. Tests of public behaviour move to `tests/`; in-source test modules keep only private helpers. Shared helpers (byte generators, temporary files, child-process runners) live once, in a `tests/support` module or a dev-only crate.

One pull request per crate or a few crates together. Tools (bench, oracle plumbing, memtest) are out of scope.

**Acceptance criteria**
- [ ] For core, io, format and ingest (without `ids/`): the `missed.txt` of each run, each surviving mutant killed or explained
- [ ] Test lines per crate before and after; tests removed and added, with the reason for each removal
- [ ] No in-source test module above about 150 lines; no test helper defined twice (`rg` evidence in the pull request)
- [ ] CI time of the pull-request workflow before and after (`gh run view`)

**Depends on** {{#f0-02-one-node-array}}, {{#f0-06-block-cache}}

**Left after the survivors' audit (2026-12).** Every missed mutant of core, io, format and ingest is killed or explained in PR #604 (its table and the four `missed.txt`). The list of real gaps (behaviour no test checks yet, by crate, file and function) moved to {{#f1-29-verifier-and-resume-checks-tested}}; the mutants that lower a reservation are {{#f1-28-reservations-against-counting-allocator}}'s.
