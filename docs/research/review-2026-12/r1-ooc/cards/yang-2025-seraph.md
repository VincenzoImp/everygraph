---
id: yang-2025-seraph
title: Leveraging On-demand Processing to Co-optimize Scalability and Efficiency for Fully-external Graph Computation
authors: Tsun-Yu Yang, Yizou Chen, Yuhong Liang, Ming-Chang Yang
year: 2025
venue: ACM Transactions on Storage 21(2), art. 11, 31 pages (February 2025)
doi: 10.1145/3701037
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/yang-2025-seraph.pdf sha256:55b229d1dbb796ab24420cc69491103bc11c1d1fdba4927cf688c1e65ed74dae
code: none found
record: crossref:10.1145/3701037; S2:a208313307821cfc5cc4d3b466d7533be30546c3
read: full
read_parts: [§1–6, Algs. 1–4, Tables 1–5, Figs. 1–14 text]
retrieved: 2026-12-01
area: r1-ooc
cites: [yang-2024-seraph, zhu-2015-gridgraph, vora-2019-lumos, liu-2017-graphene, yang-2024-grafu]
cited_by: []
---
**Problem and contract.** The journal version of Seraph (FAST'24, `yang-2024-seraph`):
fully external computation, memory O(c) independent of graph size.

**What the journal version adds** (compared with the FAST'24 card, section by section):
- **Construction cost** (§3.2, Table 1): building the hybrid format costs O(5E + (V/P+1)·G +
  V) I/O against O(4E) for GridGraph's grid; measured 20.6 / 475.5 / 1,294.5 / 2,906.2 s for
  Twitter / Gsh2015 / Eu2015 / RMAT, about 1.3× GridGraph's 15.6 / 382.9 / 979.9 / 2,285.5 s.
- **The format rule, stated as a cost** (§3.3.2): each chunk takes the format with the smaller
  upper bound of I/O, computed as if every vertex were active: grid = read the chunk's vertex
  data, index and edges; row = log one update per edge of the chunk. One chunk per row of
  chunks may stay in row format whatever its size, since the destination partition fits
  beside the source. Index entries are 8 B.
- **Interface and applicability** (§3.6): pseudocode of row and grid processing and the
  user's update and adjustment functions (BFS, WCC, PageRank); selective pre-computation must
  be switched off by hand for synchronous kernels; Lumos- or Grafu-style future values could
  be added by reordering grid processing (§3.6.2), not implemented.
- **Thread scaling** (§4.2, Fig. 12, Gsh2015, 4–64 threads): Seraph saturates at 16 threads
  for BFS, WCC and APSP, at 8 for k-core, and at 32 for PageRank; GridGraph saturates at 8.
  From 8 to 16 threads Seraph gains 1.36× on average. Seraph with 4 threads is 10.4× faster
  than GridGraph with 16, and 2.94× and 3.79× faster than CLIP and V-Part with 16.
- **I/O tables for pre-computation** (Tables 4–5): on RMAT, −25.8% (BFS), −25.1% (WCC),
  −15.2% (k-core), −12.1% (APSP) bytes read.
- The rest (§2.3 motivation, §4.1 comparison, §4.3 ablation, §4.4 memory sweep) repeats the
  FAST'24 numbers: 8.9×, 4.9×, 4.0× over GridGraph, V-Part, CLIP (re-implemented); PageRank
  within 11.1% of GridGraph; Seraph at 4.2 GB within 10.6% of Graphene at 16 GB; Ligra+ 1.83×
  faster with 7.2× the memory, 2.87× on PageRank. New in §4.4: Seraph at 16 GB (semi-external
  mode) is 1.31× faster than Graphene.

**Results, with their conditions.** Same server as FAST'24: Xeon Platinum 8160, 1 TB RAM
limited by cgroups, 16 threads by taskset, two Samsung NVMe at 6 GB/s total. RMAT uses 8-byte
ids (8.6 B nodes, 112 B edges).

**Check against r8's m9-07 verdict** (`r8-scale/synthesis.md` § 2). No conflict, and nothing
that settles it. The journal makes explicit that Seraph's choice per chunk is a worst-case
cost comparison between logging every edge's update and reading the grid, done once at build
time under an all-active assumption. That is the same quantity r8's experiment E3 counts,
except that Seraph does not combine updates per destination (uncombined upper bound). r8's
reading of the 29 GB figure as a worst case stands. The thread-scaling result adds one fact
for #114: on 6 GB/s NVMe, a fully external design is I/O-bound for traversal kernels from 16
threads, but PageRank keeps scaling to 32 threads, so PageRank is compute-bound there.

**Limits.** As FAST'24: re-implemented baselines, no code, no determinism discussion; vertex
passing applies updates in log order, so float sums depend on the order of the log (inference).

**Takeaways for Everygraph.** For #114 and m9-07: if a grid is ever built, decide row or grid
per cell by Seraph's build-time cost rule, with combined pair counts (E3) instead of the
uncombined edge count; budget the build at about 1.3× a plain grid build (Table 1). Nothing
for 0.1.

**Safe claims and do-not-claim.** Safe: building Seraph's hybrid format took about 1.3× the
time of GridGraph's grid (Table 1); on Gsh2015 Seraph's traversal kernels stop gaining beyond
16 threads, PageRank beyond 32 (§4.2). Do not claim: new speed-ups over FAST'24 (the
comparison numbers are the same runs).

**Citation leads.** Oasis (FAST'25; TOS 2026, `yang-2026-oasis`); Wonderland; dynamic shards
([52] in the paper).

**Decision proposed.** monitor; #114 stays deferred; m9-07's verdict unchanged.
