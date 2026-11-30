---
id: dong-2023-fastbcc
title: Provably Fast and Space-Efficient Parallel Biconnectivity
authors: Xiaojun Dong, Letong Wang, Yan Gu, Yihan Sun
year: 2023
venue: PPoPP 2023
doi: 10.1145/3572848.3577483
arxiv: 2301.01356
record: arxiv:2301.01356
local: /home/tux/graphlab/papers/kernels/2023-dong-biconnectivity.pdf sha256:2e5bb5d984e6effc69c10fdbabea3d80fbc6266edda3c0524d9fa138aca0fb83
code: https://github.com/ucrparlay/FAST-BCC @ 921a6530ebd67dca04ac5d84958488608beb4674 (MIT); also PASGAL src/BCC
read: full
read_parts: [abstract, §1, §3.3–3.4, §4 with Alg. 1, §5, §6 with Table 2, App. C–D] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2020-connectit, dhulipala-2018-gbbs]
cited_by: []
---
**Problem and contract.** Biconnected components of an undirected graph in O(n) extra space; a label per non-root vertex and a head per label.

**How it works.** (1) A spanning forest by connectivity (LDD + Jayanti–Tarjan union-find, hash bags, local search); (2) root it by an Euler tour (semisort, list ranking); (3) tags first, last, low, high, parent with a sparse-table RMQ; (4) connectivity on the implicit skeleton (G without fence tree edges and back edges); (5) heads from fence edges. O(n+m) expected work, polylog span.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, median of 10, 27 graphs (Table 2): orkut 0.103 s vs GBBS 0.158, sequential Hopcroft–Tarjan 3.14; TW 1.44 vs 2.83; FT 3.10 vs 6.44; USA road 0.336 vs GBBS 4.64, sequential 2.25; HL12 89.1 vs 104. Geomean 3.1× over the best baseline per graph; 10× over GBBS on large-diameter graphs. Tarjan–Vishkin needs up to 11× more space (Fig. 7).

**Limits.** One 4-socket machine; labels depend on the forest (the partition does not).

**Takeaways for Everygraph.** The algorithm of record for a biconnectivity, articulation point and bridges kernel (portfolio rank 5). It reuses connectivity twice; new pieces: spanning-forest output from WCC, Euler tour with list ranking, sparse-table RMQ, a filtered second WCC. The partition is unique; canonicalize labels in a post-pass. Bridges from the tags of tree edges (inference). Oracle: sequential Hopcroft–Tarjan. Test: a bridges-only kernel on orkut and an OSM road vs sequential Hopcroft–Tarjan at 16 threads.

**Safe claims and do-not-claim.** Safe: "FAST-BCC: O(n) space, 3.1× geomean over the best baseline on 192 hyper-threads (PPoPP'23)." Do not claim its labels are canonical.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as the algorithm of record for the future kernel; schedule after WCC can output a spanning forest.
