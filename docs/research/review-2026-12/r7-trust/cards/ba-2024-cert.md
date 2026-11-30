---
id: ba-2024-cert
title: "CERT: Finding Performance Issues in Database Systems Through the Lens of Cardinality Estimation"
authors: Jinsheng Ba, Manuel Rigger
year: 2024
venue: ICSE 2024
doi: 10.1145/3597503.3639076
arxiv: 2306.00355
record: arxiv:2306.00355 (v3); s2 match by title
fulltext: https://arxiv.org/pdf/2306.00355
local: /home/tux/graphlab/papers/r7-trust/2024-ba-cert.pdf sha256:74371600f77190fe00077f95b450ce81e729bd6d2f56b8c2eecb085bce204f4d
read: full
read_parts: [abstract, §1–2 (motivational study, Table 1), §3 (rules, Table 2), §4 Q1–Q4 (Tables 3–5), §5–6]
retrieved: 2026-11-30
area: r7-trust
cites: [liu-2022-amoeba, rigger-2020-tlp]
cited_by: []
---
**Problem and contract.** Performance bugs in a query optimizer have no ground truth: no
one knows the "right" run time. CERT tests the optimizer's cardinality estimates instead
of run times. Property: if a query Q′ is more restrictive than Q (INNER JOIN instead of
LEFT JOIN, an added WHERE, DISTINCT added), then EstCard(Q′) ≤ EstCard(Q)
("cardinality restriction monotonicity"). A violation flags a likely performance issue.

**How it works.** SQLancer generates a database and a query; 12 rewrite rules (Table 2)
derive a more restrictive query; both go through `EXPLAIN`; the estimated row counts are
compared. Queries are never executed, so the check is immune to timing noise and runs at
high throughput. Bug reports are minimized by delta debugging that keeps the violation.

**Results, with their conditions.** MySQL, TiDB, CockroachDB: 13 unique issues, 11
confirmed or fixed (85%), 0 reported as false alarms (Table 4, § 4 Q1). Fixes of two
issues sped up a test query by 20% and 17% (ten runs each; small, own test case).
Throughput: 714.54 test cases/s against AMOEBA's 1.85 on CockroachDB, mean of 10
one-hour runs ("386×"; the authors say the two find different issues, so the ratio is not
a like-for-like comparison). AMOEBA's own CockroachDB reports: 25 issues, 6 confirmed or
fixed (24%) — as cited by CERT (Table 4), not checked in AMOEBA's paper.

**Limits.** Monotonicity is a heuristic: an implementation may legally break it (the
authors excluded rules they found to give false alarms, § 3). Only estimates are tested,
not the plan choice or the run time. Small DBs and short campaigns; no recall measure.

**Takeaways for Everygraph.**
1. **A planner monotonicity oracle (new for us).** Our planner (`everygraph-kernels/src/
   planner/`) produces estimates without running: peak memory, bytes read, passes,
   estimated time. Monotone relations that must hold: (a) more budget never increases
   estimated bytes read or estimated time, and never turns a "fits" plan into a refusal;
   (b) a view (subset of nodes or edges) never needs more memory or I/O than its parent
   for the same kernel and budget; (c) more threads never increase the estimated peak
   beyond the per-thread terms. Run them over a grid of budgets (every 256 MiB from 1 to
   64 GiB) on generated graph shapes. Where it goes: a new test family in
   `crates/everygraph-memtest` or the planner tests; the owner's "no cliff at 63 vs 64 GiB"
   question (QUESTIONS.md) becomes a checked property at the estimate level. Conditions:
   only cliffs that the cost model itself predicts; cliffs from the real machine need run
   time checks (below). Cost: about 150 lines of test code, seconds in CI; no noise.
   Cheapest falsifiable test: sweep the budget for PageRank and WCC on Friendster's
   planned sizes and list every budget where the estimate jumps by more than 1.5×
   between two adjacent budgets; each jump is either explained (a regime switch) or a bug.
2. **Estimated vs actual.** CERT trusts no run time. For ours, keep the run-time check
   (estimate vs measured bytes and peak, P-9) separate and nightly; the estimate-only check
   goes in every pull request.

**Safe claims and do-not-claim.** Safe: "an estimate-only monotonicity check found
optimizer issues without running queries, with no reported false alarms in 13 reports on
three DBMSs." Do not claim it finds all performance bugs, or that a monotone cost model
has no cliffs at run time.

**Citation leads.** AMOEBA (Liu et al. ICSE 2022, DOI 10.1145/3510003.3510093; closed copy);
APOLLO (Jung et al. PVLDB 2019, performance regressions across versions); Leis et al.
"How good are query optimizers, really?" (PVLDB 2015); SQLancer; Ba & Rigger's later work
on query plans ("Testing database engines via query plan guidance", ICSE 2023).

**Decision proposed.** experiment — build the planner monotonicity check; it is cheap,
noise-free, and directly answers the cliff question at the estimate level.
