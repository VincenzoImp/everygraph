---
id: dhulipala-2016-bp
title: Compressing Graphs and Indexes with Recursive Graph Bisection
authors: Laxman Dhulipala, Igor Kabiljo, Brian Karrer, Giuseppe Ottaviano, Sergey Pupyrev, Alon Shalita
year: 2016
venue: KDD 2016 (Proc. 22nd ACM SIGKDD), pp. 1535–1544
doi: 10.1145/2939672.2939862
arxiv: 1602.08820
record: crossref:10.1145/2939672.2939862; arxiv:1602.08820
fulltext: https://arxiv.org/abs/1602.08820 (v1, 29 Feb 2016; the copy read is the arXiv preprint, not the ACM version)
local: /home/tux/graphlab/papers/storage/2016-dhulipala-bp.pdf sha256:efc916be9497b285cd448c2171859c31d2ee1e9e892517b0a3cfcb6efb1c4460 (txt: /home/tux/graphlab/papers/storage/txt/2016-dhulipala-bp.txt)
code: none released ("corporate restrictions", §5.1). Open reimplementations: pisa-engine/ecir19-bisection (C++), jmmackenzie/enhanced-graph-bisection (Rust, rgbisect, MIT); see mackenzie-2019-bpreproducibility, mackenzie-2022-bptradeoffs
read: full
read_parts: [§1–6, Algorithms 1–2, Theorems 1–2, Tables 1–3, Figs. 3–8]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, ottaviano-2014-pef, shun-2015-ligraplus, apostolico-2009-bfscompression, boldi-2011-llp, lim-2014-slashburn]
cited_by: [besta-2018-compressionsurvey, besta-2018-loggraph, dhulipala-2018-gbbs, dubuisson-2026-copypredict, benocci-2026-annindex, mackenzie-2019-bpreproducibility, mackenzie-2021-fasterbp, mackenzie-2022-bptradeoffs]
---
**Problem and contract.** Find a vertex order that makes delta-coded adjacency lists (and
posting lists) small. The model (BiMLogA, §3.1) is a bipartite graph of query vertices Q
and data vertices D. The cost is the sum over q of log2 of the gaps between q's sorted
neighbours; its mean is "LogGap". A graph becomes this model by making every vertex both a
query and a data vertex. The problem is NP-hard (Theorem 1, for MLogGapA). The output is a
permutation only; the graph and results do not change. No precision issue. Resource model:
graph in RAM on one machine (C++, fork-join) or a Giraph cluster.

**How it works.** Algorithm 1: split D into two halves, order each half recursively,
concatenate. Algorithm 2 (bisection, §4): start from a split (random for graphs, minhash for
indexes, §5.3). Each iteration computes, for every data vertex, the move gain under the cost
sum_q [deg1(q) log(n1/(deg1(q)+1)) + deg2(q) log(n2/(deg2(q)+1))] (§4, p. 8). Sort each side
by gain; swap pairs from the top while the summed gain is positive. Gains are not updated
after each swap (unlike Kernighan–Lin). Stop at no swaps or 20 iterations (Fig. 5). Depth is
log n − 5: the last levels add almost nothing (Fig. 4). Time O(m log n + n log² n)
(Theorem 2). Parallel by independent subtrees, and inside a split by parallel gain and sort
(§4.1). The distributed version replaces sorting by an approximate gain histogram on one
host (§4.1).

**Results, with their conditions.** Sizes only; no graph kernel was timed.
- BV bits per edge (WebGraph, Table 2), natural → BP: LiveJournal 14.61 → 10.73 (−26.6%),
  Twitter 21.56 → 11.62 (−46.1%), web-Google 20.08 → 4.68, FB-NewOrlean 14.64 → 8.16. Best
  on all graphs but web-Google, where Multiscale wins (4.10). LLP on LiveJournal: 11.12
  (BP 3.5% smaller). LLP, TSP and Multiscale did not finish Twitter "within a few hours".
