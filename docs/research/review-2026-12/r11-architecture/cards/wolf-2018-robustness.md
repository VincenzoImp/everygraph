---
id: wolf-2018-robustness
title: Robustness Metrics for Relational Query Execution Plans
authors: Florian Wolf, Michael Brendle, Norman May, Paul R. Willems, Kai-Uwe Sattler, Michael Grossniklaus
year: 2018
venue: PVLDB 11(11), pp. 1360–1372
doi: 10.14778/3236187.3236191
record: Crossref 10.14778/3236187.3236191
fulltext: https://kops.uni-konstanz.de/server/api/core/bitstreams/7b3bdccd-e3f8-4584-861e-ee0f43e09dd0/content (KOPS repository copy)
local: /home/tux/graphlab/papers/r11-architecture/2018-wolf-robustness-metrics.pdf sha256:4d32f41b622c051f1cb9b2bfbd155087f4cddbea68dee4755a9a5642766a0997
read: full
read_parts: [§1–§7, Defs. 1–14, Theorems 1–2, Figs. 1–12, Tables 1–2]
retrieved: 2026-11-30
area: r11-architecture
cites: [hulgeri-2002-pqo, leis-2015-optimizers, dutt-2014-bouquets]
cited_by: []
---
Found via the coordinator's citation graph (score 27, 9 seeds).

**Problem and contract.** Pick a plan that stays good when the cost model's inputs are
wrong, using only quantities available at optimization time.

**How it works.**
- A parametric cost function (PCF) is the plan's cost as a function of one uncertain
  input (a cardinality or a selectivity on one edge) (Def. 5).
- Three metrics (§4): the sum over edges of the PCF's slope at the estimate, weighted by
  how error-prone the edge is (cardinality-slope); the same against selectivity
  (selectivity-slope, weights by the edge's maximum output); the integral of the PCF
  between a lower and an upper bound (cardinality-integral, which trades cost against
  robustness).
- Three consistency requirements for any robustness metric (§3): the chosen plan's error
  factor beats the estimated optimum's; it dominates the candidates; the metric bounds the
  error factor from above.
- Selection (§5): enumerate the k cheapest plans (k = 500), keep those within λ = 1.2 of
  the estimated optimum for the slope metrics, and run the one with the smallest metric.

**Results, with their conditions.** Own dynamic-programming join optimizer and
main-memory engine, 2-socket Xeon E5-2660 v3, median of 101 runs. Join Order Benchmark
(31 pure join queries, movie id limited to 100,000): best speedup 1.47 (slope) and 1.83
(selectivity-slope and integral); worst regressions 2.98 (one query) and 1.52 (§6.1,
Fig. 9). The chosen plan reduces the cost error factor in 29–30 of 31 queries (Fig. 10).
Synthetic chain, cycle, snowflake and random 10-table joins: better total time than the
estimated optimum for all three metrics. Optimization overhead small relative to
execution (Table 1).

**Limits.** Join order under cardinality errors only; one optimizer and engine; the edge
weights (1 for m:n joins, 0 otherwise) are set by hand; regressions exist.

**Takeaways for Everygraph.**
- Our planner has exact sizes but uncertain *rates* (per-entry cost, drive rate, CPU cost
  per byte; synthesis § 2.3). The same method transfers with the rate as the parameter:
  among plans within λ of the estimated best (λ = 1.2 here, as in "cost-stable plans"),
  prefer the one whose estimated time is least sensitive to the uncertain rate. Example:
  between a plan that needs the drive at 7 GB/s and one that does not, prefer the second
  when their estimates are close. This is AniPQO's "one plan within a few percent over a
  wide interval" (`hulgeri-2003-anipqo`) made computable from one plan.
- The three consistency requirements give E1 (the planner sweep) a precise pass/fail
  form once E3 gives measured times.
- Where: `planner/mod.rs` choice of threads, tier and regime; `document.rs` could print
  the slope as "sensitivity to drive rate". Cost: small (the cost arms are closed-form, so
  the slope is a derivative). Licence: idea. Alternative: always take the estimated
  optimum (today).
- Test: E1 with the drive rate swept ±50%; count plans whose choice flips and the worst
  regret of the λ-robust choice against the estimated optimum.

**Safe claims and do-not-claim.** Safe: "slope- and integral-based robustness metrics,
computed at optimization time, chose plans with smaller cost error than the estimated
optimum in most JOB queries (Wolf et al. 2018)." Do not claim they never regress
(worst 2.98× on one query).

**Citation leads.** Abhirama et al., "On the stability of plan costs and the costs of plan
stability" (PVLDB 2010, cost-stable plans, λ = 1.2); Babcock–Chaudhuri 2005 and Babu
et al. 2005 (both missing.md).

**Decision proposed.** adopt as a tie-break rule inside the planner's grid search, and as
the form of E1's assertions. Low priority before 0.1.
