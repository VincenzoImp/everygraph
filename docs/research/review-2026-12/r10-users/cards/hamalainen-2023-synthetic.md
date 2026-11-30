---
id: hamalainen-2023-synthetic
title: "Evaluating Large Language Models in Generating Synthetic HCI Research Data: a Case Study"
authors: Perttu Hämäläinen, Mikke Tavast, Anton Kunnari
year: 2023
venue: CHI 2023
doi: 10.1145/3544548.3580688
record: crossref:10.1145/3544548.3580688 (openalex:W4366549000)
fulltext: https://helda.helsinki.fi/server/api/core/bitstreams/a4875562-819f-4fdd-a898-8a091acf9209/content (open repository copy, CC BY)
local: /home/tux/graphlab/papers/r10-users/2023-hamalainen-synthetic.pdf sha256:cc4769cf775a613bc50ba44a0a3b9461bce0ae6d6717a8045ae1d4b9a1bcb161
read: full
read_parts: [abstract, §1–3, Experiment 1 (method, results, Table 3), Experiment 2 (Table 4), Experiment 3, §7 discussion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [agnew-2024-illusion]
---
**Problem and contract.** Can GPT-3 produce open-ended questionnaire answers (here:
"describe experiencing a video game as art") that look like real participants' answers,
and do they carry the same content?

**How it works.** Real answers come from an earlier study (Bopp et al.). Experiment 1: 175
Prolific participants (after exclusions, about 155) judged 20 texts each as written by a
human or by AI. Experiment 2: coding of GPT-3 failure modes. Experiment 3: topic coding and
embedding-distribution comparison (Fréchet distance, precision and recall of coverage) of
real against synthetic answers.

**Results, with their conditions.**
- Human texts were recognised as human 54.45% of the time (95% CI 51.97–56.93); GPT-3
  texts were recognised as AI only 40.45% (95% CI 38.01–42.89): judges took GPT-3 texts as
  *more* human than human texts (Experiment 1).
- Failure modes in synthetic answers include rambling (27.5%), dodging the question
  (20.5%), incomplete answers (15.2%) (Table 4).
- Similar topics appear in both sets, but GPT-3's answers are "considerably less diverse"
  (for example most named the same game, the "Journey bias"), and some topics appear only
  in the synthetic set (§7).
- Authors' conclusion: synthetic data can help ideate and pilot; "any findings must
  obviously always be validated with real data" (abstract).

**Limits.** One topic, one model (GPT-3), text answers only; no behavioural task.

**Takeaways for Everygraph.**
- Fluent, plausible agent reports are not evidence: people could not tell them from real
  ones, yet the content was narrower. An agent session report on Everygraph's viewer will
  read convincingly; its plausibility says nothing about coverage. Where: the formative-only
  rule of `design/DECISIONS.md` "Usability, accessibility and hardware checks" and H4.
- The "less diverse" finding argues for varying the agent runs (different models, prompts,
  task orders) and reporting the union of findings, not a mean success rate.

**Safe claims and do-not-claim.** Safe: "LLM-generated participant data was judged more
human-like than real data but was less diverse (Hämäläinen et al. 2023)". Do not claim it
says anything about task performance or interaction.

**Citation leads.** Argyle et al. 2023 ("Out of one, many"); Aher et al. 2023; Park et al.
2022 social simulacra; later work on LLM persona diversity.

**Decision proposed.** adopt (as evidence for the formative-only rule).
