---
id: versari-2021-zuckerli
title: "Zuckerli: A New Compressed Representation for Graphs"
authors: Luca Versari, Iulia-Maria Comsa, Alessio Conte, Roberto Grossi
year: 2020
venue: IEEE Access 8, pp. 219233–219243
doi: 10.1109/ACCESS.2020.3040673
arxiv: 2009.01353
record: crossref:10.1109/ACCESS.2020.3040673; arxiv:2009.01353
fulltext: https://arxiv.org/abs/2009.01353 (v1)
local: /home/tux/graphlab/papers/storage/2021-versari-zuckerli.pdf sha256:a1feedf0135f0eb7b17ff46906b9fb0d694d2bf20fea83afd8c13a077b70c81f
code: https://github.com/google/zuckerli @ 874ac40705d1e67d2ee177865af4a41b5bc2b250 (2022-09-28, Apache-2.0)
read: full
read_parts: [§1–5, Alg. 1, Tables 2–10, Fig. 1–2, Appendix A; code src/ file list, huffman.cc:46-126, compressed_graph.cc:68-101]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, besta-2018-loggraph, apostolico-2009-bfscompression, brisaboa-2009-k2trees, besta-2018-compressionsurvey]
cited_by: [dubuisson-2026-copypredict, carmona-2026-k2treedfs]
---
**Problem and contract.** Lossless graph compression with two modes: full decompression
(ANS, no access to single lists) and list decompression (Huffman, any list on demand). No
single-edge access. Node order is taken as given (LAW files).

**How it works.** BV structure (reference list, copy blocks, residual gaps) with changes
(§3.2): (1) every integer is a hybrid token — values < 2^k are symbols; larger values give a
symbol for (exponent, i high bits, j low bits) plus raw bits (§2, Alg. 1); chosen k=4, i=1,
j=0 (Table 2: finer tokens do not help); (2) many contexts: degree delta, last reference,
first/even/odd block, residual count and previous residual symbol select the distribution
(§3.3); (3) degrees delta-coded inside chunks of C nodes (C = 32 in list mode) — the price of
random access is decoding up to C degrees; (4) runs of zero gaps replace BV intervals;
(5) residual gaps skip values already copied; (6) reference choice by iterated cost estimates
and a DP that bounds chain length R with a (1 − 1/(R+1)) guarantee (§3.4). Tables stored once,
fixed during decode.

**Results, with their conditions.** 32-core AMD 3970X, 256 GB; LAW graphs in LAW order; W = 32,
R = 3, C = 32 (§4).
- Size (Table 7, list mode): tw-2010 12.12 bits/edge vs WebGraph 14.46 (84 %); hw-2009 4.47
  vs 4.94; web graphs 75–77 % of WebGraph, e.g. uk-2007-02 1.18 vs 1.56; full mode tw 11.97.
- Where bits go (Table 8): on tw-2010, residuals take 10.29 of 12.12 bits; references, blocks
  and degrees < 1 bit together. Without contexts: tw 13.27 (Table 6).
- Random list, during BFS/DFS (Table 9, µs per list): tw-2010 uncompressed 0.27, Zuckerli 2.74,
  WebGraph (Java) 4.61; hw-2009 0.28 / 3.39 / 5.58.
- Full sequential decode (Table 10): tw-2010 24.5 s (≈60 M edges/s, our division), WebGraph
  35.7 s; one thread.
- Compression speed 0.4–1.6 M edges/s (Table 7).
Counted: decode to memory, C++ vs Java WebGraph. Left out: multithreaded kernels on the
compressed form, reorderings, memory budgets.

**Limits.** The authors: no single-edge access; no lazy list iteration in this code. Ours:
2.7 µs per list on twitter is 5× the m2-03 target (≤ 0.5 µs on orkut) and 10× raw; decode
≈60 M edges/s/thread is far below codec 0 (Everygraph scans >1.7 G edges/s/thread target).

**Takeaways for Everygraph.**
- Compact tier (m1-16, m2-20): Zuckerli is the existence proof of the census row "Huffman over
  hybrid-integer tokens with per-block tables". On a social graph, almost all bits are
  residual gaps (Table 8), so reference copying adds little and the gain comes from entropy
  coding the gaps with context: 12.12 vs BV 14.46 on tw-2010. The census's k=4, i=1, j=0
  setting should be the first one tried (Table 2). Contexts are worth ≈10 % (Table 6).
- Cost: list access 2.7 µs and ≈60 M edges/s mean a compact tier only, never the compute codec.
- wasm and pure Rust: the method is plain integer code (Huffman decode tables, no SIMD); a Rust
  port is feasible; Apache-2.0 allows reading. Determinism: decode is exact.
- Cheapest test: the m1-16 census row already specified; add one row "Huffman tokens with
  previous-symbol context" to see the context gain on lj/orkut/twitter-sym.

**Safe claims and do-not-claim.** Safe: "Zuckerli's list-access mode stores twitter-2010 in
12.12 bits/edge against WebGraph's 14.46, on LAW order (Versari et al. 2020, Table 7)";
"on twitter-2010, residual gaps take 10.29 of 12.12 bits/edge (Table 8)"; "random list access
cost 2.74 µs against 0.27 µs uncompressed, in BFS on an AMD 3970X (Table 9)". Do not claim:
gains on reordered graphs, multithreaded speed, or comparison with byte codecs.

**Citation leads.** JPEG XL hybrid-uint coding (ref [2]); Zopfli iteration (ref [3]); citers:
Dubuisson (carded), Carmona k²-tree DFS (carded), Severo et al. vector-id compression (arXiv
2501.10479), Random Edge Coding (arXiv 2305.09705), Cologni–Vigna BvCompZ (webgraph-rs-2026).

**Decision proposed.** experiment (through the m1-16 census row; no separate build).
