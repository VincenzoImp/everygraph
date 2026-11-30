---
id: behrisch-2026-graphpolaris
title: "GraphPolaris: a system for query, analysis, and visualization of graph databases"
authors: Michael Behrisch, Sjoerd Vink, Leonardo Christino, Remco Chang
year: 2026
venue: arXiv preprint; the PDF states it is the author's version of an IEEE TVCG article (DOI placeholder)
arxiv: 2607.12845
record: arxiv:2607.12845
fulltext: https://arxiv.org/pdf/2607.12845 (v1, 2026-07-14)
local: /home/tux/graphlab/papers/r10-users/2026-graphpolaris.pdf sha256:c8432ec5fcd544c5f81067c7b708ea585231741761cdca4ad104bd3d73a4522b
read: partial
read_parts: [abstract, §1, §2–3 (formative survey and design priorities R1–R4), Fig. 2–3; system, MILC deployment and §8 limitations not read]
retrieved: 2026-11-30
area: r10-users
cites: [li-2023-kgpractice]
cited_by: []
---
**Problem and contract.** A no-code visual query and analysis system for graph databases.
This card covers only its formative survey, which is the part about practitioners.

**How it works.** Online survey, 17 questions, built on li-2023-kgpractice; N = 18 people
with experience of graph visualization or databases, recruited through the authors'
networks; self-selected, "skewed toward technically experienced practitioners"; thematic
analysis (§2–3). Full questionnaire in an appendix (not read).

**Results, with their conditions.** N = 18:
- Ranked pain points (Fig. 2): real-time exploration first and less dependence on
  technical colleagues second; tool complexity and learning query languages lower. The
  text reports e.g. "mean: 7, avg: 6.12", a labelling error (probably median and mean).
- Feature importance, 1–5 (Fig. 3): several visualization types (median 4, mean 3.9);
  sharing queries and results (median 4, mean 3.3); real-time feedback, collaboration,
  database integration, export (median 3); automated insights (2.5), no-code analytics
  (2), mobile (2) lowest.
- Themes: 10 build graphs from tables in libraries (NetworkX, igraph, SNAP); only 7 use a
  graph database with libraries; 7 struggle to make meaningful pictures of complex
  relations and fall back to tables; 7 say tools do not meet their needs.

**Limits.** 18 self-selected technical respondents; Likert medians on a small sample; no
statistics; the authors themselves read it as "practitioner context rather than as
representative evidence". Graph-database framing.

**Takeaways for Everygraph.** It replicates, at small scale, three points of older
studies: people build graphs from tables with Python libraries (our story 1 and 6 path),
they fall back to tables (li-2023-kgpractice), and they rank automatic insight low
(alspaugh-2019-futzing). Sharing results ranks high: our shared `.egmap` plus tables in
Arrow cover it. Nothing new to build; use only as corroboration, never alone.

**Safe claims and do-not-claim.** Safe: "a 2026 survey of 18 practitioners ranked
real-time exploration and sharing high and automated insights low". Do not cite as
representative.

**Citation leads.** Its MILC deployment (22 months) might be worth reading for workflow
evidence; Lissandrini et al. on KG exploration; Dagstuhl 22031.

**Decision proposed.** monitor.
