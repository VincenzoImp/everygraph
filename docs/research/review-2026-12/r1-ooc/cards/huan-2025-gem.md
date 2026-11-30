---
id: huan-2025-gem
title: "Gem: Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine"
authors: Chengying Huan, Zhengyi Yang, Haoshen Yang, Shaonan Ma, Rong Gu, Fang Xi, Yongchao Liu, Guihai Chen, Chen Tian
year: 2025
venue: PACMMOD 3(6), art. 330 (SIGMOD 2026)
doi: 10.1145/3769795
fulltext: none obtained (https://dl.acm.org/doi/pdf/10.1145/3769795 answers HTTP 403 to scripts)
local: none
code: none found (GitHub search "Gem monotonic graph out-of-core", 2026-11-30)
record: S2:3ea5ace731716afa31702f40cdd87865c3caa7ca (DBLP journals/pacmmod/HuanYYMGXLCT25)
read: abstract
read_parts: [abstract (OpenAlex, Semantic Scholar, ACM landing page text through a search engine), author's publication list (cs.nju.edu.cn/gurong)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
---
**Problem and contract.** Monotonic graph algorithms (shortest paths, BFS, reachability, by
the abstract) on graphs larger than memory, on one machine.

**How it works (abstract only).** A "PageRank-based graph sketch" held in memory, with
"minimal preprocessing"; a graph abstraction from which "tight bounds for monotonic graph
algorithms" are derived; pruning "at both the vertex and partition levels".

**Results, with their conditions.** Six real graphs, including ClueWeb with 42.5 B edges;
"significantly outperforms existing systems". No numbers available to us.

**Limits.** Unknown without the text: whether queries are point-to-point or single-source
to all; what the bound guarantees; whether pruning is exact.

**Takeaways for Everygraph.** Cannot be drawn. If the bounds are exact, pruning is
result-safe for unique fixpoints (BFS depth, SSSP distance) and belongs to #46's open item
"bound-based pruning" and to m7-03 point queries. The earlier review's reading "it targets
point-to-point queries" is not verified.

**Safe claims and do-not-claim.**
- Safe: Gem claims vertex- and partition-level pruning for monotonic algorithms out of
  core, from a sketch held in memory (abstract).
- Do not claim: any speed-up, any exactness, or that it handles whole-graph BFS/SSSP.

**Citation leads.** Its references (unknown); authors' earlier works (Huan: TEA, temporal
random walks); its single citer in OpenAlex (2026-11-30).

**Decision proposed.** monitor; blocked by the full text (missing.md, priority 1). It
blocks the decision on #46's "bound-based pruning" item.
