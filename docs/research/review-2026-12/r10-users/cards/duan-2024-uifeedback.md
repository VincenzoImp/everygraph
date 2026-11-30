---
id: duan-2024-uifeedback
title: Generating Automatic Feedback on UI Mockups with Large Language Models
authors: Peitong Duan, Jeremy Warner, Yang Li, Björn Hartmann
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642782
arxiv: 2403.13139
record: openalex:W4393064140
fulltext: https://arxiv.org/pdf/2403.13139 (v1)
local: /home/tux/graphlab/papers/r10-users/2024-duan-uifeedback.pdf sha256:74418e8876d9fffb3b74f38f4a13641b1c389d6085b1cb6e945eabc7600f699f
read: full
read_parts: [§1–3 (tool, prompt), §3.5 model comparison, §4 study method, §5.1–5.2 (Table 2, Fig. 6–7), §5.4 weaknesses, §6 discussion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [guerino-2025-gpt4oheuristic]
---
**Problem and contract.** Can an LLM (GPT-4) run a heuristic evaluation of a UI mockup
against a written list of heuristics (Nielsen's ten, a visual set, a grouping set), and how
does it compare with human evaluators?

**How it works.** A Figma plugin sends the mockup as a JSON tree of layers (names, types,
bounds, text), not as an image, plus the heuristics text. GPT-4 returns violations, which a
second call rephrases. Three studies (Fig. 5): (1) a performance study, 3 designers rate
accuracy and helpfulness of GPT-4's suggestions on 51 mockups (about 765 ratings);
(2) a heuristic evaluation by 12 design experts on 12 mockups (6 experts per mockup),
compared with GPT-4's output; (3) an iterative usage study, 12 other designers revise 3
mockups each with the tool.

**Results, with their conditions.**
- Performance study (§5.1): 52% of suggestions rated accurate, 19% partly accurate, 29%
  not accurate; 49% helpful or very helpful. Agreement between the 3 raters was slight:
  Fleiss' κ = 0.112 (accuracy), 0.100 (helpfulness).
- Against experts (§5.2, Table 2): ground truth of 100 distinct violations on 12 UIs; 62
  found only by experts, 29 by both, 9 only by GPT-4. GPT-4: precision 0.603, recall 0.380,
  F1 0.466. One average human evaluator: precision 0.829, recall 0.336, F1 0.478.
- Per heuristic (Fig. 7): best on "recognition rather than recall", "match between system
  and real world", "consistency and standards"; poor on "aesthetic and minimalist design".
- Weaknesses named by experts (§5.4, interviews): GPT-4 misses most "global" violations
  (layout-wide problems), has limited visual understanding because it reads JSON, and weak
  knowledge of design conventions.
- GPT-3.5, Claude 2 and PaLM 2 did much worse than GPT-4 in a pilot (§3.5).

**Limits.** Static mockups, no interaction, no task. Input is a structural JSON, which
needs well-named layers. Ground truth is the union of 12 experts plus GPT-4's own helpful
finds, so recall figures depend on that union. Slight rater agreement makes the accuracy
percentages soft. Models of early 2024.

**Takeaways for Everygraph.**
- An agent heuristic pass finds about as many problems as one human evaluator (recall
  0.38 vs 0.34) but with more false alarms (precision 0.60 vs 0.83), and finds a different
  subset. That supports the DECISIONS row's use of agents to find problems, and its rule
  that they do not certify absence. Where: `design/DECISIONS.md` "Usability, accessibility
  and hardware checks"; m5-06, m8-08. Cost: none beyond triage time.
- Run several independent agent evaluators and take the union (as with human evaluators,
  Nielsen–Landauer); triage every finding by a second reader, since about 4 in 10 are wrong.
  Cheapest test: two agent passes on `design/preview/style/viewer.html`; count the overlap
  and the share a reviewer rejects.
- Give the agent structure (the accessibility tree, DOM), not only pixels: GPT-4 did well
  on structural heuristics from the layer tree and missed layout-wide problems.

**Safe claims and do-not-claim.** Safe: "an LLM heuristic evaluation found 38% of a pooled
set of violations, about the recall of one expert, at lower precision (Duan et al. 2024,
Table 2)". Do not claim: that an LLM heuristic evaluation is equivalent to an expert's, or
that it finds interaction or flow problems; nothing here covers interaction.

**Citation leads.** Guerino et al. 2025 (GPT-4o from screenshots); Nielsen & Molich 1990;
Hertzum & Jacobsen evaluator effect; CrowdCrit (Luther et al. 2015).

**Decision proposed.** adopt (as a formative triage tool, several runs, second reader).
