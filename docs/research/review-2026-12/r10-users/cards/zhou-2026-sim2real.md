---
id: zhou-2026-sim2real
title: Mind the Sim2Real Gap in User Simulation for Agentic Tasks
authors: Xuhui Zhou, Weiwei Sun, Qianou Ma, Yiqing Xie, Jiarui Liu, Weihua Du, Sean Welleck, Yiming Yang, Graham Neubig, Sherry Tongshuang Wu, Maarten Sap
year: 2026
venue: COLM 2026
arxiv: 2603.11245
record: datacite:10.48550/arXiv.2603.11245
fulltext: https://arxiv.org/pdf/2603.11245 (v2, 2026-07-31)
local: /home/tux/graphlab/papers/r10-users/2026-sim2real-usersim.pdf sha256:5aa252346e70d75c6d7811f967cdb60d15540f25aba4bee81895194196162a09
read: partial
read_parts: [abstract, §1 (results summary and contributions), §5 agent success vs human baseline (Fig. and text around 63.6%), conclusion; per-model tables skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** LLM "user simulators" stand in for people when interactive
agents are evaluated. How far is their behaviour and feedback from real users'?

**How it works.** The full τ-bench protocol run with 451 real people on 165 tasks, against
31 LLM simulators (proprietary, open and specialized). A User-Sim Index (USI) scores how
close a simulator's behaviour and feedback are to humans' on four behavioural dimensions
and eight feedback dimensions.

**Results, with their conditions.**
- Best simulator USI 76.0 against 92.7 for humans (§1, Table 1).
- Simulators are too cooperative and uniform, give all information up front, show no real
  uncertainty, and "quietly pivot rather than push back" on agent errors (§1).
- They create an "easy mode": agent success with simulators reached up to 77.8% against a
  human baseline of 63.6%.
- As evaluators, LLMs inflated quality ratings (GPT-5.1 overestimated human-likeness by
  55% and the overall score by 18% of the scale).
- Higher general capability did not mean more faithful simulation (abstract; per-family
  correlation in the first figure: r = 0.91 for GPT models, not significant for the others).

**Limits.** Conversational customer-service tasks, not GUI or visual interfaces; one
benchmark.

**Takeaways for Everygraph.** The strongest current evidence on the direction of the error:
LLM stand-ins make tasks look easier and products look better than people find them. For
m5-06, m7-10 and m8-08, an agent success is weak evidence of human success, and an agent
failure is strong evidence of a problem. Report agent failures as findings; never report
agent success as a rate. The judge that scores a session should not be the same kind of
model that acts in it (inflated ratings). Where: `design/DECISIONS.md` "Usability,
accessibility and hardware checks" (wording of what agent sessions show), m5-06 acceptance.
Cost: wording.

**Safe claims and do-not-claim.** Safe: "LLM user simulators inflated agent success above a
451-person human baseline (63.6% vs up to 77.8%) and rated interactions more positively
(Zhou et al. 2026)". Do not transfer the numbers to visual interfaces.

**Citation leads.** seshadri-2026-lostinsimulation; τ-bench (Yao et al.); RealUserSim
(arXiv 2605.20204); "Human vs. Agent in task-oriented conversations" (arXiv 2509.17619).

**Decision proposed.** adopt (direction of bias in the session protocol).
