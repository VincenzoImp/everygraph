---
id: daly-2006-checkpoint
title: "A higher order estimate of the optimum checkpoint interval for restart dumps"
authors: John T. Daly
year: 2006
venue: Future Generation Computer Systems 22(3):303–312, 2006
doi: 10.1016/j.future.2004.11.016
record: crossref:10.1016/j.future.2004.11.016
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r8-scale/2006-daly-checkpoint.pdf sha256:cf899464c64bd8c0d556b0e1c654860ada91650d10d154931f16fbbc82369320
read: full
read_parts: [§1–§6, Eqs. 1–38, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** The compute time τ between checkpoints that minimizes the
expected wall-clock time of a long run, with checkpoint time δ, restart time R and mean
time to interrupt M. Interrupts are Poisson (exponential). With no failures during
checkpoints and restarts, equal intervals are optimal (Ling et al., cited in §2.3), so
one τ is sought.

**How it works.**
- First-order model (§2): wall time = solve + dump + rework + restart, with rework half
  a segment and τ + δ ≪ M. Minimizing gives τ = √(2δ(M + R)); Young's 1974 rule is the
  case R = 0.
- Full model (§3–4): the expected point of failure inside a segment (not one half),
  failures during restart, and several failures per segment. It reduces to
  T_w(τ) = M·e^{R/M}·(e^{(τ+δ)/M} − 1)·T_s/τ (Eq. 20). The optimum has an exact solution
  through the Lambert W function (Eq. 25), and **R drops out**: restart time does not
  change the best interval.
- A perturbation series gives an easy formula (Eq. 37):
  τ = √(2δM)·[1 + ⅓·√(δ/(2M)) + (1/9)·(δ/(2M))] − δ for δ < 2M, else τ = M.

**Results, with their conditions.**
- Eq. 37 keeps the error in total wall time under 0.2% of the exact optimum (Table 2:
  0.16% for three terms).
- The plain rule τ = √(2δM) − δ (for δ < M/2, else M; Eq. 38) has under 5% error in
  wall time even in the worst case δ = M/2 (§6, Table 2: 4.4%).
- Against a simulation of 10,000 runs per case (T_s = 500 h, R = 10 min, δ = 5 min): the
  first-order model is good at M = 24 h (τ = 117 min), starts to fail at M = 6 h
  (τ = 57 min), and fails at M = 15 min, where Eq. 37 still matches (τ = 9.1 min;
  Figs. 3–5).

**Limits.** Poisson interrupts with a known mean; δ and R constant; a single failure
kind. A laptop's interrupts are not Poisson: sleep loses no work; a kill or a budget
change does.

**Takeaways for Everygraph.**
- The interval rule stands, now from the primary source: τ ≈ √(2δM) − δ, and the
  higher-order terms are not needed while δ ≪ M (error under 5% even at δ = M/2). For
  δ = 5 s (one state vector on NVMe) and M = 24 h: √(2·5·86,400) − 5 ≈ 925 s, about
  15 minutes (arithmetic; δ and M are assumed values).
- Restart time does not belong in the formula (the full model removes it). So the time
  to reopen the `.eg` file and remap does not change how often to snapshot.
- Because M is a guess on a desktop, a fixed default (about 15 minutes of compute) plus
  "always at the end of a phase" is enough; there is no case for measuring M.
- Where: m9-18 (interval rule), m2-13. Cost: none. Test: the resume test already
  planned.

**Safe claims and do-not-claim.** Safe: "Under Poisson interrupts, √(2δM) − δ is within
5% of the optimal wall time for δ ≤ M/2, and restart time does not change the optimum
(Daly 2006, §6)." Do not claim the formula models a desktop's interrupts.

**Citation leads.** Young 1974 (missing, ACM); Daly 2003 (ICCS, the first-order model);
Ling et al. 2001 (equal intervals optimal); Vaidya 1997 (checkpoint latency).

**Decision proposed.** adopt (as the interval rule).
