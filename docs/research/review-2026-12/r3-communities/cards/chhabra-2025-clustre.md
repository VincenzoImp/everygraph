---
id: chhabra-2025-clustre
title: Partitioning-Based Streaming Graph Clustering (CluStRE)
authors: Adil Chhabra, Shai Dorian Peretz, Christian Schulz
year: 2025
venue: SEA 2025
doi: 10.4230/LIPIcs.SEA.2025.11
arxiv: 2502.06879
fulltext: https://arxiv.org/abs/2502.06879
local: /home/tux/graphlab/papers/communities/2025-chhabra-clustre.pdf sha256:44b62373ab1e23676e8dcb0ac5304ab9ec33c2e966362935619a2533142ce73b
code: https://github.com/KaHIP/CluStRE v1.0.1 (MIT; README read by the earlier review)
read: full
read_parts: [whole arXiv v1: §1–§5, Algorithms 1–3, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
record: openalex W7109953953
cites: [hamann-2018-dslm, akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
---
Node-stream modularity clustering with Θ(n) state and a quotient graph; Light+ re-streams
nodes whose neighbourhood changed; Strong adds a memetic step. Friendster: Light 0.5229,
Light+ 0.5839, Strong 0.5871 (Table 1, Xeon Silver 4216, one core). Wall-clock limits
(`--ls_time_limit=600`, `--ext_algorithm_time=300`) make it non-deterministic. Our lab
out-of-core Leiden reached Q ≈ 0.60–0.61 on Friendster under 4 GiB (FINDINGS § M1-02).

**Takeaway.** Its one-pass-per-restream I/O shape is what option A of `synthesis.md` § 2
achieves for Leiden without giving up quality. **Safe claims:** "streaming clustering is
4–7 points below in-memory Louvain on social graphs (their Table 1)". **Do not claim** a
same-machine comparison: never run here. **Citation leads:** HeiStream, BuffCut (buffered
streaming partitioners). **Decision proposed.** reject as a fallback (unchanged); monitor.

**Full read (round 2, 2026-11-30).** Whole arXiv v1 read (§1–§5, Algorithms 1–3, Tables 1–2, Figs. 1–5). Friendster
modularity: Light 0.5229, Light+ 0.5839, Evo 0.5459, Strong 0.5871 (Louvain and VieClus
ran out of 100 GB there); our in-RAM and out-of-core Leiden reach 0.6038–0.6055 at one
iteration (m4-01, m1-04 finding 8). On lj, Strong is 0.7079–0.7196 against Louvain
0.7626–0.7639; on webbase 0.8088 against 0.9822. So the streaming route stays 2–17 points
below in-memory multilevel methods on social and some web graphs; the "96% of Louvain"
is a geometric mean of ratios. Memory is the gain: uk-2007 (3.3 G edges) in 2.18 GB
peak. One core. **Two time cut-offs (15 s of memetic rounds, 10 min of local search)
make Evo and Strong results depend on machine speed**, so only Light and Light+ (stream
order, then re-streams of active nodes) can be deterministic [I]. Re-streams read only
the active nodes' lists after the first, which is selective I/O, the same pattern as our
active sets. The decision stands: streaming is a low-memory fallback, not a replacement
for out-of-core Leiden.
