---
id: wang-2024-clusterbfs
title: Parallel Cluster-BFS and Applications to Shortest Paths
authors: Letong Wang, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2024
venue: arXiv 2410.17226; HOPC@SPAA 2025 (abstract)
doi: 10.1145/3746238.3746248 (abstract)
arxiv: 2410.17226
record: openalex:W4406142257
fulltext: https://arxiv.org/pdf/2410.17226v2
local: /home/tux/graphlab/papers/r2-kernels/2024-wang-clusterbfs.pdf sha256:07648e1acece2d3caee3ee9d913f91cf9ac0e51feebfe24fb923ef3003feef39
code: https://doi.org/10.5281/zenodo.13905461 (not fetched; licence unknown)
read: full
read_parts: [§1–5, Alg. 1–4, Thm 3.1, Figs. 1, 3, Table 2 (partly garbled), App. A] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [then-2014-msbfs, shun-2013-ligra, beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: []
---
**Problem and contract.** BFS from a cluster of k ≤ 64 sources of diameter ≤ d; per node the minimum distance and bit subsets of sources at each offset.

**How it works.** Frontier rounds; each node enters at most d+1 times; edge step `fetch_or` of seen bits plus a CAS to dedup the frontier; direction optimization. Work O(dm(k/w + 1)).

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, 18 low-diameter graphs, k = 64, d = 2 (Fig. 1, geometric means): 64 sequential BFSs 31.96 s; 64 parallel Ligra BFSs 1.18 s; C-BFS 0.064 s.

**Limits.** Low-diameter graphs; sources must form a tight cluster; relative distances, no parents; directed graphs not evaluated.

**Takeaways for Everygraph.** A deterministic primitive (OR is order-free) for landmark oracles (#96) and sampled closeness. Memory about 30 B per node for k = 64, d = 2.

**Safe claims and do-not-claim.** Safe: "bit- and thread-parallelism compose: about 20–27× each on 96 cores." Do not claim it for arbitrary source sets.

**Citation leads.** Akiba et al. SIGMOD'13 (pruned landmark labelling); Orionet (SPAA'25).

**Decision proposed.** defer until #91/#96 are scheduled; then experiment with MS-BFS.
