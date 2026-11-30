---
id: daly-2006-checkpoint
title: "A higher order estimate of the optimum checkpoint interval for restart dumps"
authors: John T. Daly
year: 2006
venue: Future Generation Computer Systems 22(3):303–312, 2006
doi: 10.1016/j.future.2004.11.016
record: crossref:10.1016/j.future.2004.11.016
fulltext: closed (Elsevier); read through Jones, Daly, DeBardeleben, UTEP TR-07-55 (https://www.cs.utep.edu/vladik/2007/tr07-55.pdf) and arXiv 2010.09025 restatements
local: /home/tux/graphlab/papers/r8-scale/2007-utep-checkpointlatency.pdf sha256:696d8b3cb14a23e37c279023f13f6ce0def6ae468cbd38881fd3b87576391d0c (the restating report)
read: secondary
read_parts: [UTEP TR-07-55 §1–2 restating Daly's model]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** The checkpoint interval that minimizes expected run time under
Poisson failures with mean time to interrupt M and checkpoint cost δ.

**Result (secondary).** First order (Young 1974; Daly 2003): τ ≈ √(2δM) − δ (or
√(2δ(M+R)) − δ with restart time R). Higher order (Daly 2006):
τ = √(2δM)·[1 + ⅓·√(δ/(2M)) + (1/9)·(δ/(2M))] − δ for δ < 2M, else τ = M.

**Takeaways for Everygraph.** On one machine M is not node failures but "the user's laptop
sleeps, the job is killed, the budget changes": hours to days. With δ = time to write one
state vector (seconds) and M = 24 h, τ ≈ √(2·5 s·86,400 s) ≈ 15 min (arithmetic, assumed
values). So: checkpoint per-node state about every 15 minutes of compute, never every
iteration. Where: m9-18 (interval rule), m2-13. Cost: none. Test: none needed beyond the
resume test.

**Safe claims and do-not-claim.** Safe: the formulas as restated by the TR. Mark them
"secondary" until the paper is read (in missing.md).

**Decision proposed.** adopt (as the interval rule).
