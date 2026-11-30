---
id: li-2020-coretree
title: Scaling Up Distance Labeling on Graphs with Core-Periphery Properties
authors: Wentao Li, Miao Qiao, Lu Qin, Ying Zhang, Lijun Chang, Xuemin Lin
year: 2020
venue: SIGMOD 2020, pp. 1367–1381
doi: 10.1145/3318464.3389748
record: Crossref 10.1145/3318464.3389748
local: /home/tux/graphlab/papers/r6-systems/2020-li-coreperiphery.pdf sha256:851dc4b7746d9cbbb20fc07e44193b8ec8bab8a8b81bba9518e80477dfbe0e1a
read: full
read_parts: [§1–§8, Theorems 1–4, Lemmas 1–6, Tables 1–3, Figs. 7–14]
retrieved: 2026-11-30
area: r6-systems
cites: [akiba-2013-pll]
cited_by: []
---
**Problem and contract.** Exact distance queries by labeling on large social and web
graphs, where 2-hop labels are too big. Shows why, and trades index size for query time.

**How it works.**
- Theory (§4.1, Theorem 1): the smallest possible maximum 2-hop label size is Θ(treewidth)
  up to log n, so any 2-hop index is about n × treewidth; social and web graphs have large
  treewidth (web graphs hold cliques of > 3,000 nodes).
- **Core-tree decomposition** by minimum degree elimination (MDE): eliminate nodes while
  their bag has at most d + 1 nodes (the *bandwidth* d); the rest is the core (§4.2–4.3).
- **CT-Index** (§4.3–4.4): PLL (in practice PSL, its parallel version) on the core, a
  weighted graph with "local distances"; for each periphery node, local distances to its
  tree ancestors and to its tree's interface (≤ d core nodes). A query takes up to d × d
  core lookups when both ends are in the periphery. Size O((h_F + d)(n − |core|) +
  |core| log|core| × tw).
- d chosen by binary search so the index fits a memory limit (Exp. 7).

**Results, with their conditions.** 48 cores, 384 GB, index built with 45 threads; 30
graphs up to UK07 (5.5 B edges), 10⁶ random queries.
- CT-100 was the only method to build on all 30 graphs; PSL+ failed on 6 (Fig. 7). Index
  4.79× smaller than PSL+ on average; queries 7.55× slower than PSL+, below 0.4 ms on all
  graphs (0.39 ms on UK07).
- UK05 (0.94 B edges): index 182.94 GB at d = 5, 69.02 GB at d = 20, 29.11 GB at d = 100
  (§7, Exp. 4).
- Their "Friendster" (FRIE) has 8.66 M nodes and 55 M edges (Table 2): **not** the SNAP
  Friendster (65.6 M nodes, 1.8 B edges) used in our lab.

**Limits.** In memory; index sizes on billion-edge graphs are tens of GB even at d = 100;
query cost grows with d²; static graphs.

**Takeaways for Everygraph** (m7-07's "PLL on the k-core" arm).
- The arm as written is mis-specified: the core that works is the MDE core with a
  bandwidth d, not the k-core, and the periphery needs its own tree index.
- At our scale it does not fit: a 0.94 B-edge web graph needs 29 GB at d = 100, above the
  16 GiB machine budget. Landmark methods (HL 2.5–5.2 GB on Friendster) stay first.
- The *budget-driven parameter* (binary search on d against a memory limit) is the
  pattern the owner asked for: an index whose size follows the budget. If m7-07 ever
  offers a labeling for graphs of ≤ ~10⁸ edges, choose its d this way.
- Theorem 1 is the citable reason why full 2-hop labeling is out for social graphs.
- Where: m7-07 method list (drop or reword the k-core arm). Cost: an issue edit. Test:
  none needed for the drop; for small graphs, CT-Index size at d = 20/100 on orkut.

**Safe claims and do-not-claim.** Safe: "any 2-hop labeling needs labels of order the
treewidth in the worst case (Theorem 1)"; "CT-Index answered queries under 0.4 ms on graphs
up to 5.5 B edges with 384 GB". Do not cite its "Friendster" numbers as the SNAP
Friendster.

**Citation leads.** Akiba et al. 2012 (core-tree for shortest paths); Ouyang et al. 2018
(H2H, road networks).

**Decision proposed.** reject the k-core PLL arm for 0.1-scale graphs; monitor CT-Index
for graphs up to ~10⁸ edges.
