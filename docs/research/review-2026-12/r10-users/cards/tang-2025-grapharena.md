---
id: tang-2025-grapharena
title: "GraphArena: Evaluating and Exploring Large Language Models on Graph Computation"
authors: Jianheng Tang, Qifan Zhang, Yuhan Li, Nuo Chen, Jia Li
year: 2025
venue: ICLR 2025
arxiv: 2407.00379
record: arxiv:2407.00379
fulltext: https://arxiv.org/pdf/2407.00379 (ICLR 2025 camera-ready version on arXiv)
local: /home/tux/graphlab/papers/r10-users/2025-tang-grapharena.pdf sha256:b29eedd9129ee12ffc2a77a8d056fd1bf17af830d03a5d0b15d838610ec72f0b
read: partial
read_parts: [§1–5 in full, Tables 1–3, Fig. 1–7; appendices A–C (dataset details, task descriptions, extra figures, Tables 4–6) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph, fatemi-2024-talklikeagraph, li-2024-visiongraph]
cited_by: []
---
**Problem and contract.** How well do 2024 LLMs solve graph computations when the graph is
in the prompt as text, and do code writing, fine-tuning or more attempts help? Answers must
contain the solution path, not only a number, so guesses are caught.

**How it works.** Subgraphs sampled by random walk with restart from real graphs (DBLP,
a social network union, DBpedia, OpenFlights, PubChemQC) (§2.1). Ten tasks: 4 polynomial
(common neighbours, shortest distance, connected components, diameter) and 6 NP-complete
(max clique, MIS, MVC, max common subgraph, GED, TSP). 500 small + 500 large graphs per
task; e.g. distance/neighbour 4–19 vs 20–50 nodes, components/diameter 4–14 vs 15–30 nodes
(§2.2). Prompts up to about 6,000 tokens. Scoring: extract the path by regex; check
feasibility by script; compare with the exact optimum; classes correct, suboptimal,
hallucinatory (well-formed but infeasible), missing (§2.3). Ten LLMs, temperature 0.1, one
run each (§3).

**Results, with their conditions.**
- Polynomial tasks, accuracy small → large graphs (Table 1): Claude-3.5-Sonnet 82.2% →
  58.7%; GPT-4o 76.9% → 43.5%. NP-complete, large: every model below 10% (Claude 7.2%).
- Hallucination grows with size: GPT-4o on diameter from 16% at 5 nodes to more than 80%
  at 30 nodes (Fig. 4). Small models hallucinate most on large NP tasks (Gemma-7b 84.0%,
  Llama3-8b 78.2%, Table 1).
- Code writing (Table 3; the text says "Table 2" by mistake): the LLM reads the graph from
  the prompt, writes code and runs it. GPT-4o, polynomial tasks: small graphs accuracy
  falls 76.9% → 62.7%; large graphs rises 43.5% → 51.1% and hallucination falls 37.3% →
  23.0%. DeepSeek-V2, polynomial large: accuracy 24.7% → 38.0%, hallucination 61.1% →
  31.4%. The authors blame the small-graph loss on "errors in extracting graph
  information from text and challenges in code writing" (§3.2).
- CoT: small or negative gains (Fig. 6). More attempts with a checker cut hallucination
  but raise accuracy only on simple tasks (Fig. 7). Fine-tuning helps small polynomial
  tasks most (Table 2).

**Limits.** One run per model, no confidence intervals. Graphs of at most 50 nodes.
"Code writing" is not tool use on a stored graph: the model must first copy the edge list
from the prompt into code, which adds its own errors. Code-writing tested on two models
only. Real-world subgraphs, but tiny.

**Takeaways for Everygraph.**
- The strongest 2024 models lose half their accuracy between 4–19 and 20–50 nodes on
  polynomial tasks when the graph is text (Table 1). Everygraph's graphs are 10^5–10^9
  nodes. Text reasoning is not an option at any useful scale; this is the case for
  m9-02's tools, not for "better prompts".
- Code writing helps on larger graphs but costs accuracy on small ones because the model
  transcribes the graph. A tool on a stored graph removes the transcription step. This is
  the argument for m9-02 tools and for the Python API (stories) over "paste your data".
  Test: in the m9-02 evaluation, also run a baseline where the agent gets the subgraph as
  text; report both.
- Path-based checking (feasibility then optimality) is the right grading for m9-02's
  30 questions and for m8-02's docs check: check the returned object, not a number that a
  wrong path can also produce.

**Safe claims and do-not-claim.** Safe: "with graphs of 20–50 nodes as text, GPT-4o solved
43.5% of polynomial graph tasks, and writing code raised this to 51.1% (Tang et al. 2025,
Tables 1 and 3)". Do not say "code generation solves graph tasks": it is worse on small
graphs here, and tested on two models.

**Citation leads.** GraphWiz (Chen et al. 2024a); GraphToken (Perozzi et al. 2024); CLRS-Text
(Markeeva et al. 2024); ToRA code-for-math (Gou et al. 2024).

**Decision proposed.** adopt (evidence for exact tools; path-based grading for m9-02 and
m8-02 evaluations).
