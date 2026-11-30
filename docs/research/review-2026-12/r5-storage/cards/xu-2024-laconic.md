---
id: xu-2024-laconic
title: "Improving Graph Compression for Efficient Resource-Constrained Graph Analytics (Laconic)"
authors: Qian Xu, Juan Yang, Feng Zhang, Zheng Chen, Jiawei Guan, Kang Chen, Ju Fan, Youren Shen, Ke Yang, Yu Zhang, Xiaoyong Du
year: 2024
venue: PVLDB 17(9), 2212–2226
doi: 10.14778/3665844.3665852
record: openalex:W4401352035; crossref:10.14778/3665844.3665852
fulltext: https://www.vldb.org/pvldb/vol17/p2212-xu.pdf
local: /home/tux/graphlab/papers/storage/2024-xu-laconic.pdf sha256:791b0abfc31de7ac39757a8e154d8ea760c552dff33f96d557d692e7a1775af4 (text: /home/tux/graphlab/papers/storage/txt/2024-xu-laconic.txt)
code: https://github.com/xuqianmamba/Laconic @ b38f8bfbfeb54ca2e787fe9a4971a2aa00efa1a7 (MIT); clone at /home/tux/graphlab/scratch/competitors/laconic
read: full
read_parts: [§1–7, Tables 1–4, Figs. 1–8 (Fig. 8 read from the page image, p. 2223), README.md, Laconic_parallel/core/compress.h, Laconic_parallel/core/filter.h, Encoding&Apps/bfs_reorder.py, Encoding&Apps/gen_csr.py, benchmarks/ listing]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees, chen-2023-compressgraph]
cited_by: []
---
**Problem and contract.** Laconic is a lossless, rule-based ("grammar") compressor for adjacency
lists. It targets kernels that run on the compressed form with less peak memory and a shorter
compression time than CompressGraph (chen-2023-compressgraph) and Ligra+. The output is a CSR in
which the first |V| rows are real vertices and the next rows are binary rules (virtual vertices).
A kernel sees each rule as a vertex whose out-list expands to a pair of symbols. Expansion is exact
(proof of unique leftmost derivation, §4.3.4). The paper does not say how each kernel treats
rule vertices. It refers to CompressGraph for that (§2.1, "More details can be found in [20]").
The kernels are CC, BC, triangle counting, SSSP and PR (§5.1). The paper states no approximation.
It states no result-equality test either.

**How it works.** (1) Memory-aware slicing (§4.2): it cuts the CSR by source id into batches (default
10, 100 for the 360 GB graphs), so that O(|V_sub|·|V| + |E_sub|) ≤ M (Lemma 1). (2) Parallel
binary-rule mining (§4.3, Alg. 1): each round hashes every adjacent pair (a[i], a[i+1]) inside each
list into one of 40 buckets (`thread_num = 40`, `compress.h:24`). It counts the pairs and keeps
those with frequency ≥ 4 or 5 (`threshold`, `compress.h:24,40`). Then it replaces the pairs greedily
from left to right in each list (`compress.h:77–101`). It runs 3 rounds, so rules nest to depth 3
(`compress_rate = 3`, `compress.h:150`). (3) Rare-rule filter: a rule is expanded back when
(freq−1)(len−1)−1 ≤ threshold (`filter.h:25`). (4) Locality recovery (§4.4): a BFS relabels all
ids, real and rule, to cut the "log gap". The released script is a Python DFS stack over the whole
graph (`Encoding&Apps/bfs_reorder.py`). So the output ids are a permutation of the input ids.
(5) Delta + byte coding with Ligra+ (§4.4.1). The paper does not specify the code. The README says
"built on top of Ligra+". The kernel code is not in the repository: `Encoding&Apps/ligra` is a
gitlink to commit 7755d95 with no `.gitmodules` file, so it cannot be fetched.

