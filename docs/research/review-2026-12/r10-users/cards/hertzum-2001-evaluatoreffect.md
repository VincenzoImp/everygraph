---
id: hertzum-2001-evaluatoreffect
title: "The Evaluator Effect: A Chilling Fact About Usability Evaluation Methods"
authors: Morten Hertzum, Niels Ebbe Jacobsen
year: 2001
venue: International Journal of Human-Computer Interaction 13(4), 421–443 (reprinted as 15(1), 183–204, 2003)
doi: 10.1207/S15327590IJHC1304_05
record: crossref:10.1207/s15327590ijhc1304_05
fulltext: http://mortenhertzum.dk/publ/IJHCI2001.pdf (first author's preprint)
local: /home/tux/graphlab/papers/r10-users/2001-hertzum-evaluatoreffect.pdf sha256:0faa264da3e4431dfe459ad183f2562213768e99f5f198bd27ecc861b2a9982a
read: full
read_parts: [abstract, §1–6, Eqs. 1–3, Table 1 (preprint p. 16), Table 2 (p. 8), Fig. 1 (p. 11), references]
retrieved: 2026-11-30
area: r10-users
cites: [nielsen-1993-model]
cited_by: []
---
**Problem and contract.** Do evaluators who apply the same usability evaluation method
(UEM) to the same system find the same problems? Three methods: cognitive walkthrough
(CW), heuristic evaluation (HE, with Nielsen's ten heuristics, §2.2) and thinking-aloud
tests (TA). The paper measures reliability only, not validity (§1).

**How it works.** A review of eleven studies (18 experiments), some re-analysed from raw
data the original authors gave (§4). Two measures (§3): the detection rate (average share
of the group's problems one evaluator finds; its floor is 1/n and it is inflated when the
group misses problems) and the any-two agreement (|Pi ∩ Pj| / |Pi ∪ Pj| over all pairs),
which the authors prefer.

**Results, with their conditions.**
- Any-two agreement ranged from 5% to 65% across studies (abstract; Table 1, p. 16). For
  HE: 26% and 45% (Nielsen & Molich 1990, CS students and 77 professionals), 33% (19
  usability specialists, Nielsen 1992), 5–9% (Connell & Hammond 1999). For TA: 42% (4 HCI
  researchers analysing the same 4 videotaped users, Jacobsen et al. 1998), 6–7% across
  usability labs (Molich et al. 1998, 1999).
- Single-evaluator detection rate for HE: 20–60% of the group's problems; the highest
  (60%) for 14 "double specialists" (Table 1).
- Severe problems are not found more reliably: 4 of 14 experiments showed a clearly
  higher detection rate for severe problems, 10 showed largely none (§4.3).
- Severity ratings agree poorly: mean Spearman between two evaluators 0.31 (CW, 6
  raters), 0.24 (HE, 11 specialists), 0.23 (TA, 4 researchers); any-two agreement on the
  set of severe problems 28% and 20% (Table 2, p. 8). No problem was rated severe by all.
- In TA, adding evaluators adds problems at a rate comparable to adding users: after four
  users, +42% problems from one to two evaluators, +20% from two to three, +13% from
  three to four (Fig. 1, p. 11). One evaluator on four users found 48 problems on average;
  four evaluators together 93. Rule of thumb from that one study: problems found ≈
  C·√(evaluators × users) (Eq. 3, p. 10; the authors warn it rests on 4 users × 4
  evaluators).
- Causes proposed: vague goal analysis (task choice), vague procedures (anchoring: the
  evaluator substitutes self for the user), vague problem criteria (§5). Advice: explicit
  goals and task coverage, at least two evaluators in critical evaluations, explicit
  problem criteria (§6.2).

**Limits.** A narrative review; studies differ in what was counted as one "problem"
(merging rules change the rates, §4.2), in tasks, and in evaluators; most HE evaluators
were students. Studies are from 1990–1999 on simple systems (voice response, banking,
library web pages). No study of visualization or exploratory tools. Validity (are the
problems real?) is open (§6.1).

**Takeaways for Everygraph.**
- "A heuristic evaluation (Nielsen's ten heuristics)" by one evaluator is the least
  reliable form of the least formal method. In the m5-06 sessions, one Claude model
  plays every persona and also judges: it is one evaluator repeated, not five. Expect
  correlated blind spots, so five sessions do not buy the coverage that five independent
  evaluators would (my inference; the paper has no LLM data). Where: m5-06 acceptance;
  DECISIONS row "Usability, accessibility and hardware checks".
- Cheap remedies the paper supports: (1) fix the goal and the task list in advance and
  check coverage of the viewer's functions (§5.1); (2) state problem criteria before the
  sessions (e.g. "the task needed more than N extra actions", "wrong answer reported as
  right"), (§5.3); (3) have two independent evaluators of the session logs — for example
  a second model family, or the owner reading a sample — and report the any-two
  agreement, not only the merged list (§3, §6.2).
- Severity ratings from one evaluator are unreliable (Table 2): do not rank which agent
  finding to fix by the agent's own severity label alone.
- Falsifiable test: run the HE twice with two different evaluator setups on the same
  recorded sessions; if any-two agreement is under about 30%, the single-pass HE list is
  not a stable acceptance artefact.

**Safe claims and do-not-claim.** Safe: "different evaluators using the same method find
markedly different problem sets; average any-two agreement 5–65% across eleven studies
(Hertzum & Jacobsen 2001, Table 1)". Do not claim that a heuristic evaluation, by people
or by an agent, lists all or most problems of the viewer, or that an agent's severity
ranking is meaningful.

**Citation leads.** Jacobsen, Hertzum & John 1998 (HFES) evaluator effect in TA; Lewis
2001 "Evaluation of procedures for adjusting problem-discovery rates estimated from small
samples" (same IJHCI issue); Molich's CUE studies (comparative usability evaluation);
Gray & Salzman 1998 "Damaged merchandise?"; Hertzum's later work on the evaluator effect
in usability tests (Hertzum 2016 JUS "Too early? Too much talking? Too many problems?").

**Decision proposed.** adopt: keep HE as formative, add explicit task coverage and problem
criteria, and use two independent evaluators of the logs with their agreement reported.
