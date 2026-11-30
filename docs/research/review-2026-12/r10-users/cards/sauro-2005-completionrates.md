---
id: sauro-2005-completionrates
title: "Estimating Completion Rates from Small Samples Using Binomial Confidence Intervals: Comparisons and Recommendations"
authors: Jeff Sauro, James R. Lewis
year: 2005
venue: Proceedings of the Human Factors and Ergonomics Society 49th Annual Meeting (pp. 2100–2104)
doi: 10.1177/154193120504902407
record: crossref:10.1177/154193120504902407
fulltext: https://measuringu.com/papers/sauro-lewisHFES.pdf (first author's site; published layout)
local: /home/tux/graphlab/papers/r10-users/2005-sauro-completionrates.pdf sha256:beb7df24efb5ec081421a9840007b05174c7abf49e09541a15c4e644fd27fa38
read: full
read_parts: [abstract, Introduction, Figs. 1–3 (formulas), Tables 1–3, Method, Results, Discussion, "When all users pass or fail", Conclusion, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Which binomial confidence interval should a practitioner put
on a task completion rate from 5–15 users? Compared: Wald, Clopper–Pearson ("exact"),
Wilson score, adjusted Wald (Agresti–Coull: add z²/2 successes and z²/2 failures, about
two and two at 95%). The criterion is coverage: how often a nominal 95% interval holds the
true rate.

**How it works.** Monte Carlo in Minitab. The "populations" are nine real tasks from five
usability evaluations of commercial accounting software (desktop and web), each with at
least 49 participants and observed completion rates from 20.4% to 97.8% (Method, p. 2101;
Table 2 header). From each, 10,000 random samples of 5, 10 and 15 users; count how many
intervals contain the large-sample rate (p. 2102).

**Results, with their conditions.**
- 4 of 5 (80%), 95% intervals (Table 1, p. 2101): Exact 28.4–99.5; Score 37.6–96.4;
  adjusted Wald 36.5–98.3; Wald 44.9–100.
- Mean coverage over 27 cells (9 tasks × 3 sample sizes), nominal 95 (Table 3, p. 2103):
  Exact 99.39 (SD 0.64); Score 97.56 (2.17); adjusted Wald 96.69 (2.68); Wald 72.06
  (26.43).
- Wald at n = 5 and true rate 97.8% covered 10.06%; at 85.7%, 53.75% (Table 2, p. 2102).
- Exact coverage was above 99% in most cells, 100% for rates above 90% at n = 15
  (Table 2).
- Adjusted Wald and Score dropped to 89.94% at n = 5 and true rate 97.8% (Table 2;
  Discussion, p. 2103).
- **Recommendation:** adjusted Wald for 95% intervals on small-sample completion rates
  (abstract; Discussion, p. 2103). **But** "HF practitioners should use the Exact method
  when they need to be sure they are calculating a 95% or greater interval – erring on the
  conservative side" (Discussion, p. 2103). For 100% or 0% observed, they suggest the
  midpoint of the adjusted Wald interval as a point estimate (15/15 → 94.01%, p. 2103).

**Recomputed for Everygraph's figures** (script
`/home/tux/graphlab/scratch/r10-users/stats/binom_ci_evalmethods.py`, exact beta
quantiles by bisection; no scipy on this host; agrees with Table 1 for Exact and Score):

| x/n | Clopper–Pearson 95% (two-sided) | one-sided 95% exact lower bound | adjusted Wald 95% | Wilson 95% |
|---|---|---|---|---|
| 4/5 | 0.284–0.995 | 0.343 | 0.360–0.980 | 0.376–0.964 |
| 3/3 | 0.292–1.000 | 0.368 | 0.383–1.000 | 0.439–1.000 |
| 18/20 | 0.683–0.988 | 0.717 | 0.687–0.984 | 0.699–0.972 |
| 20/20 | 0.832–1.000 | 0.861 | 0.810–1.000 | 0.839–1.000 |