**Results, with their conditions.** Machine: i7-12700K (12 cores, 20 threads), 128 GB; for uk-2014
and clueweb12, a Xeon Gold 6230 (40 cores, 80 threads), 600 GB (the README says 300 GB). The paper
does not state the thread count per run. *All 12 datasets are web graphs or host graphs*
(Table 1). There is no social graph and no graph with random-like ids. Compression ratio
(original adjacency-list size / compressed size, Table 3): Laconic 3.15 (BerkStan) to 16.30
(uk-2014), mean 7.29. On the same graphs CompressGraph gives a mean of 4.61 and Ligra+ 2.95. The
"original size" is about 7.6–8 bytes per edge (uk-2007-05: 28.65 GB for 3.74 G edges). So the ratios
inflate against 32-bit CSR by about 2×. In bits per edge, Laconic averages 4.17 and WebGraph 3.04
(§5.7, CC only). Rule-stage compression time (Table 4, PFT=5, 3 rounds): uk-2007-05 190.62 s
vs CompressGraph 690.43 s and Ligra+ 605.03 s; sk-2005 68.19 s; gsh-2015-host 183.03 s. Table 4
leaves out the BFS reorder (Python) and the encoding stage. Peak memory over compression plus
processing (Table 2): uk-2007-05 24.86 GB vs original 28.65 GB; gsh-2015-host 29.48 GB vs 13.94 GB;
in-2004 314 MB vs 153 MB. The mean is 1.32× the original size (§5.2). So the peak is often *above*
the raw graph. Kernel speed-up (Fig. 8, vs Ligra+ on compressed input, compression excluded,
§5.5–5.6: "we store the intermediate results… and conduct several tasks on them"): mean 2.13×
(§5.6). The range read from Fig. 8 is about 0.5–6.5×. Triangle and SSSP gain the most. CC is near
1× or below on several graphs (UK, SK, IT). The baseline is Ligra+, not raw-CSR Ligra. The paper
reports no raw-CSR run time.

**Limits.** Authors: subgraph size trades compression ratio against peak memory (§5.3). Ours: (a) no
evidence for social graphs. The method relies on repeated adjacent pairs, which need locality
and the copy property. (b) Thread-dependent constants: the 40 hash buckets fix the rule set, but
rule ids come from `absl::flat_hash_map` iteration order (`compress.h:51`). So ids may differ
between runs. The rule *set* and the replacements are deterministic. (c) Each thread reserves
hash tables for 80 M + 40 M slots (`compress.h:153`). This does not match the claim of a bounded
budget. We did not measure the RSS. (d) The relabelling permutes the result ids. (e) We cannot
reproduce the kernels, because the app code is missing.
Break-even (our arithmetic from paper numbers): N = T_c / (T_base·(1 − 1/s)). For uk-2007-05,
T_c = 190.62 s (rule stage only) and s = 2.13 (mean). So N ≤ 1 only if a Ligra+ kernel run takes
≥ 360 s. For CC (s ≈ 1 in Fig. 8) the compression never pays back. The paper gives no absolute
kernel times. So N per kernel cannot be computed from the paper.

**Takeaways for Everygraph.** (1) A rule tier would be a new storage variant plus a rule-aware
version of each kernel (ADR level, not a codec swap). It helps only on web-like graphs with locality.
None of our current targets (lj, orkut, twitter, Friendster in input order) is tested anywhere.
(2) Composition with gap coding is real but costly: rules break gaps. Laconic needs a whole-graph
relabelling to recover them, and still ends at 4.17 bpe vs WebGraph 3.04. (3) Determinism (D14):
pre-aggregation through rules changes the float summation order. PageRank results would then differ
bit-wise between a rule tier and the plain tier. If the planner picks the tier by memory budget,
D14 breaks unless rule use is fixed per dataset. (4) Pure Rust and wasm are feasible (hash maps,
arrays). There is nothing to reuse: the code is MIT but C++/Python and incomplete. Cheapest falsifiable
test: one pass over twitter-sym and Friendster .eg lists that counts adjacent pairs with frequency
≥ 16 and sums the edges a single round would remove. If that is under 15% of entries, drop the idea
for social graphs.

**Safe claims and do-not-claim.** Citable, with conditions (i7-12700K or Xeon Gold 6230;
12 web or host graphs; compression excluded from speed-ups): mean compression ratio 7.29
against CompressGraph 4.61 and Ligra+ 2.95, over an adjacency list of about 7.6–8 bytes per
edge (Table 3); rule-stage time on uk-2007-05 190.62 s against CompressGraph 690.43 s
(Table 4); mean peak memory 1.32× the original graph (§5.2); mean kernel speed-up 2.13×
against Ligra+ (§5.6). Do not claim: a bounded memory budget, gains against raw CSR,
results on social graphs, or reproducible kernels (app code missing).

**Citation leads.** TADOC (PVLDB 2018, 10.14778/3236187.3236203);
CompressGraph citers in the queue.

**Decision proposed.** monitor. The evidence covers web graphs only. The compressed peak memory is
often above the raw graph. Speed-ups are vs Ligra+ with compression excluded. The kernel code is
unpublished. Revisit only if the pair-count test shows more than 25% reduction on our social graphs.
