---
id: yin-2015-survey
title: "Robust Query Optimization Methods With Respect to Estimation Errors: A Survey"
authors: Shaoyi Yin, Abdelkader Hameurlain, Franck Morvan
year: 2015
venue: ACM SIGMOD Record 44(3), pp. 25–36
doi: 10.1145/2854006.2854012
record: Crossref 10.1145/2854006.2854012
fulltext: https://sigmodrecord.org/publications/sigmodRecord/1509/pdfs/06_surveys_Yin.pdf (final)
local: /home/tux/graphlab/papers/found/10_1145_2854006_2854012.pdf sha256:5d843ead5734eb2f0bf9413ee3f898dc7c782cc383bf38af8e32f3fea6b3fd2d
read: partial
read_parts: [§1, §2 (classification framework and criteria); §3–§6 skimmed for categories and for memory as an error source]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Obtained by the owner's download pass. Used as an anti-echo-chamber check: does the map
of the robust-optimization field hold a family this area missed?

**Problem and contract.** Classifies methods that keep plans good despite estimation
errors.

**How it works.** Single-plan methods: cardinality injection (feedback or partial
execution), plan re-optimization at run time, robust plan selection. Multi-plan methods:
deferred plan choice, tuple routing (Eddies), optimizer-controlled data partitioning (§2.1).
Error sources include unavailable resources; adapted decisions include memory allocation
and degree of parallelism (§2.2 criteria).

**Results, with their conditions.** A survey; no new measurements.

**Limits.** Read in part. Up to 2015; relational; the focus is cardinality.

**Takeaways for Everygraph.** Every family it lists is already covered by a card of this
area (re-optimization: `kohn-2018-adaptive`, `xue-2024-aqe`, `raman-2004-pop`; robust
selection: `wolf-2018-robustness`, `hulgeri-2003-anipqo`; multi-plan: `dutt-2014-bouquets`,
`avnur-2000-eddies`). No missed family. Our planner's main uncertainty is rates, not
cardinalities, which the survey treats only as "resources".

**Safe claims and do-not-claim.** Safe as a map of the field to 2015. Do not cite it for
any method's numbers.

**Citation leads.** Babu et al., proactive re-optimization (SIGMOD 2005); Kabra and DeWitt
(SIGMOD 1998); both in missing.md.

**Decision proposed.** monitor (map only).
