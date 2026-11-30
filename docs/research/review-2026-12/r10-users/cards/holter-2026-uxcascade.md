---
id: holter-2026-uxcascade
title: "UXCascade: Scalable Usability Testing with Simulated User Agents"
authors: Steffen Holter, Eunyee Koh, Mustafa Doga Dogan, Gromit Yeuk-Yin Chan
year: 2026
venue: UIST 2026
arxiv: 2601.15777
record: datacite:10.48550/arXiv.2601.15777
fulltext: https://arxiv.org/pdf/2601.15777 (v2, 2026-08-11)
local: /home/tux/graphlab/papers/r10-users/2026-uxcascade.pdf sha256:d349e086913004639ddd2ae79797eee7d4d84a79358a2a88f3619d86ec6312d9
read: partial
read_parts: [abstract, §1, §6 user study (set-up, results, agent coverage of seeded issues, Table 1, Fig. 5–6), §7 discussion, §8 limitations]
retrieved: 2026-11-30
area: r10-users
cites: [lu-2025-uxagent]
cited_by: []
---
**Problem and contract.** A tool that runs many persona-driven browser agents on a website,
then structures their findings (goals → traits → issues) for UX practitioners to review
and fix.

**How it works.** 32 agents (4 binary traits) browse a prototype shop with 17 seeded issues
(usability, engagement, WCAG-derived). Study: 8 UX practitioners, within subjects,
UXCascade vs a report from a formative human study (n = 10) on the same site.

**Results, with their conditions.**
- Issues found per practitioner: UXCascade 2.875 ± 0.835, human report 2.625 ± 0.916;
  Wilcoxon W = 6, p = .813, with a strong order effect (§6.2, Fig. 5).
- Coverage of the 17 seeded issues: agents 9, the human-study report 11. Humans were
  stronger on discovery and interaction issues (5 of 7 vs 2 of 7); agents matched or beat
  them on communication and visual consistency. Each found issues the other missed
  (Fig. 6, §6.2).
- Limits by the authors (§8): agents showed "significantly lower variability in clicks and
  elements explored" than people in pilot comparisons; the browser agent "consistently
  struggles with visual perception and reasoning".

**Limits.** n = 8; one site; seeded issues defined by the authors; permissive matching of
agent issues to seeds.

**Takeaways for Everygraph.** On a GUI, agents found about half of the seeded problems and
missed most discovery and interaction problems, the kind a zoomable map is full of. This
is consistent with `guerino-2025-gpt4oheuristic` and `duan-2024-uifeedback`. Agent sessions
complement, and do not replace, even a small human study. A seeded-defect check is cheap
for Everygraph: plant known problems in a copy of the viewer (a missing focus ring, an
off-by-one count in the caption, a trap in Esc handling) and count how many the agent
sessions find. Where: m5-06, m5-11 (as a calibration of the agent harness). Cost: small.

**Safe claims and do-not-claim.** Safe: "simulated user agents found 9 of 17 seeded issues,
fewer than a 10-person study's report, and fewer interaction issues (Holter et al. 2026)".
Do not claim parity with people.

**Citation leads.** UXAgent (lu-2025-uxagent); WebArena; agentic-shopper systems cited in §6.

**Decision proposed.** adopt (seeded-defect calibration of the agent sessions).
