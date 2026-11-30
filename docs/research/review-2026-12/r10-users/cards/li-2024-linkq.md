---
id: li-2024-linkq
title: "LinkQ: An LLM-Assisted Visual Interface for Knowledge Graph Question-Answering"
authors: Harry Li, Gabriel Appleby, Ashley Suh
year: 2024
venue: IEEE VIS 2024 (short paper)
doi: 10.1109/vis55277.2024.00031
arxiv: 2406.06621
record: crossref:10.1109/vis55277.2024.00031
fulltext: https://arxiv.org/pdf/2406.06621 (v2, author's version)
local: /home/tux/graphlab/papers/r10-users/2024-li-linkq.pdf sha256:e4082e88fe7dfd8e8986d0d2fc3fc4751449129223c71a3280fc90a3449d5e51
code: https://github.com/mit-ll/linkq (not read)
read: full
read_parts: [§1–7, Fig. 1–3, Table 1; supplemental material not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** People who are not fluent in SPARQL want answers from a knowledge
graph (Wikidata). An LLM writes the query, but LLMs invent entity IDs (Fig. 2: ChatGPT wrote
three failing queries in a row with wrong IDs, e.g. "wd:Q98" for gold medal, which is the
Pacific Ocean). LinkQ makes the LLM look IDs up in the graph and shows the user what it
found, so answers come only from graph data.

**How it works.** A state machine (Fig. 3): the LLM clarifies vague questions; then it asks
the system to fuzzy-search entities, list an entity's properties and relations, and traverse
multi-hop paths through the Wikidata API (§3.2); only then it writes the query, with an
explanation of how the question maps to the query (§3.3). The user sees a preview before
running it (G3): a query editor with history, an entity-relation table (ID, label,
description for each ID in the query), and a query graph (triple patterns drawn as a
node-link graph; known entities blue, unresolved variables orange) (§4.1). Results: an
exportable table plus an LLM summary; for empty results the LLM guesses what went wrong
(§4.3). GPT-4, chosen over Code Llama and Mistral as "most consistent" (no data shown).
About 10–15 s per question (§3.3).

**Results, with their conditions.** A demonstration with five data scientists who work with
KGs (two of them had helped design the system), three use cases, six fixed questions
(Table 1), plus free-form questions, then a semi-structured interview (§5). Observations:
participants caught a wrong ID (Best Director instead of Best Picture) through the
entity-relation table; Q6 gave a syntactically correct but wrong answer (a feet/metre unit
error), flagged by the LLM summary; in free-form questions meant to break it, "2/3 cases"
gave correct SPARQL and IDs (§5.1; the count of questions is not given). All participants
said the table and query graph, being from the KG, raised their confidence; one forgot which
output came from the LLM and which from the KG and asked for a visual distinction; none
wanted more charts (§5.2).

**Limits.** Formative demonstration, not an evaluation: n = 5, two co-designers, no tasks
timed, no accuracy rate, no baseline (the authors defer a comparison with RAG and NLP
approaches to future work, §6). "Increase trust" is self-report; nobody measured whether the
table makes users catch more errors. The authors note "a great deal of necessary
hand-holding" of the LLM (§6). One KG (Wikidata) with a good search API.

**Takeaways for Everygraph.**
- Show the work, separate the sources. The useful pattern is: every number an agent states
  is traceable to a tool call, and the user can see the calls and their exact results apart
  from the LLM's prose. For m9-02: each tool result carries the call (tool, arguments,
  budget, truncated flag) and a stable "open this on the map" link; the docs recommend hosts
  show them. Where: m9-02 scope; also the evaluation (check that numbers in the answer
  equal numbers in some tool result). Cost small. Evidence level: a 5-person demo, so this
  is a design choice, not a proven effect.
- ID lookup before use. LinkQ's main fix is that the LLM never invents IDs; it searches,
  then uses returned IDs. Everygraph's search tool should return ids with label, kind and
  region path, and other tools should reject unknown ids with a "did you mean" list
  (`ux-contract` § 6.1 style). Test: an evaluation question with an ambiguous label.
- Mark LLM text vs engine data visually (the one participant who confused them). This
  applies if the viewer or a notebook widget ever shows agent output.
- Does not support "agents need a map view": participants wanted no extra charts.

**Safe claims and do-not-claim.** Safe: "LinkQ grounds LLM-written KG queries by making the
LLM look up IDs and by showing users the resolved entities and the query structure; five KG
practitioners found this useful (Li et al. 2024)". Do not claim it improves accuracy or
error detection: nothing was measured.

**Citation leads.** Li et al. 2023 "Knowledge graphs in practice" (same group, TVCG); Lissandrini
et al. 2022 "Knowledge graph exploration systems: are we lost?" (CIDR); text-to-SPARQL
benchmarks (e.g. LC-QuAD 2.0); Mitra et al. conversational visualization interfaces.

**Decision proposed.** adopt (as a design pattern for m9-02: traceable calls, ID lookup,
"open on the map" links), labelled as formative evidence.
