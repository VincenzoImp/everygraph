---
id: jin-2024-graphcot
title: "Graph Chain-of-Thought: Augmenting Large Language Models by Reasoning on Graphs"
authors: Bowen Jin, Chulin Xie, Jiawei Zhang, Kashob Kumar Roy, Yu Zhang, Zheng Li, Ruirui Li, Xianfeng Tang, Suhang Wang, Yu Meng, Jiawei Han
year: 2024
venue: Findings of the Association for Computational Linguistics: ACL 2024
doi: 10.18653/v1/2024.findings-acl.11
arxiv: 2404.07103
record: crossref:10.18653/v1/2024.findings-acl.11
fulltext: https://arxiv.org/pdf/2404.07103 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-jin-graphcot.pdf sha256:8b61c9a5792f456bf8533e47bc1d3bc14cf6ca8ded49ac4905d9d58a4f20ce95
code: https://github.com/PeterGriffinJin/Graph-CoT (not read)
read: full
read_parts: [§1–7, Limitations, Tables 1–4 (Tables 2–4 checked on the page images, pp. 6–7), Fig. 2–5; App. B question templates and App. E prompts skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [jin-2024-llmgraphsurvey]
---
**Problem and contract.** Can an LLM answer questions about a large text-attributed graph
(papers, products, books, diseases, court cases) by calling small graph functions in a loop,
instead of getting a retrieved subgraph pasted as text? The paper builds a benchmark
(GRBench) and an agent loop (Graph-CoT).

**How it works.** GRBench (Table 1): 10 real graphs from 5 domains, from about 47 K nodes /
4 M edges (Hetionet disease graph) to about 84 M nodes / 114 M edges (Freelaw) and about
9 M nodes / 313 M edges (Amazon); 174 templates written by four CS PhD students, paraphrased by
GPT-4, 1,740 questions. Answers come from hand-written chains of graph functions (§3.5).
Three levels: easy (one node or one hop), medium (multi-hop plus feature or degree), hard
(inductive; answer not in the graph). Graph-CoT (§4, Fig. 2) iterates: LLM reasoning,
LLM writes a function call, the graph executes it, the result goes back as text. Four
functions only: RetrieveNode(text) (semantic search, MPNet + FAISS), NodeFeature(id,
feature), NeighborCheck(id, neighbor type), NodeDegree(id, neighbor type). ReAct-style
in-context demonstrations. Baselines: base LLM; text RAG (graph as a text corpus); graph RAG
(retrieved node plus its 1-hop ego-graph linearized as text). Metrics: Rouge-L and
"GPT4score" (GPT-4 judges whether the answer equals the ground truth).

**Results, with their conditions.**
- Table 2 (GPT4score; Graph-CoT uses GPT-3.5-turbo): Graph-CoT 33.48 / 44.50 / 46.25 /
  28.89 / 28.33 on academic / e-commerce / literature / healthcare / legal. Best baseline
  per domain (graph RAG with Mixtral): 31.20 / 37.00 / 33.33 / 15.19 / 25.56. Same-backbone
  graph RAG (GPT-3.5): 26.98 / 28.00 / 24.17 / 14.07 / 22.22. Text RAG (GPT-3.5): 9.91 /
  20.00 / 20.83 / 8.52 / 23.89. Gains over the best baseline are small on academic (+2.3)
  and legal (+2.8); no confidence intervals or tests, although §5.2 says "significantly".
- Table 4 (GPT-3.5, average over domains): no retrieval 19.48; node retrieval 16.63; 1-hop
  subgraph as text 23.09; 2-hop subgraph 22.12; Graph-CoT 36.29. More pasted context does not
  help: 2-hop is worse than 1-hop.
- Table 3 (subset: one question per template): backbone matters. LLaMA-2-13b 16.04, Mixtral
  36.46, GPT-3.5 36.63, GPT-4 46.28.
- Fig. 3: with no demonstrations Graph-CoT scores about 0 on all domains; cross-domain
  demonstrations work almost as well as in-domain ones.
- Fig. 4: easy questions 53–80; hard questions 0–15.
- Failure cases (Fig. 5, §5.6): (a) GPT-4 matched a word instead of its meaning and called
  the wrong function (asked "how many works referenced the paper", it read the paper's own
  reference degree: answered 45, correct 73); (b) it guessed a neighbor type that does not
  exist ("author" on an author node), got the error "The node or neighbor type does not exist
  in the graph ... Please modify it" twice, and gave up.
- Cost: the paper reports no number of rounds, tokens, latency or money per question.

**Limits.** LLM-judged metric (GPT4score) with no human check reported; single run at
temperature 0; no statistics. Templates are hand-made, so questions are regular. Only four
functions; no aggregation, no paths, no communities. No cost data, so the "iterative calls
beat pasted subgraphs" claim has no price attached. 2024 models.

**Takeaways for Everygraph.**
- Small, typed graph tools in a loop beat pasting subgraphs as text (Table 4: 36.29 vs
  23.09). This supports m9-02's shape (search, neighbours, k-hop, community of a node) and
  the "nothing per node in a loop" rule only partly: Graph-CoT is per-node calls. For
  Everygraph, the cheaper form is tools that take a set and return a table (neighbours of
  these ids, degree by type for these ids), so one round does what Graph-CoT does in many.
  Where: m9-02 tool list. Test: count rounds per answered question in the 30-question set.
- The schema must be discoverable. Failure (b) is a wrong neighbor-type guess. m9-02 already
  lists "schema of properties"; the error message of a bad type should list the valid types
  ("valid: cites, cited_by, written_by"), not only "modify it". Where: m9-02 and
  `ux-contract` § 6.1. Cost small. Test: an evaluation question that needs an edge type the
  agent must look up.
- Failure (a) is a direction error (in vs out). Tools on directed graphs should name the
  direction in the column ("in_degree", "out_degree"; "cited_by" not "reference").
- Demonstrations matter (Fig. 3: about 0 without). Tool descriptions alone may not suffice;
  m9-02 docs should ship two or three worked call sequences (MCP "prompts" or docs).
- Budgets: the paper has none. m9-02's per-call budgets plus a per-session call cap would
  be new compared with this design.

**Safe claims and do-not-claim.** Safe: "in GRBench, iterative calls to four graph functions
beat 1-hop and 2-hop subgraphs pasted as text (36.3 vs 23.1 / 22.1 GPT-4-judged score, GPT-3.5,
Table 4)". Do not claim the gains are significant, that the approach is cheap, or that the
absolute accuracy is good (best 46.28 with GPT-4 on a subset, Table 3).

**Citation leads.** Graph-ToolFormer (Zhang 2023); Think-on-Graph (Sun et al. ICLR 2024);
StructGPT (Jiang et al. EMNLP 2023); later GRBench follow-ups (2025, e.g. agentic graph
retrieval with code); ReAct (Yao et al. 2023).

**Decision proposed.** adopt (as evidence for tool-based access and for schema-listing error
messages), with the set-based variant tested in m9-02's evaluation.
