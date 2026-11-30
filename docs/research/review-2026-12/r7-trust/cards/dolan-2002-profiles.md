---
id: dolan-2002-profiles
title: Benchmarking Optimization Software with Performance Profiles
authors: Elizabeth D. Dolan, Jorge J. Moré
year: 2002
venue: Mathematical Programming 91(2)
doi: 10.1007/s101070100263
arxiv: cs/0102001
record: crossref:10.1007/s101070100263
fulltext: https://arxiv.org/pdf/cs/0102001 (v2, 2004)
local: /home/tux/graphlab/papers/r7-trust/2002-dolan-performance-profiles.pdf sha256:e142fd143bb235aa067eb2a56f4ade86209f38ccbda221cb9efc23c03a540b1c
read: full
read_parts: [§1–5 (all, short paper)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Summarizing many solvers on many problems: averages are dominated
by the hardest problems and must drop problems where any solver failed; rankings hide by
how much a solver loses.

**How it works.** For problem p and solver s, the ratio r(p,s) = t(p,s) / min over solvers
of t(p,·); a failure gets r = r_M, larger than any real ratio. The profile
ρ_s(τ) = |{p : r(p,s) ≤ τ}| / |P| is the fraction of problems on which s is within a
factor τ of the best. ρ_s(1) is the share of wins; ρ_s just below r_M is the share solved.
The choice of r_M does not change the plot below r_M (§ 2).

**Results, with their conditions.** Worked examples on optimization solvers (COPS problems);
the method, not the solvers, is the contribution.

**Limits.** The profile of one solver depends on which other solvers are in the set
(the best time moves); it needs a set of problems that represents the use. Noise in t is
not modelled.

**Takeaways for Everygraph.**
1. **Failures become data.** Our capacity curve (m3-12 S9) and the public report (m8-03)
   compare tools that OOM, refuse or time out at small budgets. A profile over (graph ×
   kernel × budget) cases counts a failure as r_M instead of dropping the case, which is the
   fair treatment of the "never runs out of memory" promise. Where: `everygraph-bench`
   `report` (a profile table or plot) and the m8-03 protocol (aggregation rule).
2. Use it beside, not instead of, per-case ratios with intervals (m3-18): a profile hides
   which case is lost, and its curves move when a tool is added — state the tool set.
Cost: a few dozen lines in the report; risk: low. Cheapest test: build the profile from
`bench/results/references/` rows (existing) and see whether it changes any conclusion of
the current tables.

**Safe claims and do-not-claim.** Safe: "a performance profile shows the share of cases
each tool solves within a factor τ of the best, with failures counted." Do not read
ρ_s(τ) as a probability for cases outside the benchmark set.

**Citation leads.** Gould & Scott, "A note on performance profiles for benchmarking
software" (ACM TOMS 2016); Moré & Wild data profiles (SIAM J. Optim. 2009); Fleming &
Wallace 1986 (geometric mean).

**Decision proposed.** adopt for m8-03 and the capacity curve, with per-case ratios beside.
