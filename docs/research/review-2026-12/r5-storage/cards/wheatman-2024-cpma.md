---
id: wheatman-2024-cpma
title: "CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers"
authors: Brian Wheatman, Randal Burns, Aydin Buluc, Helen Xu
year: 2024
venue: PPoPP 2024, 348–363
doi: 10.1145/3627535.3638492
arxiv: 2305.05055
record: crossref:10.1145/3627535.3638492
fulltext: https://arxiv.org/abs/2305.05055 (v3, 18 Feb 2024)
local: /home/tux/graphlab/papers/r5-storage/2024-wheatman-cpma.pdf sha256:273f37b7ead06ea081bd22a3a6d80dcd40716eacf9adbdd8f4563499a44c5990
code: not read
read: partial
read_parts: [abstract, §1, §5 opening, §6 (Tables 4–7, Figs. 9–10), §7; §3–4 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2022-pactrees, dhulipala-2019-aspen]
cited_by: [wheatman-2024-byo]
---
**Problem and contract.** A compressed, updatable ordered set in one array with gaps (a
Packed Memory Array), with parallel batch insert and delete. F-Graph stores a whole graph
as one CPMA of 64-bit (src << 32 | dst) keys; phased updates, one writer (§6).

**How it works.** Each PMA leaf keeps its first element (head) uncompressed; the rest are
deltas in byte codes. Density bounds count bytes, not elements (§5). Search is a binary
search on heads, then a leaf scan. In F-Graph, delta coding removes the source from all
edges except leaf heads and the first edge of each vertex (§6). Growing factor 1.2×.

**Results, with their conditions.** 64-core Xeon 8375C, 256 GB (AWS), 10 trials after one
warm-up (§6).
- Graph memory (Table 7): Twitter F-Graph 7.63 GB, C-PaC 8.92, Aspen 12.4; Friendster
  13.21 / 14.99 / 22.76. Twitter 7.63 GB over 2.405 G edges ≈ 3.2 B/edge (my division).
  No static CSR baseline in the table.
- Kernels (Fig. 9): 1.2× faster than C-PaC, 1.3× faster than Aspen on PR, CC, BC (PR 1.5×).
- Batch inserts 2× faster than C-PaC and Aspen (Fig. 10).
- In BYO's fixed framework the one-array compressed PMA is 1.31× slower than raw CSR and
  5.6 B/edge on average, against compressed CSR's 1.23× and 3.8 B/edge (BYO Table 5).
Counted: in-memory kernel time. Left out: a static compressed CSR baseline, build time,
weighted graphs.

**Limits.** Authors: key store only (no weights); undirected in practice. Ours: the gaps
of a PMA cost space under a budget; the structure has no persistence.

**Takeaways for Everygraph.**
- (c) The closest dynamic design to Everygraph's base: one flat, delta-coded array with
  uncompressed block heads. Even so, the gaps and per-leaf heads put it about 1.5× above
  static compressed CSR in bytes (BYO Table 5 averages 5.6 vs 3.8; Twitter 3.2 B/edge vs
  GBBS-Diff about 2.2 B/edge from the PaC-tree paper's Fig. 11, different machines). A
  static dense base with immutable runs pays none of the gap space.
- (a), (b), determinism: says nothing (PMA layout depends on insertion history).

**Safe claims and do-not-claim.** Safe: "A compressed PMA graph store used 7.63 GB for
Twitter and ran PR/CC/BC 1.2–1.3× faster than compressed trees (Table 7, Fig. 9)." Do not
claim it matches static compressed CSR; the paper never compares with it.

**Citation leads.** BP-CSR (HPEC 2024, closed); Rewired PMA (De Leo and Boncz).

**Decision proposed.** reject as a store; monitor.