My adjusted Wald for 4/5 (0.360–0.980, exact z = 1.96) differs slightly from the paper's
36.5–98.3 (Table 1); the paper's rounding rule is not stated.

The same script gives the chance that a pass rule passes when the true rate is p:
"≥ 4 of 5" passes with probability 0.53 at p = 0.7, 0.74 at p = 0.8, 0.92 at p = 0.9;
"3 of 3" passes with 0.34 at p = 0.7 and 0.73 at p = 0.9; "≥ 18 of 20" with 0.035 at
p = 0.7 and 0.68 at p = 0.9.

**Limits.** Five evaluations, one domain (accounting software), nine tasks; the
"population" is a sample of ≥ 49, so the truth is itself estimated. Sampling from a finite
set of ≥ 49 is close to, but not, i.i.d. draws. Only 95% intervals; only n = 5, 10, 15.
Coverage averaged over nine chosen rates hides the dips near 0 and 1. A five-page
conference paper; the statistics come from Agresti and Coull (1998), which it confirms on
usability data. The authors are practitioners with a commercial calculator (not a
conflict that changes the numbers).

**Takeaways for Everygraph.**
- The plan's arithmetic is right: 4/5 → 0.28, 3/3 → 0.29, 18/20 → 0.68 are the lower ends
  of two-sided 95% Clopper–Pearson intervals (Table 1 agrees for 4/5). Where: m5-06,
  m7-10, `design/DECISIONS.md` row "Usability, accessibility and hardware checks".
- The wording "exact 95% lower bound" is ambiguous: 0.28 is the lower end of a two-sided
  95% interval (a 97.5% one-sided bound). A one-sided 95% lower bound is 0.34. Say
  "lower end of the two-sided 95% Clopper–Pearson interval". Cost: one phrase.
- Keeping Clopper–Pearson for a *published claim* is defensible: the authors themselves
  advise Exact when one must be sure of at least 95% (p. 2103). For *planning and internal
  reporting*, adjusted Wald is their recommendation and gives a tighter, better-calibrated
  interval. Do not switch the published rule; add adjusted Wald beside it only if a reader
  needs an expected-coverage figure.
- The real weakness of "≥ 4 of 5 sessions succeed" is not the interval but the decision
  rule: it passes about half the time when the true success rate is 0.7, and fails 8% of
  the time at 0.9 (my computation above). As a gate it hardly separates a mediocre task
  from a good one. For agent sessions the binomial model is also wrong: five sessions of
  one model with persona prompts are not independent draws from a population of people,
  so no interval about people follows from them (the plan already says so; keep it).
  Better: treat each failure as a problem report to fix (formative), and drop the "4 of 5"
  threshold or label it a smoke test.
- "n ≥ 20 per task" for a published rate: Sauro–Lewis give no sample-size rule. At n = 20
  an all-success result still allows 0.83 (exact) and 18/20 allows 0.68. State the target
  instead ("lower end ≥ 0.8 needs about 20/20 or 28/30"), or report the interval at
  whatever n is reached. Cheapest test: rerun the script for the planned n and print the
  interval before recruiting.

**Safe claims and do-not-claim.** Safe: "for 4 of 5, the 95% Clopper–Pearson interval is
0.28–0.99 (Sauro and Lewis 2005, Table 1)"; "adjusted Wald has mean coverage near
nominal on usability data; exact is conservative (Table 3)". Do not claim the paper
recommends the exact interval in general; it recommends adjusted Wald and keeps exact for
when a guaranteed level is needed. Do not apply any of these intervals to agent sessions
as if they estimated a human success rate.

**Citation leads.** Agresti & Coull 1998 "Approximate is better than 'exact'"
(The American Statistician 52); Lewis & Sauro 2006 "When 100% really isn't 100%" (JUS
1(3)); Sauro & Lewis, *Quantifying the User Experience* (book); Lewis 1996 binomial
intervals for usability.

**Decision proposed.** adopt (keep exact intervals for published rates, fix the wording
of the bound, and stop presenting "≥ 4 of 5" agent sessions as a pass criterion with an
interval).
