---
id: deng-2025-bubble
title: "Bubble: Towards Scalable Evolving Graph Processing via Mini-Batch Sorting"
authors: Long Deng, Yongkun Li, Zaigui Zhang, Yinlong Xu, John C. S. Lui
year: 2025
venue: SC 2025, pp. 1553–1571
doi: 10.1145/3712285.3759897
record: crossref:10.1145/3712285.3759897
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2025-deng-bubble.pdf sha256:617a21f9e0a11f6718c55d984bd3a58c9c323046d6a1bc2723771abb8b1a6375
code: https://github.com/ldeng-ustc/bubble (not read; licence not checked)
read: full
read_parts: [§1–§6, Figs. 1–14, Tables 1–2; artifact appendix skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [qi-2024-lsgraph, kumar-2019-graphone, pandey-2021-terrace, dhulipala-2019-aspen, yu-2024-lsmgraph]
cited_by: [zhang-2026-dynsurvey]
---
**Problem and contract.** In-memory ingestion of edge *insertions* in batches on many
cores, with analytics between batches. No deletions are described. Results are the
usual GAP kernels on the current graph.

**How it works.** (§3.) Vertex-range partitions; each partition is a MuSEA, one edge
array of (src, dst) pairs split into segments. New edges are appended to an unsorted
tail; when the tail reaches an L2-sized threshold it is sorted in place (pdqsort) and
gets a sparse "adaptive" index (one offset per *g* vertices, index size 1/8 of the
segment). Segments are merged (TimSort's merge) when the *merge efficiency*
Σ Lᵢ / max Lᵢ ≥ α; with α = 2, both the number of segments and the times any edge is
rewritten are at most log₂(N/L) (§3.3.3). Dispatch is lock-free (each dispatcher
reserves blocks at the array tail; holes are filled after the batch, §3.4.1); idle
workers steal sorting work, not merging (§3.4.2). Analytics use a horizontal scan over
segments, a k-way heap iterator for ordered neighbours, and cached degrees (§3.5).

**Results, with their conditions.** Two-socket Xeon Gold 5218R (2×20 cores, 80
threads), 220 GB, data preloaded, batches of 2¹⁶, 4-byte ids, shuffled edges (§4.1).
- Ingestion: 2.46–8.86× the throughput of LSGraph, XPGraph and GraphOne; 90 M edges/s
  on Protein2 (4.2 B edges) (Fig. 11). Bubble-U stops scaling above about 100 M edges/s
  at the memory-bandwidth limit (§4.4).
- Analytics (BFS, PR, CC, TC, GAP code): 0.77–3.29× the competitors; XPGraph is faster
  on PageRank on PR2 (82.9% of Bubble-O's time, Fig. 12b); LSGraph
  is faster on TC and CC on skewed graphs, which the authors attribute to OpenCilk.
- Memory: 55–66% of LSGraph's resident size and 58–96% of GraphOne's, although Bubble
  stores both endpoints, because it keeps no reserved slack (Table 2). On dense PR2
  the per-segment index makes it larger than GraphOne.
- α from 2 to 4 on Friendster: +11.7% ingestion, +13.4% BFS time (Fig. 14).
No comparison with a static CSR; no out-of-core case.

**Limits.** Insert-only. The competitors are other dynamic stores. The ingestion
measure includes all sorts and merges finished.

**Takeaways for Everygraph.**
- *Sorted runs built from cache-sized sorts, merged by a size-ratio rule, are what wins
  ingestion on many cores in memory.* This is the same shape as Everygraph's batch runs
  merged by levels (synthesis § 4), now with a stated bound: a merge rule with
  efficiency ≥ α bounds both write amplification and run count by log_α(N/L). Where:
  m9-04 / m9-11 merge-policy text, as a second derivation beside
  `sarkar-2021-lsmcompaction`. Conditions: append-only batches. Cost: text. Licence:
  idea only. Alternatives: fixed T = 10 leveling (current text). Test: count rewrites
  per edge in the m9-04 merge test.
- *No reserved slack is a space win.* Packed runs used less memory than PMA and block
  stores even with 8-byte edges. Supports keeping runs packed (no gaps).

**Safe claims and do-not-claim.** Safe: "with α = 2, Bubble bounds both segment count
and per-edge rewrites by log₂(N/L) (SC 2025, §3.3.3)." Do not claim it beats CSR or
handles deletions.

**Citation leads.** GastCoCo (queued); LSGraph and Terrace (carded); XPGraph (queued).

**Decision proposed.** monitor; adopt the α bound as a second justification in the
merge-policy text.
