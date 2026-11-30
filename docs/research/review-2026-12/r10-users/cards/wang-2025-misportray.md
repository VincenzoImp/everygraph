---
id: wang-2025-misportray
title: Large language models that replace human participants can harmfully misportray and flatten identity groups
authors: Angelina Wang, Jamie Morgenstern, John P. Dickerson
year: 2025
venue: Nature Machine Intelligence
doi: 10.1038/s42256-025-00986-z
arxiv: 2402.01908
record: openalex:W4407662298
fulltext: https://arxiv.org/pdf/2402.01908 (v3, 2025-02-03)
local: /home/tux/graphlab/papers/r10-users/2025-wang-misportray.pdf sha256:7fa673a8adbc49ddd822a3508fde25424ff04417e38b9f266cf7fc7fa5635d5d
read: full
read_parts: [abstract, introduction, misportrayal results and Fig. 3, flattening results and Fig. 4–5, essentialization, methods summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Can LLMs prompted with a demographic identity stand in for
participants of that identity?

**How it works.** Four LLMs answer nine questions while prompted as one of 16 identities
(race, gender, age, and disability, including "impaired vision: blind, low vision,
colorblind"). Their answers are compared with answers from 3,200 human participants who
hold the identity (in-group) and with humans asked to imitate it (out-group imitation),
over six similarity metrics. Diversity of answers is compared too.

**Results, with their conditions.**
- *Misportrayal.* On the identity-contingent questions (R1), the persona "person with
  impaired vision" was significantly more like out-group imitations than like in-group
  answers in 18 of 24 metric × model comparisons; on R2, 27 of 48. Similar for non-binary
  people and others (results section, Fig. 3). The authors link this to groups that are
  often talked about by outsiders.
- *Flattening.* LLM answers are less diverse than human in-group answers; raising the
  temperature to 1.4 made GPT-4 incoherent before semantic diversity reached the human
  level (Fig. 4–5).
- Inference-time fixes (identity-coded names instead of labels, higher temperature) reduce
  but do not remove the effects.

**Limits.** Survey-style text questions, not interface tasks; US participants; 2023–2024
models.

**Takeaways for Everygraph.**
- An agent briefed "as a screen-reader user" is the kind of persona this study measured as
  closer to an outsider's imitation than to blind people's own answers. For m5-16 the
  agent session is valid only as an operability check of the keyboard and accessibility
  tree; it must not be briefed or reported as representing blind users. Where: m5-16 text,
  `design/DECISIONS.md` "Usability, accessibility and hardware checks". Cost: wording only.
- m5-06 briefs each agent "as one of the target personas". Personas will make answers
  look varied while flattening them; report per-task findings, not per-persona
  differences.

**Safe claims and do-not-claim.** Safe: "LLM personas of people with impaired vision
answered more like outsiders imitating them than like the group itself (Wang et al.
2025)". Do not claim it measured interface use.

**Citation leads.** Santurkar et al. 2023; Argyle 2023; disability-simulation critiques
cited in the paper (Nario-Redmond et al. 2017).

**Decision proposed.** adopt (wording of m5-06 and m5-16 agent sessions).
