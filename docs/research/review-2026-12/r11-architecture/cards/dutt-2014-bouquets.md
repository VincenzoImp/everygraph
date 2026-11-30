---
id: dutt-2014-bouquets
title: "Plan Bouquets: Query Processing without Selectivity Estimation (SIGMOD 2014); Plan Bouquets: A Fragrant Approach to Robust Query Processing (TODS 2016)"
authors: Anshuman Dutt, Jayant R. Haritsa
year: 2014
venue: SIGMOD 2014, pp. 1039–1050; extended in ACM TODS 41(2), article 11, 2016
doi: 10.1145/2588555.2588566
record: Crossref 10.1145/2588555.2588566; Crossref 10.1145/2901738 (TODS)
fulltext: owner download of both versions (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2014-dutt-bouquets-sigmod.pdf sha256:bdd70b0489c215c21e43c0430a680e118f101dd4fe6769d16a00f54a4c630a52; /home/tux/graphlab/papers/r11-architecture/2016-dutt-bouquets-tods.pdf sha256:7b86afdd610abcb717b0290b28c3b98497e54f29daf868969c7d8113a3636f73
read: full
read_parts: [SIGMOD: §1–§8, Theorems 1–3, Tables 1–3, Figs. 2–19; TODS: §4 randomized variants (Lemmas 4.1–4.2, Theorem 4.3, Table II) read in full, the rest compared with the SIGMOD text and not re-read line by line]
cites: []
cited_by: [haritsa-2020-rqp]
retrieved: 2026-11-30
area: r11-architecture
---
**Problem and contract.** Selectivity estimates can be wrong by orders of magnitude, and
the plan chosen on them can be ~100× slower than the best plan. Instead of estimating the
error-prone selectivities, discover them at run time with a sequence of cost-limited
partial executions, and bound the worst case. Metric: MSO, the maximum over all actual
locations of (cost paid, including all partial runs) / (cost of the best plan there).

**How it works.**
- Compile time: find the optimal plans over the selectivity space (POSP), draw the
  minimum-cost curve (PIC), cut it with isocost steps IC1 … ICm in a geometric progression
  of ratio r; the plans at the cuts are the bouquet (§1, §4). A "anorexic" reduction (plans
  within 1 + λ, λ = 20%) keeps about 10 plans.
- Run time (Fig. 7, Fig. 13): run the plan of step k with budget cost(ICk); if it does not
  finish, throw away its work and go to step k + 1. Needs plan cost monotonicity: cost
  grows with selectivity (§2).
- **Bounds.** 1D: MSO ≤ r²/(r − 1), minimal at r = 2 with MSO = 4 (Theorem 1), and no
  deterministic online algorithm does better than 4 (Theorem 2). With ρ plans on the
  densest contour, MSO ≤ 4ρ (Theorem 3). With a cost model off by a factor δ, the bound
  grows by (1 + δ)² (§3.4).
- TODS §4 adds randomization: shifting the whole geometric sequence by a random factor
  gives an expected bound MESO = ρ·r/ln r, 2.72ρ at r = e (Lemma 4.2), while the worst case
  stays r²/(r − 1)·ρ. The SIGMOD text names repeatability as a main benefit (§1).

**Results, with their conditions.** PostgreSQL 8.4 with selectivity injection, TPC-H 1 GB
and TPC-DS 100 GB, 3–5 error-prone join selectivities, one Sun Ultra 24 with 8 GB.
- MSO from 10³–10⁷ (native) to below 10 on all 10 queries (Fig. 14); 5D_DS_Q19: 10⁶ → about
  10. Average sub-optimality mostly below 4 (Fig. 15).
- Harm: up to 4× worse than the native optimizer's worst case at under 1% of locations
  (Fig. 17).
- Measured run (2D_H_Q8a, Table 3): native 579.4 s, basic bouquet 116.5 s (18 partial
  runs), optimized 68.7 s, optimal 16.1 s.
- The bounds count discarded work; the authors note reuse of partial results as possible
  but do not do it.

**Limits.** Starts from the origin, so slower than re-optimization when errors are small
(§8). Results arrive only at the end. Compile-time cost grows exponentially with the
number of dimensions (hours for 5D). A larger database moves the space and needs a
rebuild. Randomized placement improves the expected case but makes the plan sequence
differ between runs.

**Takeaways for Everygraph.** The uncertain quantities in our planner are the iteration
count and the effective read rate, not selectivity, and both make cost monotone. The
bouquet result gives the rule if T12's run-time switch ever has to *restart* work: run the
cheap plan under a budget, and on overrun double the budget (r = 2), which bounds the
worst case at 4× the best plan for one uncertain quantity, counting the wasted runs. Our
iterative kernels keep completed passes when they switch (T12 switches only at pass
boundaries), so the bound for us is better than 4; the doubling rule matters only where
work is thrown away. Do not use the randomized variant: it breaks the repeatable plan
sequence that D14 and the provenance record need.
- Where: T12 (planner adaptation, after 0.1).
- Cost: nothing now.
- Test: on the lab, a deliberately wrong iteration estimate with doubling budgets; the
  total time against the time of the right plan.

**Safe claims and do-not-claim.** Safe: "with geometric budgets of ratio 2, a sequence of
cost-limited runs is within 4× of the best plan for one monotone unknown, and no
deterministic online rule does better (Dutt and Haritsa 2014, Theorems 1–2)". Do not claim
the bound for non-monotone costs, or the measured gains outside PostgreSQL and TPC.

**Citation leads.** Lotker et al. 2008 (the randomized placement, TODS ref.); SpillBound
and later work of the same group (Haritsa 2020 survey, read).

**Decision proposed.** defer (it confirms T12's shape; the bound applies only when work
is discarded).
