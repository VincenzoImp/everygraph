---
id: fekete-2016-progressive
title: "Progressive Analytics: A Computation Paradigm for Exploratory Data Analysis"
authors: Jean-Daniel Fekete, Romain Primet
year: 2016
venue: arXiv preprint
arxiv: 1607.05162
record: arXiv API 1607.05162v1
fulltext: https://arxiv.org/abs/1607.05162
local: /home/tux/graphlab/papers/r4-maps/2016-fekete-progressive.pdf sha256:2dc5c250a269abce59cc17209d770a837eb9d7ec03a2a5c9db2a613eeb9d01ae
code: ProgressiVis (https://github.com/progressivis/progressivis; not cloned)
read: partial
read_parts: [abstract, §1–3 (latency limits, the progressive contract, convergence), §4 start]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Exploration needs a response within about 10 s; large data
breaks that. A *progressive* function returns a sequence of partial results R₁, R₂, …,
each within a time quantum q, that converge to the exact result R; the user can steer
or stop at any time (§3).

**How it works.** The latency classes (§2, after Miller and Nielsen): 0.1 s keeps
continuity during direct manipulation, 1 s keeps flow, 10 s keeps attention. The
contract: (1) a first result within q; (2) each later result within q; (3) convergence
in the Cauchy sense, not monotone improvement — "we cannot guarantee" that each partial
result is closer than the previous one (§3). Data is processed in chunks; composition of
progressive functions converges if each does.

**Results.** A paradigm paper with the ProgressiVis prototype; no user study.

**Limits.** Convergence is not monotone; the user may see results move.

**Takeaways for Everygraph.**
- *Which of our phases can be progressive honestly:* communities by level (coarse level
  first — each committed level is exact for what it is), the map tree top-down (a parent's
  children are final once placed: the layout is top-down by construction), tiles zoom by
  zoom (zooms 0–k exact before deeper ones exist). These are *exact prefixes*, not
  approximations: a stronger contract than Fekete's, and cheap since the pipeline already
  commits phases (ux-contract C-2). Where: ux-contract §4.6 events; the viewer may open a
  partial `.egmap` whose deeper zooms are pending.
- *PageRank iterations are a progressive kernel* (Cauchy convergence with a residual as
  the error bound); showing "iteration 4 of ≤ 20, residual r" on the map is a candidate,
  but rank colours may move: show it only with the error bound, or not at all.
- *Latency classes* give the viewer's targets: hover/brush ≤ 0.1 s, a new view ≤ 1 s,
  a recomputation ≤ 10 s or progressive.

**Safe claims and do-not-claim.** Safe: the three latency limits and the convergence
contract. Do not claim progressive results are monotone.

**Citation leads.** Stolper, Perer, Gotz VAST 2014; Angelini et al. 2018 review;
Zgraggen et al. TVCG 2017; Micallef et al. 2019; Dagstuhl seminar 18411 report;
moritz-2017-trustverify.

**Decision proposed.** adopt "exact prefixes" as our progressive contract; defer
progressive kernels.
