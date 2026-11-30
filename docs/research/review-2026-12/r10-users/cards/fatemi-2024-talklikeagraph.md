---
id: fatemi-2024-talklikeagraph
title: "Talk like a Graph: Encoding Graphs for Large Language Models"
authors: Bahare Fatemi, Jonathan Halcrow, Bryan Perozzi
year: 2024
venue: ICLR 2024 (read as arXiv v1, 6 Oct 2023)
arxiv: 2310.04560
record: arxiv:2310.04560
fulltext: https://arxiv.org/abs/2310.04560 (v1)
local: /home/tux/graphlab/papers/human-factors/2024-fatemi-talk-like-a-graph.pdf sha256:05f40545ecb407caf4c1f12470677d6f0e4fd344aa8a4380b6e3c404b16cf983
read: full
read_parts: [§1–6, Tables 1–5, Fig. 1–4, App. A.1–A.5 (Table 6 read; Tables 7–11 skimmed); references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph]
cited_by: [jin-2024-llmgraphsurvey, tang-2025-grapharena, li-2024-prograph]
---
**Problem and contract.** How well does a frozen, black-box LLM answer basic questions
about a graph written as text, and how much does the way the graph is written matter?
The paper introduces GraphQA: edge existence, node degree, node count, edge count,
connected nodes, cycle check, disconnected nodes (App. A.2).

**How it works.** Graphs of **5 to 20 nodes** from ER, BA, SFN, SBM (500 each) and
path, star, complete (100 each), generated and answered with NetworkX (App. A.4). Nine
text encodings: integer ids with "(i, j)" pairs (Adjacency) or "node i is connected to
…" lists (Incident), English names with friendship or co-authorship sentences, TV
characters, politicians, letters with arrows (Expert) (Fig. 2, App. A.1). Prompts:
zero-shot, zero-CoT, few-shot, CoT, CoT-BAG. Models: PaLM 62B (main), PaLM 2 XXS–L.
Temperature 0. No tool use and no code generation are tested.

**Results, with their conditions.**
- **What "4.8% to 61.8%" is.** It is the δ column of Table 1: the absolute gap, in
  percentage points, between the best and the worst encoding for one task and one prompt
  (PaLM 62B, ER graphs). The smallest δ is 4.8 (edge count, zero-shot and zero-CoT); the
  largest is 61.8 (node degree, CoT-BAG: Incident 75.2% vs Social network 13.4%). It is
  **not** a range of accuracies, and not a gain from a tool.
- Accuracies are low on most tasks. Best edge count anywhere in Table 1: 25.2%
  (Adjacency, CoT). Connected nodes: 53.8% at best (Incident, zero-shot); 4.0% with the
  Friendship encoding. Edge existence and cycle check fall *below* the majority baseline
  (no edge 53.96% of the time; cycle 81.96%) (§3.1.1).
- Disconnected nodes: 0.5% zero-shot, about 0% with the other prompts (§3.5).
- Graph structure changes accuracy: cycle check 91.7% on complete graphs, 5.9% on paths
  (zero-shot, Table 4) — the model has a prior that graphs have cycles. Edge existence
  19.8% on complete graphs (Table 4).
- Zero-CoT is worse than zero-shot on these simple tasks (Table 1). Bigger PaLM 2 models
  do better, but none beats the majority baseline on edge existence (Fig. 3).
- Wording the question as an application ("how many friends") helps some tasks (Table 2:
  edge existence 42.8 → 60.8 for PaLM 2 XXS zero-shot).

**Limits.** 2023 models (PaLM 62B, PaLM 2); tiny graphs (≤ 20 nodes); synthetic graphs;
one run at temperature 0, no intervals; the camera-ready may differ from v1 (not
checked). No comparison with tool calls or code, so the paper does not itself show that
tools do better — that is our inference.

**Takeaways for Everygraph.**
1. Correct the citation in m9-02 and `sota-human-factors.md` § 2: say "on 5–20-node
   graphs, the gap between the best and worst text encoding reached 4.8 to 61.8
   percentage points per task (PaLM 62B, Table 1)", not "accuracy 4.8% to 61.8%".
2. The case for exact tool answers rests on the absolute numbers: even at ≤ 20 nodes,
   edge counts were right at most about 25% of the time and "who is not connected" about
   never. An agent must never count, sum or check absence from a listing we return. Every
   m9-02 tool that returns rows must also return the exact totals (rows, total matching,
   truncated yes/no), so the agent copies a number and does not compute it.
3. Absence is the weakest point (§3.5). A truncated neighbour list invites the false
   inference "not listed = not connected". The truncation flag and "shown X of Y" must be
   in every result, and m9-02 needs an "is there an edge / path between A and B" tool
   that answers yes or no exactly.
4. Labels shape answers (names vs integers change results, Table 1). Keep ids stable and
   plain; labels go in a separate, marked field (also the injection point, see
   greshake-2023-injection).
Cost: none beyond m9-02 scope. Test: in the 30-question set, include absence and count
questions over truncated results; count wrong numbers.

**Safe claims and do-not-claim.** Safe: "LLMs given small graphs as text answered basic
structure questions poorly, and the text encoding alone moved accuracy by up to 61.8
points (Fatemi et al., ICLR 2024, Table 1)." Do not claim the paper tested tools, large
graphs, or current models.

**Citation leads.** NLGraph (wang-2023-nlgraph); GraphToken (Perozzi et al. 2024, "Let
your graph do the talking"); GraphArena; follow-ups measuring tool or code use on
GraphQA tasks.

**Decision proposed.** adopt (as evidence for exact tool answers, totals and truncation
flags), with the corrected wording.
