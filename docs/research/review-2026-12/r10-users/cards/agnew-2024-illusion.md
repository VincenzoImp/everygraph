---
id: agnew-2024-illusion
title: The Illusion of Artificial Inclusion
authors: William Agnew, A. Stevie Bergman, Jennifer Chien, Mark Díaz, Seliem El-Sayed, Jaylen Pittman, Shakir Mohamed, Kevin R. McKee
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642703
arxiv: 2401.08572
record: openalex:W4396833703
fulltext: https://arxiv.org/pdf/2401.08572 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-agnew-illusion.pdf sha256:5e67718301ded132df085fd0a14e5addf80fe64d9d9577c02a31259471606fb0
read: full
read_parts: [abstract, §1, §3 (scoping review of 13 proposals and motivations), §4.1 practical obstacles, §4.2 intrinsic challenges, §5]
retrieved: 2026-11-30
area: r10-users
cites: [hamalainen-2023-synthetic, gerosa-2024-substitute]
cited_by: []
---
**Problem and contract.** A critical scoping review of at least thirteen proposals (and
several products) to replace human participants with LLMs in AI development, psychology and
user research.

**How it works.** Thematic content analysis of the proposals' stated motivations, then an
argument from the technical limits of LLMs and from the values of participatory research.

**Results, with their conditions.** Motivations found (§3.1): lower cost and higher speed,
more demographic diversity, and protection of participants from harm. Practical obstacles
(§4.1): hallucination; "value lock-in" to the training period; poor modelling of minority
and non-WEIRD views (LLMs most readily simulate liberal, educated, high-income people);
no access to non-verbal measures (reaction time, eye movement). Intrinsic conflicts (§4.2):
substitution cannot deliver *representation* of participants' interests, *inclusion* (a
share of power in design), or the *understanding* researchers gain from engaging with
people. The authors grant that protecting participants from harm can justify limited use.

**Limits.** An argument and a review, not an experiment; no measurement of agent
performance on usability tasks.

**Takeaways for Everygraph.**
- Simulating a disabled user with an agent is the case the paper warns about most: it
  replaces the people whose inclusion accessibility work exists for. m5-16's agent session
  that acts "as a screen-reader user would" can check that the structure is operable; it
  cannot stand in for screen-reader users. The current wording of m5-16 ("usable with a
  screen reader" only after a session with screen-reader users) is right and should stay.
- Reaction time and effort are not observable from an agent: m5-06's KLM-based time is a
  model of expert time, not a measurement of anyone.

**Safe claims and do-not-claim.** Safe: "proposals to replace participants with LLMs
conflict with representation, inclusion and understanding (Agnew et al. 2024)". Do not
cite it for a number.

**Citation leads.** Argyle 2023; Dillion 2023; Aher 2023; Santurkar 2023 ("Whose opinions
do language models reflect?").

**Decision proposed.** adopt (as the principle behind the formative-only rule).
