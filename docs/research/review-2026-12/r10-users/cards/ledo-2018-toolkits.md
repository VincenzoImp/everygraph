---
id: ledo-2018-toolkits
title: "Evaluation Strategies for HCI Toolkit Research"
authors: David Ledo, Steven Houben, Jo Vermeulen, Nicolai Marquardt, Lora Oehlberg, Saul Greenberg
year: 2018
venue: CHI 2018 (Proceedings of the 2018 CHI Conference on Human Factors in Computing Systems), paper 36
doi: 10.1145/3173574.3173610
record: crossref:10.1145/3173574.3173610
fulltext: author copy already in the earlier review's store (published layout, "Published at ACM CHI 2018")
local: /home/tux/graphlab/papers/human-factors/2018-ledo-toolkit-evaluation.pdf sha256:3c5230a6d52a1eb312c6f0db2c0c99ab01bf606a9b322b506dbfecfe86d4ab63
read: full
read_parts: [abstract, Introduction, What is a toolkit, Methodology, Types 1–4 with challenges and opportunities, Discussion, Limitations, Conclusions; Tables 1–2 not readable in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [greenberg-2008-harmful]
cited_by: []
---
**Problem and contract.** How are HCI toolkits evaluated, and what does each strategy
show? A meta-review of 68 toolkit papers: 58 from CHI, UIST, DIS, Ubicomp, TEI,
MobileHCI since 2000 (keywords toolkit, design tool, prototyping tool, framework, API),
plus 10 chosen for impact (D3, Piccolo/Jazz, Context Toolkit) (Methodology). The authors
all build toolkits and say this may bias them (Limitations).

**How it works.** One author open-coded a subset; four others did focused coding of all 68;
codes grouped into four strategies (Methodology). The counts are frequencies, "not
necessarily indicative of a strategy's overall appropriateness" (Methodology).

**Results, with their conditions.**
- Demonstration: 66 of 68 papers; alone in 19, combined in 47 (Type 1). Techniques: novel
  examples, replicated examples, case studies (5 of 68), design-space exploration, how-to
  scenarios.
- Usage studies: 35 of 68; alone in only 1; combined with demonstration in 33 and with
  technical evaluation in 9 (Type 2). Techniques: usability study, A/B comparison,
  walkthrough demonstration, observation, take-home study; Likert questionnaires;
  interviews (12 papers).
- Technical performance: 18 of 68 (Type 3): thresholds (e.g. 30 fps), state of the art
  (e.g. D3 page load time).
- Heuristics: always combined with other methods; none of the papers used external
  evaluators (Type 4). Risk named: self-fulfilling heuristics, cherry-picking.
- Discussion: narrow usability studies with artificial tasks, small samples and
  non-representative users are "a widespread application of a weak mixed method approach"
  that may support unwarranted general usability claims ("Usability Studies (Still)
  Considered Harmful Some of the Time"). Evaluation success did not track toolkit success
  (Context Toolkit, D3).
- **Correction to `sota-human-factors.md` § 2:** it says "demonstration 47, usage studies
  35". 47 is the number of papers that combined demonstration with other methods;
  demonstration appears in 66 of 68. Usage 35 is right.

**Limits.** Sample of published papers only; one paper per toolkit; coding agreement not
reported; no outcome measure links a strategy to impact; recommendations are opinion.

**Takeaways for Everygraph.**
- Everygraph is a toolkit (Python/CLI engine) plus an application (viewer). For the
  engine, the paper backs what the plan already does: demonstrations (the ten user stories
  of `docs/api-sketch.md` § 1 as how-to scenarios and replicated examples), technical
  benchmarks against the state of the art, and a heuristic pass that is honest about which
  heuristics are dropped (Type 4 "Transparency"). Where: m7-10 tutorials, m8-08 release.
- For m8-08's gate: an agent walkthrough by the authors' own tooling is a heuristic pass
  by insiders, the case the paper flags as biased (Type 4: no external evaluators). Name it
  so, and keep an external review after 0.1, as the plan does.
- "Take-home study" (Type 2, technique 5) is a cheap way to get people after 0.1: give a
  few early adopters the package and a week, collect what they build and where they got
  stuck. It answers "who can use it" better than a 5-task lab session.
- State the claim first and pick the method from it ("if the evaluation were removed, what
  would the paper lose?", Discussion). Applied to m5-06: the claim is "a new user can find
  a node, describe its community and find a connection without help"; the method should
  measure that and nothing wider.

**Safe claims and do-not-claim.** Safe: "in 68 toolkit papers, demonstration was used in 66
and usage studies in 35 (Ledo et al. 2018)". Do not cite "demonstration 47" as the
demonstration count.

**Citation leads.** Olsen 2007 (UIST, usability trap, toolkit heuristics); Blackwell &
Green cognitive dimensions questionnaire; Myers, Hudson & Pausch 2000 "Past, present and
future of user interface software tools"; Hartmann et al. 2006 d.tools ("first-use study");
data at https://github.com/davidledo/toolkit-evaluation.

**Decision proposed.** adopt (claim-first choice of method; label the m8-08 walkthrough an
insider heuristic pass; consider a take-home study after 0.1).
