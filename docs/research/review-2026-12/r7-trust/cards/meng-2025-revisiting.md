---
id: meng-2025-revisiting
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: SIGMOD 2025 (PACMMOD 3(3))
doi: 10.1145/3725345
arxiv: 2506.21811
record: arxiv:2506.21811 (v2); crossref:10.1145/3725345
fulltext: https://arxiv.org/pdf/2506.21811
local: /home/tux/graphlab/papers/measurement/2025-meng-revisiting-graph-analytics-benchmark.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
read: partial
read_parts: [abstract, §1 (critique of LDBC Graphalytics), §2 algorithm selection (Table 1), §3 generator goals; the 2026-11 review read the main text in full (sota-measurement.md row 19) — usability scores not re-read]
retrieved: 2026-11-30
area: r7-trust
cites: [iosup-2016-graphalytics]
cited_by: []
---
**Problem and contract.** Graph-analytics benchmarks choose algorithms and generators
poorly and ignore usability. The authors propose eight core algorithms (PR, SSSP, LPA,
WCC, triangle counting, betweenness, k-clique, core decomposition; § 1), a generator (FFT-DG)
with knobs for density and diameter, and an LLM-scored API-usability test.

**Results, with their conditions.** Seven distributed and single-machine platforms
(GraphX, PowerGraph, Flash, Grape, Pregel+, Ligra, G-thinker). The usability scores
correlate with human ratings at ρ = 0.75 / 0.714 (as recorded by the earlier review; code
never executed by the LLM).

**Limits.** Usability by LLM is weak evidence; the generator controls density and diameter
but not the degree distribution (earlier review).

**Takeaways for Everygraph.** Its critique of Graphalytics' algorithm set (heavy on
community-style kernels, missing core decomposition, triangles, k-cliques and betweenness) matches our catalog
choices; if we publish a Graphalytics table (m8-11), add core numbers and triangles from this
set beside it. Generators with density and diameter knobs are worth one sweep for kernel
scaling claims (with GIRG from sota-measurement challenge 8), not for communities.
Usability scoring by LLM: reject.

**Safe claims and do-not-claim.** Safe: "a 2025 benchmark proposal adds core decomposition, triangles,
k-cliques and betweenness to Graphalytics' set." Do not cite its usability scores as evidence.

**Citation leads.** LDBC-DG; Graph500; Bläsius & Fischbeck (GIRG validity).

**Decision proposed.** monitor; reject the usability method.