- Indexes (Table 3): PEF bits Gov2 3.12 → 2.44, ClueWeb09 4.99 → 4.34.
- LogGap correlates with BV bits (Pearson 0.9853), PEF (0.8487), BIC (0.8436) (§5.4, Fig. 8).
- Time (§5.5): 32-core Xeon E5-2660, 128 GB, C++: LiveJournal 3 min, Twitter 149 min,
  ClueWeb09 129 min; LLP (authors' code, defaults) 23 min on LiveJournal. Memory: "less than
  twice the space required to store the graph edges" (§5.5), not defined further.
- Distributed: FB-1B (300 G edges) 2,800 machine-hours; LogGap 19.63 → 8.66 (Table 2).
- Left out: thread count per run, cold/warm, run-to-run variance, any kernel speed, the cost
  of the WebGraph compression step itself. Initialization changes the result "to some
  extent", with no consistent winner (Fig. 3).

Our arithmetic (labelled, their numbers): LiveJournal 3 min for −3.88 BV bits per edge on
85.7 M edges ≈ 41.6 MB saved once. No kernel break-even is computable from this paper.

**Limits.** The authors' own: no released code, private large datasets, no tree-orientation
step (§6), cache effects left to future work (§6). Ours: the paper does not claim
determinism; random initialization and parallel sorts with ties can make the output depend
on the seed and the schedule. Its "Natural" Twitter (21.56 BV bits) is far worse than our
twitter-sym input ids (16.09 bits/entry codec 0 and only −8.3% from our BP, m1-09
`results/README.md` size table), although the edge count is the same (2,405,026,092). So
its −46% on Twitter is a gain against a poor input order, not against ours. LiveJournal here
is soc-LiveJournal1 (4.85 M vertices), not our com-lj (4.0 M): m1-09 already noted the
11.91 against 10.73 BV gap is not like for like.

**Takeaways for Everygraph.**
- m2-24 (BP as compaction): the algorithm is fully specified here (Algorithms 1–2, cost on
  p. 8, depth log n − 5, 20 iterations). Our lab `bp.rs` follows it. Cost: pure Rust, no
  C++; determinism needs a seeded start, id tie-breaks and per-subtree independence, which
  m1-09 showed byte-identical at 16 and 3 threads. Memory: the paper's "< 2× edges" is the
  only bound given; our budget accountant must measure ours. Cheapest test: m2-24's
  acceptance already compares bits and time against the m1-09 prototype.
- The LogGap–size correlation (0.985 with BV) supports the m1-09 gate (log-gap cost
  0.998–1.000 with our codec 0): rank candidate orders without encoding.
- Do not quote −46% for twitter in Everygraph docs: our twitter-sym input order is better
  than their Natural.
- Kernel speed is not in this paper; m1-09's A/B rows (PageRank 0.61–0.81 on orkut and
  twitter-sym, WCC 1.47–1.89 slower) are our only evidence.

**Safe claims and do-not-claim.** Safe: BP gave the smallest BV size on 5 of 6 public
graphs in Table 2; LogGap correlates 0.985 with BV bits (§5.4); 3 min LiveJournal and 149
min Twitter on a 32-core E5-2660 (§5.5); depth log n − 5 and 20 iterations are the paper's
defaults (§5.3). Do not claim: that BP speeds up graph kernels (not measured); that BP is
deterministic (not claimed); "−46% on Twitter" as a gain on real input orders; the memory
bound as a measured number.

**Citation leads.** Chierichetti et al. KDD 2009 (shingle order, MLogA); Safro–Temkin 2011
(Multiscale, beats BP on web-Google); Bar-Yehuda et al. JGAA 2001 (tree orientation, the
open post-pass); Shalita et al. NSDI 2016 (Social Hash, the distributed framework); Wang and
Suel PVLDB 2019 (reordering for intersection). Citers 2023–2026: parent chase (G).

**Decision proposed.** adopt (as the specification of m2-24's opt-in compaction order),
with its gains re-stated against our input orders, not the paper's Natural.
