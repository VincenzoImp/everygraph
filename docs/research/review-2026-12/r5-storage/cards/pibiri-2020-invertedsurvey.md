---
id: pibiri-2020-invertedsurvey
title: Techniques for Inverted Index Compression
authors: Giulio Ermanno Pibiri, Rossano Venturini
year: 2020
venue: ACM Computing Surveys 53(6), article 125, pp. 1–36
doi: 10.1145/3415148
arxiv: 1908.10598
record: crossref:10.1145/3415148; arxiv:1908.10598
fulltext: https://arxiv.org/abs/1908.10598 (v2, 3 Aug 2020)
local: /home/tux/graphlab/papers/storage/2020-pibiri-invertedsurvey.pdf sha256:b9460bd6b7d4b09cb19b98c708e6b4a87d8e25f6cd8e90b875d3b2419404477e
code: https://github.com/jermp/2i_bench (not cloned)
read: partial
read_parts: [§1, Table 1, §2 byte-aligned codes (VByte, varint-GB, G8IU, Masked VByte, Stream VByte, SC-dense), §3 Elias–Fano and partitioning (incl. Opt-VByte paragraph), entropy-coding intro, §5 related, §6 experiments (Tables 9–13 text, Table 11 values), §7 conclusions; §2.1–2.5 universal codes and §4 list-level methods skimmed only]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2018-streamvbyte, plaisance-2015-maskedvbyte, lemire-2015-simdbp128, ottaviano-2014-pef, chambi-2016-roaring, lemire-2016-roaring, lemire-2018-croaring]
cited_by: []
---
**Problem and contract.** A survey of codes for sorted integer lists (posting lists), with an
experimental comparison of 12 representations on sequential decode, AND and OR.

**How it works.** Covers integer codes (unary, γ/δ, Golomb/Rice, ζ, Fibonacci, VByte family incl.
Stream VByte), list codes (block-based PFor/Simple/BP, Elias–Fano and partitioned EF, BIC,
Roaring, Slicing, DINT, Opt-VByte), and entropy coding (Huffman, ANS). Opt-VByte (§3): a list
is split optimally into blocks coded either with VByte or as a bitmap, in Θ(n) time (Pibiri–
Venturini 2019).

**Results, with their conditions.** Intel i9-9900K 3.6 GHz, 64 GB, gcc 9.2 `-O3 -march=native`,
memory-mapped and warmed, 3 runs (§6). Gov2, ClueWeb09, CCNews with URL-ordered docIds.
**Only lists longer than 4,096 are kept** (93–98 % of postings) (§6 Datasets).
- Table 11 (bits/int; ns/int sequential decode), Gov2 / ClueWeb09 / CCNews:
  VByte (Masked) 8.81/9.20/9.29; 0.96–1.09 ns. Opt-VByte 3.89/5.72/6.42; 0.72–0.92 ns.
  PEF 3.12/4.99/5.45; 0.76–1.31 ns. BIC 2.94/4.43/5.24; 5–7 ns. Opt-PFor 3.63/5.46/6.07;
  1.4–1.8 ns. Roaring 6.63/9.78/9.49; 0.50–0.71 ns.
- Prefix sum of gaps costs 0.5 ns/int, "sometimes dominating" gap decoding (§6).
- AND/OR: Roaring and Slicing fastest; PEF, DINT, Opt-VByte, Simple16, Opt-PFor and QMX form one
  trade-off cluster (Tables 12–13, Fig. 7).
Counted: full-list decode into 32-bit buffers; query time materializing results. Left out:
Stream VByte in the experiments (only Masked VByte), lists ≤ 4,096, random single access,
multithreading.

**Limits.** The authors: no single best method; data-dependent. Ours: the experiment excludes
exactly the list lengths of Everygraph (17–76 on average); its gap distributions come from
URL-ordered documents, which have many gaps of 1, unlike social graphs in input order.

**Takeaways for Everygraph.**
- Codec 0: no direct evidence for short lists. The 0.5 ns/int prefix-sum cost supports the
  SIMD prefix sum item in m2-03.
- Compact tier (m1-16): Opt-VByte (VByte blocks or bitmap blocks, optimal partition) is the
  survey's best byte-level trade-off (≈4–6 bits/int on long, ordered lists at < 1 ns/int).
  It is a candidate the census does not list; it pays only where dense runs exist (web graphs,
  reordered graphs). Cheapest test: add "Stream VByte block or bitmap block, optimal partition"
  as one size-only row of the census on the reordered graphs.
- Hub lists (m1-17): for lists of millions, PEF and Opt-VByte give NextGEQ skips in the list
  itself. Useful for intersections in triangle kernels; the chunked record of m1-17 is the
  simpler version.

**Safe claims and do-not-claim.** Safe: "on posting lists longer than 4,096, PEF uses 3.1–5.5
bits/int and Masked VByte 8.8–9.3 at ≈1 ns/int (Pibiri–Venturini 2020, Table 11)"; "the prefix
sum costs about 0.5 ns per integer (§6)". Do not claim: rankings for short lists or for graph
adjacency; any Stream VByte number from this survey's experiments.

**Citation leads.** Pibiri–Venturini, "On optimally partitioning variable-byte codes" (TKDE
2019/2020, Opt-VByte); DINT (Pibiri, Petri, Moffat, SIGIR 2019); Moffat–Petri ANS-based index
compression (CIKM 2017, ADCS 2018); Clustered Elias–Fano (TOIS 2017).

**Decision proposed.** experiment: one size-only Opt-VByte-style row in the m1-16 census.
