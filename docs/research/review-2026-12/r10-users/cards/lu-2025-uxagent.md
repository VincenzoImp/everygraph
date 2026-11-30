---
id: lu-2025-uxagent
title: "UXAgent: An LLM Agent-Based Usability Testing Framework for Web Design"
authors: Yuxuan Lu, Bingsheng Yao, Hansu Gu, Jing Huang, Zheshen (Jessie) Wang, Yang Li, Jiri Gesi, Qi He, Toby Jia-Jun Li, Dakuo Wang
year: 2025
venue: CHI 2025 Extended Abstracts; longer system paper arXiv 2504.09407
doi: 10.1145/3706599.3719729
arxiv: 2502.12561
record: openalex:W4409719977
fulltext: https://arxiv.org/pdf/2502.12561 (v3); https://arxiv.org/pdf/2504.09407 (system paper)
local: /home/tux/graphlab/papers/r10-users/2025-lu-uxagent.pdf sha256:1a548385827a347103e356f019c8b2f9ff992789795e927318fa889b8f5588ac ; /home/tux/graphlab/papers/r10-users/2025-lu-uxagent-system.pdf sha256:0f0d28be4412a4de9efc15ae3bb7c4bfd5a923d6e1ffb78de3c1bdd72c208746
code: https://uxagent.hailab.io (not read)
read: full
read_parts: [CHI EA paper §1–5 and Fig. 3; system paper abstract, §1, findings on realism]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** A framework that generates many LLM "participants" with
personas, lets them use a website, and gives UX researchers their action traces, memory
traces, videos and a chat "interview". Its stated aim is to pilot and iterate a study
design before running it with people, not to replace people (§1).

**How it works.** A persona generator samples demographics from a given distribution. Each
agent has a fast loop (perceive, plan, act) and a slow loop (wonder, reflect) over a memory
stream. The browser connector gives the agent a simplified HTML tree, not pixels, and a
generic action set (click, type, back). Evaluation: 60 personas each ran one "buy a
jacket" session on WebArena's shop; 5 UX researchers (1–6 years of experience) analysed the
output for 40 minutes, then rated it.

**Results, with their conditions.** Ratings by the 5 researchers on 5-point scales (§4.2.2,
Fig. 3): realism of the data M = 3 (SD 0.7); helpful M = 3.4; insightful M = 3.6;
trustworthy M = 3.6 (SD 1.51); the chat with an agent M = 4.8. Researchers said some agent
actions "were not what real users would do" (system paper, abstract and §5), found memory
traces too detailed and unrealistic, and worried about stereotyped behaviour by persona
(for example by gender). **No comparison with real participants' behaviour on the same
task is reported.**

**Limits.** n = 5 researchers, perception ratings only; one task on one shop; no ground
truth of real user behaviour; personas from demographics, not from skills or disabilities.

**Takeaways for Everygraph.**
- The tool's own authors scope agent participants to piloting a study design. That matches
  the owner's decision that agent sessions are formative (`design/DECISIONS.md`
  "Usability, accessibility and hardware checks") and gives no support for a stronger
  use. m5-06's "≥ 4 of 5 agent sessions succeed" is a check that the viewer can be
  operated through its interface, not a usability result.
- The useful parts to copy: a structured observation (DOM or accessibility tree), recorded
  action traces and a replay video per session, and an "interview" of the agent after the
  task to explain each failure. Where: the m5-06 session harness. Cost: small (Playwright
  traces and video exist already).

**Safe claims and do-not-claim.** Safe: "LLM-agent sessions are used to pilot study
designs; their authors report actions real users would not take". Do not claim UXAgent
shows agents behave like users: it has no such comparison.

**Citation leads.** Park et al. generative agents; WebArena; Xiang et al. SimUser (2024);
follow-ups 2025–2026 that compare agent and human sessions (none found in this pass).

**Decision proposed.** monitor (method source; no evidence of validity).
