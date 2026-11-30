---
id: shneiderman-2006-mils
title: "Strategies for evaluating information visualization tools: multi-dimensional in-depth long-term case studies"
authors: Ben Shneiderman, Catherine Plaisant
year: 2006
venue: BELIV 2006 (AVI workshop Beyond time and errors), Venice
doi: 10.1145/1168149.1168158
record: crossref:10.1145/1168149.1168158
fulltext: https://www.cs.umd.edu/users/ben/papers/Shneiderman2006Strategies.pdf (author copy, 7 pages)
local: /home/tux/graphlab/papers/r10-users/2006-shneiderman-mils.pdf sha256:861f73302a46e2c7b6f7b4543d5ec9b7b20ae8b4c7df03cda487415a47b12001
read: full
read_parts: [Abstract, §1–7; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: [plaisant-2004-challenge]
cited_by: [lam-2012-scenarios, isenberg-2013-practice]
---
**Problem and contract.** A method proposal. Infovis use is creative, long and rare in its
discoveries, so short lab tests miss it. The paper proposes MILCs: multi-dimensional
(observation, interviews, surveys, logging), in-depth (researcher becomes a partner),
long-term (from training to proficient use), case studies (few experts, own problems,
own environment) (§1). Efficacy is judged by usage and by the experts' professional
success (Abstract).

**How it works.** Historical review of evaluation (§2); infovis challenges (§3, after
Plaisant 2004); ethnographic guidelines for HCI (§5); MILC guidelines (§6):
- Prerequisite: the tool is "developed and tested sufficiently with usability studies to
  remove obvious problems", with import/export, saving, logging (§6).
- 3–5 domain experts with varied goals, staggered start, expect dropouts; weeks to months.
- Document the current tool or method being replaced and each version of the new tool.
- Define what professional success means for each user (a paper, a discovery).
- Schedule: long, frequent visits first, then shorter ones.
- Instrument the tool (features used, frequency, datasets) with permission; a log book for
  users; training to expert level; a person to answer questions.
- Encourage users to use the best tool for the task, not the studied one (against pleasing
  the researcher). Modify the tool as needed. Users check the reports.
- Triangulate: if observation, interviews and logs agree that a feature is used, claim
  value with more confidence (§6, end).

**Results, with their conditions.** The single worked example (§4, citing Seo and
Shneiderman 2006, HCE rank-by-feature): 5 expert users, up to 6 weeks each, 1 hour per
week; 2 dropped out; 3 remained (biologist, statistician, meteorologist). They received
extra help and requested changes were made. The paper says all three made "important
scientific discoveries" (e.g. a gene–body-composition association). No measures, no
comparison condition. hcibib counts: "ethnographic" 8 (1980s), 90 (1990s), 118 (2000–2006);
"longitudinal" 17, 67, 35 (§2).

**Limits.** A proposal, not a validation of the method. One example, 3 completers, with the
researchers helping, so effects of the tool and of the researchers' help are confounded;
the authors note the clash with non-interference (§4). Success is hard to trace to a tool
(§6). Selection: willing experts. No reliability of the qualitative analysis. Large MILCs
(3–10 researchers, 1–3 years, §6–7) are beyond a small project.

**Takeaways for Everygraph.**
1. *A modest MILC is the right shape for the post-0.1 study with people, for the core
   question.* Everygraph's map is for exploring large graphs over days, on the analyst's
   own data. That is VDAR (lam-2012-scenarios §6.2). A MILC: 3–5 analysts (e.g. the
   owner's research contacts on blockchain, Telegram or Nostr graphs), 4–6 weeks, one
   session per week, a log book, and opt-in local usage logs. Where: DECISIONS row
   (replace "a study with real people is advisable after 0.1" by naming this design beside
   the n ≥ 20 task study); a new issue after m8-08. Cost: about 1 hour per analyst per week
   for the owner plus analysis; needs the owner's hands. Risk: dropouts (2 of 5 in the
   example), demand effects (the analysts know the author).
2. *Its prerequisite matches the current plan.* MILCs assume obvious usability problems are
   removed first (§6). The agent sessions, heuristic review and axe-core of m5-06 are a
   reasonable, cheap way to do that removal. They are the filter before people, not the
   evidence.
3. *Logging needs a privacy decision.* Everygraph is local; usage logs of an analyst's
   graph session may reveal the data (node names in searches). If logging is used in a
   study, log only event types and counts, never labels, and only with opt-in. Link to the
   "What a shared map reveals" row.
4. *Define success per analyst in advance* (§6): e.g. "found a community structure they
   then reported" or "used the map instead of their previous tool in week 4". Falsifiable:
   if by week 4 the analysts no longer open the map, the claim of value fails.

**Safe claims and do-not-claim.**
- Safe: "Long-term case studies with 3–5 experts are a recognised way to evaluate infovis
  tools in use (Shneiderman–Plaisant 2006)."
- Do not claim MILCs are validated or that they prove a tool causes discoveries; the paper
  says tracing success to a tool is hard.
- Do not cite the HCE example as evidence of effect size; it has 3 completers and no
  comparison.

**Citation leads.** Seo and Shneiderman 2006, rank-by-feature case studies (TVCG 12(3));
Shneiderman et al. 2006 Creativity Support Tools workshop report; Saraiya et al. 2004/2006
insight studies; Valiati et al. 2008 "Using MILCs for infovis evaluation" (BELIV 2008,
doi 10.1145/1377966.1377978), three MILC case studies; Yin on case study research.

**Decision proposed.** defer — to after 0.1, as named in the DECISIONS row: a modest MILC
(3–5 analysts, 4–6 weeks) for the exploration claim, with the n ≥ 20 study kept only for
task-rate claims.
