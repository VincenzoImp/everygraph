---
id: chen-2023-compressgraph
title: "CompressGraph: Efficient Parallel Graph Analytics with Rule-Based Compression"
authors: Zheng Chen, Feng Zhang, JiaWei Guan, Jidong Zhai, Xipeng Shen, Huanchen Zhang, Wentong Shu, Xiaoyong Du
year: 2023
venue: SIGMOD 2023 (Proc. ACM Manag. Data 1(1), Article 4)
doi: 10.1145/3588684
record: openalex:W4380433106; crossref:10.1145/3588684
fulltext: https://people.iiis.tsinghua.edu.cn/~huanchen/publications/compressGraph-sigmod23.pdf (co-author Huanchen Zhang's page; publisher version)
local: /home/tux/graphlab/papers/r5-storage/2023-chen-compressgraph.pdf sha256:9093095aa77d2a1593deb029f23f31c1566508dcedfd8615e880924753d077e6 (text: /home/tux/graphlab/papers/r5-storage/txt/2023-chen-compressgraph.txt)
code: https://github.com/ZhengChenCS/CompressGraph @ 70a8b761842f2d6999fc7cce98aeb6d75e24ff0e (MIT); clone at /home/tux/graphlab/scratch/competitors/compressgraph
read: full
read_parts: [§1–8 text, Table 1, Listing 1, Alg. 1, Figs. 13–15 text (Figs. 11–12 bars not read value by value), README.md, docs/batch-compression.md, src/compress.cpp (head), src/apps_ligra/{pagerank,bfs,sssp,triangle}.cpp]
retrieved: 2026-12-01
area: r5-storage
cites: [besta-2018-compressionsurvey, boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: [koohiesfahani-2024-paragrapher, koohiesfahani-2025-pgfuse, xu-2024-laconic]
---
**Problem and contract.** CompressGraph runs kernels directly on a grammar-compressed adjacency
list. A repeated neighbour sequence becomes a rule, and a rule is a virtual vertex. The edge types
are v2v, v2r, r2v and r2r. The user gives one operation per edge type and one condition per element
type (§3.2). Results are exact for the kernels shown (correctness sketch §3.2 and §4.3), and the
paper names no approximation. BFS gives exact levels because r2v and r2r edges do not add 1
(Listing 1). The repository SSSP does the same (`src/apps_ligra/sssp.cpp:11,29`). The repository
BFS is plain Ligra BFS with parent pointers (`bfs.cpp:7,11`). There a parent can be a rule id, so
the tree is not the original BFS tree. Weighted graphs need aggregate weights per rule edge
(sum, min, max, avg) and a `src_root` record (§5). Their SSSP evaluation used random weights and
gave 27.52% space saving (§6.6).

**How it works.** Compression (§5): it sorts each list, puts one unique separator per vertex, and
runs a TADOC/Sequitur-style digram grammar over the whole concatenated text. This is serial and
O(V+E). The original repo compressor is Re-Pair with a heap and a hash table (`src/compress.cpp`).
A rule filter then removes rules with (freq−1)(len−1)−1 ≤ 16. Kernels (§4): "two-level traversal".
A rule is processed once per traversal and its result is reused by every parent. Traversal is
synchronization-free across levels, with a corrective step for distance kernels (§4.3). On GPU,
in-edges let each rule pull, which avoids atomics (§4.4). In the CPU code, PageRank first pushes
p/deg from real vertices into rules and real vertices. Then it pushes the rule sums down, one rule
depth at a time, with atomic `writeAdd` (`pagerank.cpp:16,23–31,115–116`). The work per iteration
is the compressed edge count, not |E|. A 2026 commit adds exact parallel batch compressors for CPU
and CUDA. They do L/R pair rounds with a minimum frequency of 16 and 12 rounds. The docs say they
are deterministic and that CPU and GPU give the same output (`docs/batch-compression.md`).
`src/apps_ligra/triangle.cpp` is a third-party extension. It marks rule ids as neighbours without
expanding them (`triangle.cpp:18–19,48`). So it looks wrong for graphs with rules. We did not run it.

**Results, with their conditions.** Machine: i9-10900X (10 cores, 20 threads), 128 GB, RTX 3090
(§6.1). Datasets (Table 1): 11 web or host graphs plus one social graph, hollywood-2009. Compression
ratio γ = adjacency-list size / compressed size. The Size column is about 7.6 bytes/edge
(sk-2005: 14.9 G for 1.95 G edges). γ goes from 2.15 (gsh-2015-host) to 6.77 (uk-2007-05@1M).
*hollywood-2009* (social, co-star cliques, favourable) has γ = 2.39, with 2.1 M rules for 114 M
edges. Its redundancy ratio is 57.8%, against 85.3% for sk-2005 (§2.2). CC throughput is
1.69×10⁷ edges/s at 8.81 bpe (Fig. 13, average over the datasets). Speed-ups are 1.97× vs Ligra+
on CPU and 3.95× vs Gunrock on GPU. For the four largest graphs the GPU baseline is GraphBIG,
because Gunrock ran out of memory (§6.2). PR and HITS gain the most. Compression time is excluded
from the speed-ups. The paper argues amortization over many users (§6.6, "Application scope").
Compression time: the paper says only "31.29% shorter than Ligra+" (§6.6) and gives no absolute
numbers. Laconic measured CompressGraph on the same graphs at 690 s on uk-2007-05 vs Ligra+ 605 s
(xu-2024-laconic, Table 4). It also measured CompressGraph's peak memory at 65.4 GB for a 28.65 GB
graph (Laconic Table 2). The two papers disagree. The repo docs give a batch-CPU run on Reddit
(115 M edges, 20 threads, i7-12700K): 2.64 s, which removed 40.09% of the stored entries.
Composition: the rule output is a normal CSR, so WebGraph can code it further. The combined bpe is
"the smallest" in Fig. 13, but the text gives no number.

**Limits.** Authors: optimal grammars are NP-hard. Rule length and frequency thresholds trade space
against speed, and they pick them with a learned MLP (82.5% accuracy) (§6.5). Ours: (a) one social
graph only, a favourable one. There is no twitter, Friendster or random-id graph. (b) Atomic float
adds and the changed summation order make PageRank bits depend on thread schedule and on the rule
set. (c) Kernels with set semantics (triangles, k-core, Leiden) need rule expansion. The
paper does not cover them. (d) The baseline is Ligra+ (byte codes), not raw CSR.
Break-even (our arithmetic): N = T_c / (T_base·(1 − 1/s)). With Laconic's T_c = 690.43 s for
uk-2007-05 and s = 1.97, N ≤ 1 needs a Ligra+ kernel run of ≥ 1,403 s. The paper gives no
absolute kernel times, so N per kernel cannot be computed.

**Takeaways for Everygraph.** It is the same idea as xu-2024-laconic, and the same decision
applies. (1) It belongs to an ADR on a rule tier, not to the codec spec. (2) It helps for
sum/min/or push or pull kernels (PageRank, BFS distances, WCC, SSSP) on graphs with repeated
sorted sub-sequences. (3) D14: PageRank would need a fixed rule set per dataset and a fixed
reduction order (pull through in-rules, level by level) to stay deterministic. Its bits would
still differ from the plain tier. (4) The new batch compressor (OpenMP, deterministic, about
2.6 s per 10⁸ edges in the repo docs) is the cheapest instrument for the test in
xu-2024-laconic. Run it offline on twitter-sym and Friendster under an 8 GB limit, and count
the removed entries. Pure Rust and wasm: feasible, nothing to reuse (MIT C++).

**Safe claims and do-not-claim.** Citable, with conditions (i9-10900X, 20
threads; 11 web or host graphs and hollywood-2009; compression time excluded): mean
speed-up 1.97× against Ligra+ on CPU and 3.95× against Gunrock on GPU (§6.2); compression
ratio 2.15–6.77 against an adjacency list of about 7.6 bytes per edge (Table 1). Do not
claim: speed-ups against raw CSR, results for social graphs with random-like ids, an
absolute compression time (the paper gives none; Laconic measured 690 s on uk-2007-05),
or deterministic PageRank (atomic float adds).

**Citation leads.** TADOC: Zhang et al., "Efficient document
analytics on compressed data", PVLDB 2018 (10.14778/3236187.3236203), the grammar method it
reuses. Citers in the queue: Par-RCP, space-efficient compact representations (ICDE 2025),
rule-graph updates, C²graph. Citers here: xu-2024-laconic, koohiesfahani-2024-paragrapher,
koohiesfahani-2025-pgfuse.

**Decision proposed.** monitor. The gains are kernel-only, vs Ligra+, on web graphs. The one social
graph is a clique-rich co-star graph. The compression-time claim conflicts with Laconic's
measurement.
