---
id: young-1974-checkpoint
title: "A first order approximation to the optimum checkpoint interval"
authors: John W. Young
year: 1974
venue: Communications of the ACM 17(9):530–531
doi: 10.1145/361147.361115
record: crossref:10.1145/361147.361115
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r8-scale/1974-young-checkpoint.pdf sha256:341e601e1b92413c0dab06a6cd34263f5d24fbc5498085caee9ada886b36581b
read: full
read_parts: [whole note (2 pages), Fig. 1, the derivation and the worked example]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [daly-2006-checkpoint]
---
**Problem and contract.** The interval T_c between checkpoints that minimises the
expected time lost to failures, when each checkpoint costs T_s, failures are Poisson with
mean time T_f = 1/λ, a failure is seen at once, and the job restarts from the last
checkpoint. No restart overhead is modelled.

**How it works.** The time lost per failure is the checkpoints taken before it plus the
rerun since the last one. Summing over the exponential density gives
T_l = 1/λ + T_s / [1 − e^{λ(T_c+T_s)}]. Setting dT_l/dT_c = 0 and expanding the
exponentials to second order gives T_c² = 2·T_s·T_f − T_s²; dropping T_s² as second order
gives **T_c = √(2·T_s·T_f)**.

**Results, with their conditions.** Worked example: an IBM 360/50 with T_f = 14.72 h and
T_s = 15 s gives T_c ≈ 21 min. Young notes the optimum is a design goal: when
checkpoints can only fall at job-step ends, the interval is met approximately.

**Limits.** First order only; assumes T_s ≪ T_f; restart time is zero; failures are
independent of the checkpoint itself.

**Takeaways for Everygraph.**
- *Attribution.* The rule √(2δM) is Young's; the "− δ" correction and the higher-order
  terms are Daly's (`daly-2006-checkpoint`). The r8 synthesis § 6 text now says so.
- *"Approximate is fine" is in the primary source.* Young already accepts checkpoints
  only at natural boundaries (job steps). This supports Everygraph's rule "snapshot at
  a phase or iteration boundary near the interval", never mid-iteration. Where: m9-18,
  m2-13. Cost: none. Test: the planned resume test.

**Safe claims and do-not-claim.** Safe: "Young (1974) derived T_c ≈ √(2·T_s·T_f) by
dropping second-order terms." Do not attribute the − δ term or the restart-time result
to Young.

**Citation leads.** Daly 2006 (carded); Jasper 1969 (Young's only reference).

**Decision proposed.** adopt (attribution and boundary rule; the formula was already
adopted through Daly).
