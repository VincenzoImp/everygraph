---
id: dhulipala-2022-pactrees
title: "PaC-trees: Supporting Parallel and Compressed Purely-Functional Collections"
authors: Laxman Dhulipala, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2022
venue: PLDI 2022, 108–121
doi: 10.1145/3519939.3523733
arxiv: 2204.06077
record: crossref:10.1145/3519939.3523733
fulltext: https://arxiv.org/abs/2204.06077 (v1)
local: /home/tux/graphlab/papers/storage/2022-dhulipala-cpam.pdf sha256:6f469e90b12c8986b86c4fe70b2ec54688bb925c4cf832784e700a613fff6820
code: https://github.com/ParAlg/CPAM (not read)
read: full
read_parts: [§1–11, Tables 1–5, Figs. 1–15; §6 proofs skimmed; Fig. 11 bar labels read from pdftotext -raw of p. 16]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2019-aspen, dhulipala-2018-gbbs]
cited_by: [wheatman-2024-cpma, wheatman-2024-byo]
---
**Problem and contract.** Purely functional ordered sets, maps and sequences (library
CPAM) that are compact: a balanced binary tree whose leaves are blocks of B to 2B entries,
optionally compressed (Def. 4.1). Parallel batch operations, snapshots, augmentation.
Graphs are one application (§9, §10.5).

**How it works.** Weight-balanced tree (α = 0.29); a leaf ("flat node") holds B..2B entries
in an array; the first entry uncompressed, the rest difference-coded with byte codes (§1,
§3). Only `join` and `expose` know about blocks: `expose` unfolds a block into a balanced
tree, `node` folds subtrees of size B..2B back into a block (Fig. 5, §5). User-defined
block encoders (§8). Space: s(E) + O(|E|/B + B) where s(E) is the difference-coded size —
a deterministic bound, unlike Aspen's expected one (Thm. 4.2). Graph: vertex tree and edge
trees both PaC-trees, B = 64; 2–3 bytes per edge including tree nodes (§9).

**Results, with their conditions.** Same 72-core machine as Aspen, `numactl -i all`, 144
threads (§10).
- Maps of 10^8 keys: B = 128 is 1.01× the array lower bound; with difference coding 1.03×
  a single difference-coded array (§10.1, Fig. 13).
- Graph space (Table 4, Fig. 11): PaC-tree (Diff) 1.22–2.69× smaller than Aspen. Against the
  static GBBS difference-coded CSR, my reading of Fig. 11's bar labels (series order
  inferred from the legend and Table 4) gives PaC-tree (Diff) / GBBS (Diff) = 1.20 (DBLP),
  1.43 (YouTube), 1.42 (road), 1.44 (LJ), 1.50 (Orkut), 1.36 (Friendster), 1.56 (Twitter:
  7.598 vs 4.871 GiB). The text calls PaC-tree (Diff) "the smallest format", which holds
  only among the dynamic ones.
- Kernels: 1.12× faster than Aspen on BFS, MIS, BC (Table 5). **No kernel time against the
  static GBBS baseline is reported.**
- Batch inserts: up to 719 M/s (Orkut), 527 M/s (Twitter); 1.62× Aspen (Fig. 15).
- Concurrent queries 1.85× slower than solo; updates 1.07× (Fig. 14).

**Limits.** Authors: graph study is preliminary (§10.5 end). Ours: the space comparison
with static CSR is only in a figure; kernel time against static CSR is missing here and
comes from BYO (compressed CPAM 1.37× vs compressed CSR 1.23×, both against raw CSR).

**Takeaways for Everygraph.**
- (c) Even the best compressed functional tree is about 1.2–1.6× the bytes of a static
  difference-coded CSR on the same graphs (Fig. 11, as read). With BYO's 1.11× time gap,
  this is the price a fully dynamic store pays. A static base + runs avoids it for the base.
- Determinism: deterministic chunking and a deterministic space bound (Thm. 4.2) — but tree
  shape still depends on the history of joins. Serialize content, not shape.
- The "first entry uncompressed per block" rule is the same as Everygraph's per-node
  `zigzag32(x0 − v)` start; nothing new for the codec.
- (a), (b): says nothing about files or columns. User-pluggable block encoders (§8) are
  an in-memory idea only.

**Safe claims and do-not-claim.** Safe: "PaC-trees with difference coding stored graphs in
1.2–2.7× less space than Aspen (Table 4)"; "about 1.2–1.6× more than static GBBS (reading of
Fig. 11 labels)" — say it is a figure reading. Do not claim PaC-trees match static CSR in
kernel time; the paper does not measure it.

**Citation leads.** CPMA (PPoPP 2024, carded); Blandford–Blelloch (SODA 2004); BYO.

**Decision proposed.** reject as a store; cite as the space price of a dynamic compressed
structure.
