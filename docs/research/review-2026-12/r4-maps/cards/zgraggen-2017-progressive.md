---
id: zgraggen-2017-progressive
title: "How Progressive Visualizations Affect Exploratory Analysis"
authors: Emanuel Zgraggen, Alex Galakatos, Andrew Crotty, Jean-Daniel Fekete, Tim Kraska
year: 2017
venue: IEEE TVCG 23(8)
doi: 10.1109/TVCG.2016.2607714
record: crossref doi:10.1109/TVCG.2016.2607714 (23(8):1977–1987)
fulltext: the copy found is Zgraggen's PhD thesis (Brown, 2018), chapter 5, "substantially similar to" the TVCG paper (thesis § 5 header)
local: /home/tux/graphlab/papers/found/10_1109_TVCG_2016_2607714.pdf sha256:993eb772d3e1aeeca7092008e05d5ab7582a2c198d80e1caef550a35c4d211e2
code: none
read: full
read_parts: [thesis chapter 5, §5.1–5.8, Figs. 5.1–5.10 (the paper's content); other chapters not read]
retrieved: 2026-11-30
area: r4-maps
cites: [fekete-2016-progressive]
cited_by: []
---
**Problem and contract.** Compare instantaneous, blocking and progressive linked
histograms in open-ended exploration.

**How it works.** 24 students; within-subject visualization condition, between-subject
delay (6 s or 12 s, simulated) and dataset order; 10,000-row datasets; progressive = 10
updates of 1,000 rows with 95 % CIs or ±% margins; think-aloud insights coded by the
first author; logs.

**Results, with their conditions.** Insights per minute: instantaneous 1.477, progressive
1.361 (no significant difference, BF10 = 0.13), blocking 1.069 (worse than both).
Coverage per minute: 1.55 %, 1.31 %, 0.85 % (blocking worse). Brushes per minute:
4.64 / 2.11 / 1.19 (all different). Users moved on before completion more with
progressive (46 % completed vs 56 % blocking). Insights were not checked for correctness;
"cases [of misinterpretation] are also hard to capture" (§ 5.7).

**Limits.** Small, simulated delays; students; insight count, not accuracy; one
refresh schedule.

**Takeaways for Everygraph.**
- Supports § 5's rule: a partial result shown early is better than a spinner, and close
  to instant. Our exact prefixes (committed levels, coarse zooms) avoid the open risk the
  paper names (wrong early insights), because they are exact. Approximate kernels must
  still show their bound (moritz-2017-trustverify).
- Where: ux-contract rule (§ 5); live mode (m5-07).

**Safe claims and do-not-claim.** Safe: "in a 24-person study, progressive views gave
about the same insight rate as instant views, and more than blocking ones". Do not claim
progressive results are understood correctly: accuracy was not measured.

**Citation leads.** Liu & Heer 2014 (latency; r10 has liu-2014-latency); Stolper 2014
(missing M6); Fisher et al. 2012 ("Trust me, I'm partially right").

**Decision proposed.** adopt (as evidence for the § 5 rule).
