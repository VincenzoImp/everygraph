---
id: guo-2024-lightrag
title: "LightRAG: Simple and Fast Retrieval-Augmented Generation"
authors: Zirui Guo, Lianghao Xia, Yanhua Yu, Tu Ao, Chao Huang
year: 2024
venue: arXiv preprint (v3, 28 Apr 2025)
arxiv: 2410.05779
record: arxiv:2410.05779
fulltext: https://arxiv.org/abs/2410.05779 (v3)
local: /home/tux/graphlab/papers/human-factors/2024-guo-lightrag.pdf sha256:bd72eebf611df1366b251c16ce4eac7aac699e519783c586feb2c5c43899347a
read: partial
read_parts: [abstract, §3 method, §4.1–4.2 (Table 1), §4.5 cost (Fig. 2 / cost table), App. Table 4]
retrieved: 2026-11-30
area: r10-users
cites: [edge-2024-graphrag]
cited_by: [zhou-2025-graphrag]
---
**Problem and contract.** GraphRAG-quality answers without community reports: an
LLM-extracted entity graph with key-value text per node and edge, queried by low-level
(entity) and high-level (theme) keywords; incremental updates without a rebuild.

**How it works.** GPT-4o-mini extracts, profiles and dedupes entities and relations
(§3); retrieval matches query keywords to keys in a vector store and adds one-hop
neighbours. GPT-4o-mini also judges answers pairwise (§4.1).

**Results, with their conditions.** Vs GraphRAG, "overall" win rates are 52.0–54.8% on
three datasets and 49.6% on Mix (Table 1) — near level, judged by the same model family
that built the index. Retrieval cost on Legal: GraphRAG reads 610 level-2 reports ×
about 1,000 tokens = 610,000 tokens; LightRAG under 100 tokens and one call for keywords
(§4.5). Zhou et al. (zhou-2025-graphrag, Figs. 6–10) found GGraphRAG ahead of HLightRAG
on four of five datasets, LightRAG ahead on Mix: the self-reported lead did not hold.

**Limits.** Self-evaluation by LLM judge; no gold answers; no significance tests.

**Takeaways for Everygraph.** Confirms the cost side: per-query cost of reading all
community reports is the problem; selecting by key first fixes it. Supports m9-02's
search tool returning ids that then feed region cards. No other change.

**Safe claims and do-not-claim.** Safe: the 610,000-token GraphRAG retrieval example
(§4.5). Do not claim LightRAG beats GraphRAG in quality.

**Citation leads.** Zhou 2025 (independent re-run); MiniRAG, PathRAG follow-ups.

**Decision proposed.** monitor.
