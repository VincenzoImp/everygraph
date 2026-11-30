---
id: taeb-2024-axnav
title: "AXNav: Replaying Accessibility Tests from Natural Language"
authors: Maryam Taeb, Amanda Swearngin, Eldon Schoop, Ruijia Cheng, Yue Jiang, Jeffrey Nichols
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642777
arxiv: 2310.02424
record: openalex:W4396833734
fulltext: https://arxiv.org/pdf/2310.02424 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-taeb-axnav.pdf sha256:1c1c009a041d25f225fb4e672ef440076ce0c058251318fcb9a32a514c8d2b2c
read: partial
read_parts: [abstract, §1, §3 formative study (skimmed), §4 system (skimmed), §5 technical evaluation (Tables 1–2), §6.4 user-study findings; §7 not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Accessibility QA testers run manual test scripts ("turn on
VoiceOver, open the Stopwatch tab, start the timer"). AXNav lets an LLM-based agent replay
such natural-language tests on an iOS device with the accessibility feature on, records a
chaptered video, and flags possible issues with heuristics, for a human tester to review.

**How it works.** A planner agent, an action agent and an evaluation agent (GPT-4) work over
a pixel-based UI element detector; tests run with VoiceOver, Dynamic Type, Bold Text or
Button Shapes on. Heuristics flag missing VoiceOver labels, text that does not grow with
Dynamic Type, and similar. Output: a video with chapter markers per step and per flag.

**Results, with their conditions.** Replay accuracy (§5.3): 85.5% overall on 62 test cases
from an internal regression suite of 5 media apps (easy tests 95.5%, hard multi-screen tests
61.1%; Table 1); 70.0% on 20 tests written for 5 popular free apps (Table 2). Ten
professional QA and accessibility testers watched replay videos (§6.4): path similarity to
their own manual tests 4.60/5 for VoiceOver, 3.39/5 for Dynamic Type; every tester spotted
at least one real issue. **Over-reliance:** one video had a navigation error (it shared a
show instead of an episode); only 2 of 10 testers noticed it.

**Limits.** iOS only; accuracy measured on replay, not on issue detection recall; the
issue heuristics are narrow; no blind users involved.

**Takeaways for Everygraph.**
- A practical shape for m5-11 and m5-16's agent checks: scripted, natural-language tests
  run with the assistive setting on (keyboard only, 200% zoom, reduced motion, forced
  colours), recorded as a video with a chapter per step and per flag, and reviewed by a
  person. Where: m5-11's WCAG checklist "worked through by an agent-driven session", m5-16.
  Cost: small with Playwright traces. Test: run the m5-16 task list once and see whether
  the recording makes each failure reviewable without re-running.
- Agent replay fails on about 4 in 10 hard multi-step tasks: a failed agent session may be
  the agent's failure, not the viewer's; each failure needs a human look before it is filed.
- The reverse risk is worse: reviewers over-trust a successful-looking replay (2 of 10
  caught a wrong step). An agent "success" must be checked against the task's expected end
  state by a script (the selected region id, the panel text), not by watching the video.

**Safe claims and do-not-claim.** Safe: "an LLM agent replayed accessibility test scripts
with 70–86% accuracy and helped testers triage (Taeb et al. 2024)". Do not claim it
detects accessibility problems with known recall.

**Citation leads.** Salehnamadi et al. Latte (2021), Groundhog (2022) on assistive-technology
test automation; Google's accessibility scanner studies.

**Decision proposed.** adopt (session recording and review pattern for m5-11, m5-16).
