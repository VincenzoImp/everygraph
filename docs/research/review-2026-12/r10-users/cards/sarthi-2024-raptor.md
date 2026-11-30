---
id: sarthi-2024-raptor
title: "RAPTOR: Recursive Abstractive Processing for Tree-Organized Retrieval"
authors: Parth Sarthi, Salman Abdullah, Aditi Tuli, Shubh Khanna, Anna Goldie, Christopher D. Manning
year: 2024
venue: ICLR 2024
arxiv: 2401.18059
record: arxiv:2401.18059
fulltext: https://arxiv.org/abs/2401.18059
local: /home/tux/graphlab/papers/human-factors/2024-sarthi-raptor.pdf sha256:01319e2e6e6ecfd504ee1bbda41d023f9e060bd3505ab3c161baa1d6d696cf75
read: partial
read_parts: [abstract, §1, §3 (method, querying, Fig. 2–3), §4 results (Tables 1–8); appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [edge-2024-graphrag, zhou-2025-graphrag]
---
**Problem and contract.** Retrieve from long documents at several levels of abstraction.
A tree of LLM summaries over clustered text chunks.

**How it works.** Embed 100-token chunks (SBERT), soft-cluster them (UMAP + GMM, BIC for
the number of clusters), summarize each cluster with gpt-3.5-turbo, repeat (§3). Two
query modes: top-down *tree traversal* (top-k per layer) and *collapsed tree* (search all
nodes of all layers at once, fill a token budget).

**Results, with their conditions.** Collapsed tree beat tree traversal at every setting
tried, on 20 QASPER stories (Fig. 3, §3): top-down traversal fixes the ratio of summary
to detail regardless of the question. Gains over DPR are small: QASPER F1 +1.8 to +4.5
points (Table 3); QuALITY +2.0 accuracy (Table 4). About 4% of summaries had minor
hallucinations (§3). The layer ablation (Table 8) is one story.

**Limits.** Text only; small gains; one-story ablation; LLM-made summaries.

**Takeaways for Everygraph.** For m9-02's "drill": the only measured top-down vs flat
comparison found lost for top-down (Fig. 3). Give the agent both a drill and a flat
search across all levels of the region tree, and test which one answers the 30
questions with fewer calls. Cheap; one more tool.

**Safe claims and do-not-claim.** Safe: "RAPTOR found flat search over all tree levels
better than top-down traversal (Fig. 3)". Do not cite it for graph structure: it
clusters text embeddings.

**Citation leads.** Wu et al. 2021 recursive book summarization; Zhou 2025 Table 5
(RAPTOR strong under a common setting).

**Decision proposed.** experiment (drill vs flat search in m9-02's evaluation).
