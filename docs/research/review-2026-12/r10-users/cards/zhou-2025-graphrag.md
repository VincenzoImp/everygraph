---
id: zhou-2025-graphrag
title: "In-Depth Analysis of Graph-Based RAG in a Unified Framework"
authors: Yingli Zhou, Yaodong Su, Youran Sun, Shu Wang, Taotao Wang, Runyuan He, Yongwei Zhang, Sicong Liang, Xilin Liu, Yuchi Ma, Yixiang Fang
year: 2025
venue: PVLDB 18(13), 5623–5637
doi: 10.14778/3773731.3773738
arxiv: 2503.04338
record: crossref:10.14778/3773731.3773738
fulltext: https://arxiv.org/abs/2503.04338 (v2, 27 Apr 2026)
local: /home/tux/graphlab/papers/human-factors/2025-zhou-graphrag-unified.pdf sha256:b5efb4f2bfa88c4eb48434aed7933798af19b72f94ee3513042ab1742f13a341
code: https://github.com/JayLZhou/GraphRAG (not read)
read: full
read_parts: [§1–10, Tables 1–10, Fig. 2–13; references skimmed; the technical report [74] it defers to was not read]
retrieved: 2026-11-30
area: r10-users
cites: [edge-2024-graphrag, sarthi-2024-raptor, guo-2024-lightrag]
cited_by: []
---
**Problem and contract.** Twelve graph-based RAG methods were never compared under the
same settings. The authors re-implement them in one framework (graph building, index,
operators, retrieval and generation) and test them on 6 "specific" QA datasets (gold
answers) and 5 "abstract" QA datasets (no gold answers).

**How it works.** Five graph types (passage graph, tree, KG, textual KG, rich KG; Table 2)
and 19 retrieval operators in five groups: node, relationship, chunk, subgraph,
community (§6.1, Table 3). Defaults: Llama-3-8B, max 8,096 tokens, greedy decoding,
top-k = 4, BGE-M3 embeddings, 1,200-token chunks (§7.1). Specific QA: accuracy/recall
by "gold answer contained in output". Abstract QA: 125 GPT-4o-generated questions per
dataset, GPT-4o pairwise judge (Edge's protocol) on comprehensiveness, diversity,
empowerment, overall (§7.1). Methods that did not finish in two days are marked "—".

**Results, with their conditions.**
- Specific QA (Table 5): RAPTOR is best or second on most datasets; graph-only retrieval
  (G-retriever, ToG) can be worse than no retrieval (Quality: G-retriever 31.8 vs
  ZeroShot 37.1). Keeping the original text chunks is "crucial" (§7.2 (2)).
- Cost per query, specific QA: VanillaRAG 1–2 s; ToG 35–70 s and 11–17 k tokens;
  agent-style methods (KGP, ToG) are the most expensive (Table 6).
- Index cost: rich KG can take "up to 40×" the tokens of a tree (§7.2 Exp. 2, Fig. 4);
  HotpotQA yields 57,384 communities, so community reports cost about as much as the
  graph itself (Fig. 5).
- Abstract QA: global GraphRAG (GGraphRAG) takes 231–712 s and 130 k–449 k tokens per
  query on four of five datasets (Table 10; Agriculture 712.3 s, 448,762 tokens).
  "57× more time and 210× more tokens" than VanillaRAG on MultihopSum (§7.3 Exp. 2).
- GGraphRAG does not dominate everywhere: on Mix, HLightRAG beats it 85/74/88/86% on
  the four metrics (Fig. 6); on the other four datasets GGraphRAG leads (Figs. 7–10).
- CheapRAG (their variant): vector-filter communities by similarity to the query, then
  map-reduce only over the top communities plus original chunks (§7.3 Exp. 3). Tokens:
  3,784 vs 353,889 on MultihopSum, but 11,720 vs 10,922 on Mix (more than GGraphRAG)
  (Table 10). Against GGraphRAG on "overall" it wins 69, 68, 71% on three datasets and
  is about level or behind on CS (51) and Legal (46) (Fig. 11, as I read the figure: the
  cells are CheapRAG's win rate over the row method; the caption does not say). It loses
  on diversity on three datasets (21–43%). "Better than GGraphRAG" in the text is too
  strong.
- Lessons: high-level summaries help multi-hop and abstract questions (L3, L4);
  community reports beat RAPTOR's chunk-cluster summaries for abstract QA (L4).

**Limits.** One small default model (Llama-3-8B); top-k = 4 for all; LLM-generated
abstract questions and LLM judge with no human check; no confidence intervals or
significance tests anywhere; many details deferred to an unrefereed technical report.
Text corpora only (0.6–13.5 M tokens, Table 4): graphs are extracted by LLMs, not given.
Nothing on exact numeric answers or on graphs of 10⁶+ nodes.

**Takeaways for Everygraph.**
1. m9-02 drill tool: CheapRAG's gain is from *selecting* communities before reading them
   (Table 10). Our drill gets the same effect with no LLM in the loop: the agent reads
   ≤ 64 child region cards and picks. Cost and latency stay bounded by the fan-out cap.
   Test: on the 30-question set, count tool calls and bytes returned for drill vs a
   flat "search all regions" tool.
2. Budgets matter more than method. The spread between methods (1 s to 712 s, 100 to
   449 k tokens per query) dwarfs quality gaps of a few points. m9-02's per-tool byte and
   row limits are the right control; report bytes per answer in the evaluation.
3. "Agent" operators (LLM chooses nodes or edges at each hop: ToG, KGP) cost the most and
   are not the most accurate (Tables 5–6). Prefer tools that do the traversal in the
   engine (k-hop, shortest path, top-k) and return a table, over step-by-step LLM walks.
4. Keep raw data reachable from a summary (L2, §7.2 (2)): a region card must link to its
   nodes and edges by id, so an agent can fetch the detail.

**Safe claims and do-not-claim.** Safe: "In a 12-method comparison, global GraphRAG took
up to 712 s and about 449 k tokens per question (Zhou et al. 2025, Table 10); filtering
communities by relevance first cut tokens up to about 94× on one dataset." Do not say
"CheapRAG is better than GraphRAG" without the per-dataset caveat (Fig. 11), and do not
cite the win rates as accuracy.

**Citation leads.** Technical report [74] (detailed costs, failure cases); Han et al.
2025 RAG vs GraphRAG (arXiv 2502.11371); HippoRAG (2405.14831); G-retriever
(2402.07630); ToG; Chat2Graph (graph-native agent system).

**Decision proposed.** adopt (bounded, engine-side selection before reading, as in
m9-02's drill) — the cost numbers are the useful part; quality claims are LLM-judged.
