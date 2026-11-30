---
id: lo-2025-misleading
title: How Good (Or Bad) Are LLMs at Detecting Misleading Visualizations?
authors: Leo Yu-Ho Lo, Huamin Qu
year: 2024
venue: IEEE TVCG 31(1) (VIS 2024)
doi: 10.1109/tvcg.2024.3456333
arxiv: 2407.17291
record: openalex:W4402474109
fulltext: https://arxiv.org/pdf/2407.17291 (v1)
local: /home/tux/graphlab/papers/r10-users/2025-lo-misleading.pdf sha256:967c66d5d0d6f0a697583e7a60fa8cd6c41503be064530507a519c82d4f5235f
read: partial
read_parts: [abstract, §1–3, §4 Experiment One (Table 1, prompts 1–3), Experiment Two and Three set-up and summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Can multimodal LLMs (ChatGPT/GPT-4V, Copilot, Gemini, Claude
of early 2024) tell misleading charts from valid ones and name the issue, from a bitmap?

**How it works.** Charts from an earlier corpus of misleading web charts plus valid charts.
Three experiments with nine prompts, from 5 issue types (54 charts: 30 misleading, 24
valid) to 10 issues (N = 60) and 21 issues (N = 150 images).

**Results, with their conditions.** Experiment One, prompt 1 (Table 1, §4): most models
labelled almost every chart "misleading": high recall, low precision; the best model
classed only 3 of 12 valid test charts as truthful. A Likert prompt made Copilot answer
"neither" in 78% of cases. Chain-of-thought and issue checklists improved naming of
issues; truncated axes, dual axes and 3D effects were caught; a missing title never was.
The authors' summary is positive about chart comprehension.

**Limits.** Small, web-sourced chart sets; static charts; models of mid-2024; the scoring
changed between experiments (accuracy then F1), which makes the experiments hard to compare.

**Takeaways for Everygraph.** An LLM asked "is anything wrong here?" tends to find
something. An agent heuristic review of the map will over-flag; the protocol should ask
for specific, checkable claims (which element, which rule, what was expected) and a
second reader should reject the rest. Where: m5-06's heuristic evaluation, m5-12 (honest
map) if an agent is used to look for misleading cues. Cost: none.

**Safe claims and do-not-claim.** Safe: "LLMs asked to judge charts over-reported
problems: high recall, low precision on valid charts (Lo and Qu 2024, Table 1)". Do not
cite it as showing LLMs detect misleading visualizations reliably.

**Citation leads.** Lan & Liu 2024 (misleading charts corpus); Bendeck & Stasko 2024 (GPT-4
visualization literacy); VLAT; Fan et al. linting of charts.

**Decision proposed.** adopt (protocol caution).
