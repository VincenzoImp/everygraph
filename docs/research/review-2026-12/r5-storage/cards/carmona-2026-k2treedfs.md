---
id: carmona-2026-k2treedfs
title: "Extended Depth-First Representations of k²-trees"
authors: Gabriel Carmona, Paolo Ferragina, Giovanni Manzini, Francesco Tosoni
year: 2026
venue: arXiv preprint; journal extension of Carmona, Manzini, "Depth First Representations of k²-trees", SPIRE 2025, LNCS, pp. 28–44, doi 10.1007/978-3-032-05228-5_4
arxiv: 2607.28136
record: openalex:W7171956788; arxiv:2607.28136
fulltext: https://arxiv.org/abs/2607.28136
local: /home/tux/graphlab/papers/storage/2026-carmona-k2treedfs.pdf sha256:c50efabde3b77b3ace8f5c9c5237f0d2f160d7098bd445f8714d4ac05e6685b0 (text: /home/tux/graphlab/papers/storage/txt/2026-carmona-k2treedfs.txt)
code: https://github.com/acubeLab/k2tree (EDF-1, CEDF), https://github.com/Yhatoh/k2tree (BP, CBP), https://github.com/Yhatoh/dfs-kdtree, https://github.com/Yhatoh/rpq-matrix (not cloned; licences not checked)
read: full
read_parts: [§1–7, Lemmas 1–7 (statements), Tables 1–8 in full, Tables 9–18 (text and headers), Figs. 1, 6, 7]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: []
---
**Problem and contract.** The paper studies static, lossless k²-trees (k=2) laid out depth-first,
so that whole-matrix operations scan memory in order. The operations are matrix-vector product
(SpMV, the PageRank kernel), matrix sum and matrix product. All are exact, on binary matrices,
in a single thread. A parallel version is future work (§7).

**How it works.** PDF (§4.1): the k² child bits of each internal node in DFS order. A
left-to-right scan of this bitvector gives SpMV in time linear in the structure. EDF (§4.2) adds
"skip" sizes for subtrees above τ = m_τ√N nodes, kept in a separate array, so a query can jump over
a subtree. EDF-1 also collapses all-ones submatrices. BP and CBP (§4.3, §5.1) use balanced
parentheses. CEDF and CBP (§5) find identical subtrees with a suffix array and LCP array over
(depth, 4-bit block) pairs, in linear time. They replace each repeated subtree with a pointer
(block 0000 plus array Rc). This "subtree grammar" is the k²-tree version of rule compression.

**Results, with their conditions.** Machine: Xeon Gold 6132 @ 2.6 GHz, 394 GiB. Time and peak
memory are measured with /usr/bin/time. SpMV is the mean of 100 runs (§6, §6.2). The paper does
not say whether loading is inside the timed part. Space (Table 3, bits per nonzero; web graphs
from LAW): UK-2005 (936 M edges) K2-TREE 2.89, EDF-1 2.02, CEDF 1.80. EU-2005 4.33/3.65/3.52.
AM-2008 (Amazon co-purchase, less clustered) 9.88/9.31/10.38. Wikidata relation matrices are
5.7–53 bpe (Table 4). Random matrices (only 1,000×1,000) are 13–34 bpe at densities 10⁻²–10⁻⁴
(Table 5). SpMV (Table 6): UK-2005 K2-TREE 23.93 s, EDF-1 8.54 s, CEDF 13.00 s. Our arithmetic:
that is 25.6, 9.1 and 13.9 ns per edge, single thread. On EU-2005, EDF-1 takes 0.31 s, or 16 ns
per edge. There is no CSR or WebGraph baseline. There are no neighbour or reverse-neighbour query
timings. There are no construction times. EDF-1 and CEDF have the lowest peak memory in matrix
sum and product (§6.6–6.7).

**Limits.** Authors: no layout wins every operation. K2-TREE is best on very sparse matrices
(§7). Ours: (a) SpMV at about 9 ns per edge, single thread, is likely several times slower than a
single-threaded CSR scan. This is our estimate: the paper has no CSR baseline. (b) No construction
time or construction memory, so the break-even cannot be computed. (c) The neighbour-query cost
of the DFS layouts is not measured. Single-entry access is "inefficient" in PDF (§4.1). (d) Web and
Wikidata only, with no social graphs, and no parallel code.

**Takeaways for Everygraph.** (1) A depth-first layout makes a full scan of a k²-tree sequential.
That closes much of the gap to CSR for SpMV (2.8× over level-wise on UK-2005). The scan is
direction-free, so one structure gives both A·x and Aᵀ·x. That is the only claim here that touches
our need to store out- and in-adjacency. (2) It is still unproven against CSR and on social
graphs, and it has no parallel version. Our kernels need per-vertex lists in parallel under D14.
(3) Pure Rust and wasm are easy, and the build is deterministic. Cheapest falsifiable test: extend
the test in brisaboa-2009-k2trees with a single-thread EDF-1 SpMV vs a single-thread .eg PageRank
iteration on twitter-sym, as an exploratory interleaved A/B.

**Safe claims and do-not-claim.** Citable, with conditions (Xeon Gold 6132,
one thread, mean of 100 runs, LAW web graphs): on UK-2005, EDF-1 is 2.02 bits per nonzero
and does SpMV in 8.54 s against 23.93 s for the level-wise k²-tree (Tables 3 and 6), about
9 ns per edge by our arithmetic. Do not claim: that it is competitive with CSR (no CSR
baseline), any construction time, any neighbour-query time, or any result for social
graphs or for parallel code.

**Citation leads.** Conference version: Carmona, Manzini, SPIRE 2025
(10.1007/978-3-032-05228-5_4). Tosoni et al., "Toward Greener Matrix Operations by Lossless
Compressed Formats", IEEE Access 2025 (10.1109/ACCESS.2025.3555119). Fariña et al. DFUDS
k²-tree and Arroyuelo et al. (queue). Code: github.com/acubeLab/k2tree.

**Decision proposed.** monitor. It is the best k²-tree scan result so far, but it has no CSR
baseline, no build cost, no social graphs and no parallelism.
