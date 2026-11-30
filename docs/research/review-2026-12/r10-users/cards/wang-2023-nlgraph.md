---
id: wang-2023-nlgraph
title: "Can Language Models Solve Graph Problems in Natural Language?"
authors: Heng Wang, Shangbin Feng, Tianxing He, Zhaoxuan Tan, Xiaochuang Han, Yulia Tsvetkov
year: 2023
venue: NeurIPS 2023
arxiv: 2305.10037
record: arxiv:2305.10037
fulltext: https://arxiv.org/pdf/2305.10037
local: /home/tux/graphlab/papers/r10-users/2023-wang-nlgraph.pdf sha256:b2ea3c68bea575ee28630810acac7566f8d590e2363840a87a72a315ff3d45dd
read: full
read_parts: [§1–7, Tables 1–5, Fig. 1–5, Limitations, App. D–E captions and text (Tables 6–10, Fig. 6), App. E.2 GPT-4 qualitative tables skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [fatemi-2024-talklikeagraph, tang-2025-grapharena, li-2024-prograph, jin-2024-llmgraphsurvey]
---
**Problem and contract.** Can an LLM solve graph problems when the graph is written as text
in the prompt? No tools, no code. Eight tasks: connectivity, cycle, topological sort,
shortest path, maximum flow, bipartite matching, Hamilton path, one GNN layer.

**How it works.** Random graphs (G(n,p)); easy/medium/hard by size: e.g. connectivity n 5–10,
11–25, 26–35 (Table 1). 5,902 problems in the standard set (used), 29,370 in the extended
set. Answers are checked by a program (validity, optimality) with partial credit for path,
flow and GNN. Main model text-davinci-003; code-davinci-002 in App. E.1; GPT-3.5-turbo and
GPT-4 only on 19 hand-picked problems, qualitatively (App. E.2). Prompting: zero-shot,
few-shot, CoT, zero-shot CoT, least-to-most, self-consistency; plus their "build-a-graph"
and "algorithmic" instructions.

**Results, with their conditions.**
- Accuracy falls with graph size even on simple tasks (Table 2, CoT): connectivity 94.3%
  (easy) → 82.2% (medium) → 77.2% (hard, 26–35 nodes); cycle 84.7 → 63.3 → 53.3 (random =
  50); shortest path exact match 63.9% easy, 29.5% hard.
- Shortest-path accuracy drops as the number of nodes on the optimal path grows (App. D,
  Fig. 6).
- Hard tasks are near zero: topological sort and max flow with CoT are in single digits on
  hard sets (Fig. 2); GNN simulation exact accuracy 31% at best (Table 3).
- Spurious cues: on connectivity, chains (connected nodes of degree 1) and cliques (busy
  nodes not connected) drop accuracy by 23.6 and 7.4 points on average, up to 44.5
  (Table 4). The model counts mentions instead of finding paths.
- Few-shot exemplars do not help on Hamilton path or matching, and more exemplars do not
  help (Fig. 3–4). Build-a-graph and algorithmic prompts add 3.07–16.85 points on cycle and
  shortest path only (Table 5).
- GPT-4: "still far from being a robust reasoner" (App. E.2; 19 cases, no rate).

**Limits.** 2023 models, mostly one model. Graphs of at most 35 nodes. Standard set only
"due to monetary costs". No tool or code condition, so it cannot say how much tools help.
GPT-4 not measured quantitatively.

**Takeaways for Everygraph.**
- Even at 26–35 nodes, a text-only graph gives wrong connectivity about one time in five
  (Table 2). An agent must never be handed an edge list and asked to reason on it.
  m9-02's tools must answer reachability, paths and counts themselves. Where: m9-02 scope
  (already "shortest path", add an explicit "are A and B connected" with yes/no and the
  path length). Cost small.
- The chain/clique result says LLMs read "frequently mentioned" as "central/connected". A
  tool returning a truncated neighbour list invites the same error. Every list result needs
  "shown X of Y" and an explicit note that absence from the list means "not shown", not
  "not connected". Test: an evaluation question whose answer depends on an omitted row.
- Do not rely on prompt tricks in docs ("think step by step about the graph"); the gains
  are small and vanish on harder tasks (Table 5).

**Safe claims and do-not-claim.** Safe: "with the graph as text, text-davinci-003's
connectivity accuracy fell from 94% to 77% as graphs grew from 5–10 to 26–35 nodes, and
models relied on spurious cues (Wang et al. 2023, Tables 2 and 4)". Do not claim these
numbers for current models.

**Citation leads.** GraphArena and ProGraph (2024) as follow-ups with code/tool conditions;
GraphQA (Fatemi); GPT4Graph (Guo et al. 2023, arXiv 2305.15066); Graph-ToolFormer (Zhang
2023, arXiv 2304.11116).

**Decision proposed.** adopt (as evidence for exact tools and "shown X of Y"; do not quote
its numbers for 2026 models).
