---
id: jin-2024-llmgraphsurvey
title: "Large Language Models on Graphs: A Comprehensive Survey"
authors: Bowen Jin, Gang Liu, Chi Han, Meng Jiang, Heng Ji, Jiawei Han
year: 2024
venue: IEEE Transactions on Knowledge and Data Engineering (TKDE) 2024
doi: 10.1109/tkde.2024.3469578
arxiv: 2312.02783
record: crossref:10.1109/tkde.2024.3469578
fulltext: https://arxiv.org/pdf/2312.02783 (v4, 20 Nov 2024)
local: /home/tux/graphlab/papers/r10-users/2024-jin-llmgraphsurvey.pdf sha256:71045b4c3156ebd94d62d8869fc7befa631116d4f4ea0426d771e79918428cad
read: partial
read_parts: [abstract, taxonomy figure (Fig. 2 text), §4 pure graphs (4.1 direct answering, 4.2 heuristic reasoning, 4.3 algorithmic reasoning, 4.4 discussion), §5.1.1 graph as sequence, §5.1.4 discussion ("graph as code sequence"), §8 future directions; §5.2–7 (encoders, aligners, molecules, applications) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph, fatemi-2024-talklikeagraph, jin-2024-graphcot]
cited_by: []
---
**Problem and contract.** A taxonomy of LLM-on-graph work: pure graphs, text-attributed
graphs, text-paired graphs (molecules); LLM as predictor, encoder or aligner. For this
cluster only §4 (pure graphs) and the agent and tool remarks matter.

**How it works.** §4 groups pure-graph methods into direct answering (graph verbalized as edge
or adjacency list, zero- or few-shot), heuristic reasoning (CoT, Build-a-Graph, subgraph
retrieval, search on KGs: RoG, StructGPT, Think-on-Graph), and algorithmic reasoning
(algorithmic prompting; Graph-ToolFormer, where the LLM emits API calls executed on the
graph).

**Results, with their conditions.** A survey; no new data. Its reading of the literature
(§4.1–4.3): LLMs answer easy questions (connectivity, neighbours, size) on verbalized graphs
but fail on cycle detection and Hamiltonian paths; CoT helps simple tasks and the gain
"diminishes" on complex ones; algorithmic prompting gives no consistent gain; direct answering
has "a fundamental limitation" for complex problems given finite sequence length (§4.1).
Graph-ToolFormer is described as effective, without numbers. §4.4: "there has not been a
consensus about the best practice in graph representation in LLMs". §8 names efficiency
(linearized graphs grow with graph size) and "LLMs as dynamic agents on graphs" as open
directions.

**Limits.** Written in 2023–2024; it predates GraphArena, ProGraph and most MCP-era agent
work. It treats tool use in one paragraph and does not compare text vs tools quantitatively.
No security discussion.

**Takeaways for Everygraph.**
- Use only as an orienting citation: the field's own survey files tool calls under
  "algorithmic reasoning" and lists graph-as-text length as an unsolved efficiency problem.
  The quantitative case for tools must come from tang-2025-grapharena, li-2024-prograph,
  jin-2024-graphcot and fatemi-2024-talklikeagraph.

**Safe claims and do-not-claim.** Safe: "a TKDE survey finds no consensus on how to give
graphs to LLMs as text and notes that verbalized graphs grow with graph size (Jin et al.
2024, §4.4, §8)". Do not cite it for numbers or for "tools beat text".

**Citation leads.** Graph-ToolFormer (arXiv 2304.11116); Think-on-Graph (arXiv 2307.07697);
StructGPT (arXiv 2305.09645); RoG (arXiv 2310.01061); GPT4Graph (arXiv 2305.15066); GraphLLM
(arXiv 2310.05845).

**Decision proposed.** monitor (background only).
