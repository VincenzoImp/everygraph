---
id: li-2024-prograph
title: "Can Large Language Models Analyze Graphs like Professionals? A Benchmark, Datasets and Models"
authors: Xin Li, Weize Chen, Qizhi Chu, Haopeng Li, Zhaojun Sun, Ran Li, Chen Qian, Yiwei Wei, Zhiyuan Liu, Chuan Shi, Maosong Sun, Cheng Yang
year: 2024
venue: NeurIPS 2024 Datasets and Benchmarks
arxiv: 2409.19667
record: arxiv:2409.19667
fulltext: https://arxiv.org/pdf/2409.19667
local: /home/tux/graphlab/papers/r10-users/2024-li-prograph.pdf sha256:ceec0e5b56068a7c658e1dcb6e75c5b6f768d41b8d37fdcb73754850d5dec189
code: https://github.com/BUPT-GAMMA/ProGraph (not read)
read: partial
read_parts: [abstract, §1–7 in full, Tables 1–5, Fig. 1–6; appendices (limitations A, examples, annotation manual, extra results G–H) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph]
cited_by: []
---
**Problem and contract.** Can LLMs analyse graphs "like professionals", that is, by
writing Python with graph libraries instead of reasoning over the edge list? The closest
published proxy for m8-02's "agent writes code from the docs" check.

**How it works.** 512 hand-made problems (Table 2) over six libraries: NetworkX and igraph
(basic graph theory), CDlib, graspologic, Little Ball of Fur (clustering, sampling),
Karate Club (embeddings). Easy = one API call (300), hard = several (212). Question types:
true/false 39, calculation 385, drawing 32, hybrid 56. Questions rephrased by GPT-4 turbo
in role-play style and checked by hand (§3.3). Metrics: pass rate (code runs) and accuracy
(result matches the reference run). Grading by GPT-4o from the execution result; for
drawing, the share of key APIs used. GPT-4o grading agreed with itself 98.9% and with one
human 97.5% (Table 3; measured on answers of one model). LLM4Graph: 1,413 API doc entries
and 29,260 generated single-API QA pairs (Table 4), used as RAG for closed models (top-K
API docs, K = 3, 5, 7) and as fine-tuning data for Llama-3-8B and DeepSeek-Coder-7B.

**Results, with their conditions.**
- Without docs (Table 5), overall pass rate / accuracy: GPT-4o 60.2% / 36.3%; Claude 3 Opus
  55.9% / 34.7%; GPT-4 turbo 59.6% / 31.2%. Basic graph theory (NetworkX/igraph): GPT-4o
  69.9% / 48.1%. Statistical learning: GPT-4o 48.7% / 21.4%. Embeddings: at most 14.5%.
- Retrieved API docs raise accuracy by more than 5 points for all four top models, and by
  more than 10 for Gemini 1.5 Pro and Claude 3 Opus at K = 5; more docs plateau (§5.3,
  Fig. 3). Abstract: 37–46% with RAG.
- Fine-tuned 7–8B models with Doc+Code reach 45–47% (abstract; Fig. 4).
- Hard (multi-API) problems: best closed model 32.5% (§6.1, Fig. 5c).
- Errors of the best models (Fig. 6): AttributeError and TypeError are common to all
  models ("difficulty in memorizing ... the attribute of class objects ... and the type of
  returned results"); GPT-4 turbo makes SyntaxError, Claude 3 Opus ImportError.

**Limits.** Small graphs written inline in most questions (the example has 6 edges); the
"up to 10^6" in Table 1 is not shown in a result. LLM grader. One run, no intervals.
2024 models. Code was executed; pass rate is real, but accuracy depends on GPT-4o's match.
Library versions not stated in the parts read.

**Takeaways for Everygraph.**
- m8-02's docs check is the right idea, and ProGraph shows its form: run the code, count
  runnable vs correct, classify exceptions. Add the error classes of Fig. 6 to the check's
  report (wrong attribute, wrong return type, hallucinated import).
- The dominant failure is getting attributes and return types wrong, not the algorithm.
  For Everygraph: few result types with the same shape (columnar tables, api-sketch § 2),
  a `__repr__` that names the columns, type stubs shipped with the wheel, and error
  messages that name the right attribute ("no column `score`; columns are: node, rank").
  Where: m8-02 (docs), #81 (Python API), `ux-contract` § 6.1. Cost small.
- Retrieved API docs help, then plateau (Fig. 3). An `llms.txt`-style single page of
  signatures and return shapes is a cheap test. Test: run the m8-02 check with and without
  that page; count wrong calls.
- Multi-call tasks are much harder (32.5%). The ten user stories are mostly multi-call;
  expect low pass rates at first and track the trend per release, not the level.
- Do not publish the score as usability evidence (same reason as meng-2025-revisiting).

**Safe claims and do-not-claim.** Safe: "in ProGraph, GPT-4o wrote correct NetworkX/igraph
code for 48% of basic graph-theory problems without docs (Table 5), and API docs added
5–10+ points (Fig. 3)". Do not claim it measured scale: the graphs are small.

**Citation leads.** GraphInstruct (Luo et al. 2024); GPT4Graph (Guo et al. 2023); LLM4DyG
(Zhang et al. 2024); later work on agents for graph analytics with library calls (to
search: GraphTeam, Graph-Agent-style 2025 papers).

**Decision proposed.** adopt (as the template for m8-02's docs check: executed code,
pass rate, accuracy, error classes).
