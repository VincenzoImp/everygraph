---
id: guerino-2025-gpt4oheuristic
title: "Can GPT-4o Evaluate Usability Like Human Experts? A Comparative Study on Issue Identification in Heuristic Evaluation"
authors: Guilherme Guerino, Luiz Rodrigues, Bruna Capeleti, Rafael Ferreira Mello, André Freire, Luciana Zaina
year: 2025
venue: arXiv preprint (cs.HC); published version not found
arxiv: 2506.16345
record: arxiv:2506.16345
fulltext: https://arxiv.org/pdf/2506.16345 (v1)
local: /home/tux/graphlab/papers/r10-users/2025-guerino-gpt4o-heuristic.pdf sha256:61cb4486945ba6c0b4daefba6861fe40ebca8e35a989952b8f7722e1d0435482
read: full
read_parts: [abstract, §1–3 (method), §4 results, §5 takeaways]
retrieved: 2026-11-30
area: r10-users
cites: [duan-2024-uifeedback]
cited_by: []
---
**Problem and contract.** Does GPT-4o, given screenshots of a web system and a prompt
built on Nielsen's ten heuristics, find the usability issues that human experts find?

**How it works.** Screenshots of one Brazilian web system (mining data management) were
given to GPT-4o with a literature-based prompt. Its issues were compared with the 66
issues three HCI experts (two PhDs, one master's student) found earlier in a collaborative
heuristic evaluation of the same system. The authors classified GPT-4o's issues as
matching, new and valid, or false positive.

**Results, with their conditions.**
- Only 21.2% of the experts' issues were also found by GPT-4o (abstract, §4).
- GPT-4o found 27 issues the experts did not report.
- 24.3% of GPT-4o's issues were false positives: hallucinated elements or predicted
  problems that do not exist (§4).
- GPT-4o did better on "aesthetic and minimalist design" and "match between system and
  real world"; it did poorly on flexibility, user control and efficiency, the heuristics
  that need interaction (abstract).

**Limits.** One system, one model, one prompt; experts' list from an earlier study done as
a group; the input is static screenshots, so issues that appear only through interaction
are out of reach by design. Preprint, not peer reviewed as far as found.

**Takeaways for Everygraph.**
- Screenshot-only agent evaluation finds a small, different subset of what experts find,
  and is weakest on interaction heuristics (control, efficiency), which matter most for a
  zoomable map. With `duan-2024-uifeedback`, this argues that m5-06's agent sessions must
  act (drive the viewer through Playwright) and read the accessibility tree, not judge
  screenshots. Where: m5-06 acceptance, `design/DECISIONS.md` "Usability, accessibility and
  hardware checks". Cost: none beyond the session design. Test: compare a screenshot-only
  pass and an interactive pass on the same viewer states; count issues each finds that a
  reviewer accepts.
- A quarter of findings are false: every agent finding needs a second reader before it
  becomes an issue.

**Safe claims and do-not-claim.** Safe: "in one study GPT-4o found 21% of the experts'
issues from screenshots, with 24% false positives". Do not claim a general recall figure
for LLM heuristic evaluation; n = 1 system.

**Citation leads.** Their related work on LLM heuristic evaluation (Duan 2024; Zhong?);
2025–2026 follow-ups on multimodal heuristic evaluation.

**Decision proposed.** adopt (as a caution in the session protocol).
