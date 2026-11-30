---
id: babcock-2005-robust
title: "Towards a Robust Query Optimizer: A Principled and Practical Approach"
authors: Brian Babcock, Surajit Chaudhuri
year: 2005
venue: SIGMOD 2005, pp. 119–130
doi: 10.1145/1066157.1066172
record: Crossref 10.1145/1066157.1066172
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2005-babcock-robust.pdf sha256:297863ee356289b1aac17103cfe7b7c937a38a94db87eca5842444e6f7878468
read: full
read_parts: [§1–§7, Figs. 1–12]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
**Problem and contract.** Optimizers treat estimates as exact. Choose plans with the
uncertainty in view, and let the user choose between speed on average and predictability.

**How it works.**
- Selectivity is a probability distribution, from a precomputed uniform sample (500 tuples,
  join synopses) and Bayes' rule with Jeffreys' prior: k of n matches gives
  Beta(k + ½, n − k + ½) (§3.3).
- A **confidence threshold** T: each plan is costed at the T-th percentile of its cost
  distribution (§3.1). If cost grows monotonically with selectivity, this equals the cost
  at the T-th percentile of the selectivity, so the optimizer runs once with one changed
  input; plan search and costing are untouched (§3.1.1).
- High T prefers plans whose cost depends little on the unknown (a scan over an index
  intersection).

**Results, with their conditions.** Analysis (§5) and SQL Server with the estimator
replaced; TPC-H SF 1 (one table, three-way join with a correlated column) and a synthetic
star schema, 10 M fact rows; results averaged over 12–20 samples.
- Higher T always lowered the standard deviation of query time (Figs. 6, 9b, 10b, 11).
- The lowest *mean* time was at T = 80%, not 50% (Fig. 6, Fig. 9b); 50–80% best on the
  star join (§6.2.3).
- The histogram optimizer always chose the risky plan and was worse in mean and spread.
- With a 50-tuple sample the method always chose the safe plan: uncertainty itself steers
  away from plans good only in a narrow range (§6.2.4).
- Optimization time +30–40% in the prototype (§6.1).

**Limits.** Selectivity only; foreign-key joins; needs monotone cost; one benchmark family.

**Takeaways for Everygraph** (T17). Our uncertain inputs are the drive's effective rate
and the compute per entry; our costs are monotone in both. Babcock's result gives T17 a
cheap form: cost each candidate plan at a pessimistic percentile of the calibrated rate
(for example the 80th percentile of the measured read-time spread), instead of adding a
separate sensitivity tie-break. The planner code stays one costing pass with one changed
input.
- Where: `planner/cost.rs` inputs; the `explain` output names the percentile.
- Cost: a calibration that records spread, not only a mean (E3 can record it).
- Risk: with too few calibration samples the rule always picks the streamed plan (their
  50-tuple case); state the sample count in the plan.
- Test: E3 runs at the 50th and 80th percentile rates; compare mean and spread of time
  over the lab graphs.

**Safe claims and do-not-claim.** Safe: "under monotone cost, ranking plans by a cost
percentile only needs the parameter at that percentile (§3.1.1)"; "T = 80% gave the
lowest mean on their queries". Do not claim 80% is a general best.

**Citation leads.** Chu, Halpern, Gehrke 2002 (least expected cost); Acharya et al. 1999
(join synopses).

**Decision proposed.** experiment, folded into T17 and E3.
