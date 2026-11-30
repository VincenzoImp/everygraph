---
id: dey-2025-landscape
title: On the Landscape of Graph Clustering at Scale
authors: Saikat Dey, Sonal Jha, Frank Wanye, Wu-chun Feng
year: 2025
venue: IPDPS Workshops 2025
doi: 10.1109/IPDPSW66978.2025.00125
fulltext: https://vtechworks.lib.vt.edu/bitstreams/7d21b638-86e4-4bb3-a7cc-45cc3a15ad31/download
local: /home/tux/graphlab/papers/r3-communities/2025-landscape-clustering.pdf sha256:ac5b27039f7667893066d9fbddab3e5ae4dd7c11bd6661e41010c0dda9abb336
code: Vite, Grappolo, RelaxMap, GossipMap, IntegratedSBP (not read)
read: full
read_parts: [whole paper: §I–§VI, Tables I–V, Figs. 1–7, Characterizations 1–11]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [lu-2015-grappolo, peixoto-2021-descriptive, guimera-2004-fluctuations]
cited_by: []
area: r3-communities
---
**Problem and contract.** Same-hardware comparison of parallel and distributed Louvain (Grappolo, Vite), Infomap (RelaxMap, GossipMap) and stochastic block partitioning (SBP), up to 45 M edges.

**How it works.** Quality by modularity and by iNDL = 1 − H_alg / H_null, the DC-SBM description length (graph-tool) of the result against one block; iNDL ≤ 0 means "no more informative than one cluster".

**Results, with their conditions.** Louvain (distributed) gives iNDL ≤ 0 on 9 of 23 real graphs and Infomap on 15; SBP on 1. Modularity stays positive (≈ 0.4 for Louvain on wiki-Talk) where iNDL says there is no structure (Characterization 6). On synthetic Graph Challenge graphs with ≥ 10^6 vertices, the Louvain codes returned modularity near 0 or negative even on easy graphs (Table IV) — a sign the implementations, not Louvain, failed. SBP is 2–3 orders slower; all three plateau before 96 threads; Louvain spends > 70% in MPI on 32 nodes.

**Limits.** Weak Louvain implementations (Vite/Grappolo), no Leiden, directed graphs symmetrized by the tools, one machine type, ≤ 45 M edges.

**Takeaways for Everygraph.** Independent support for T12: a description-length test on the produced partition separates "structure" from "no structure" where modularity cannot, and it is computed from block edge counts only. Where: m4-07 / m4-16, E5. Do not use its Louvain numbers as evidence about Louvain quality.

**Safe claims and do-not-claim.** Safe: "on 23 graphs ≤ 45 M edges, the tested Louvain and Infomap codes often scored iNDL ≤ 0 while modularity stayed positive". Do not claim "Louvain is uninformative" in general.

**Citation leads.** Wanye et al. SamBaS (sampling SBP, TNSE 2024); Peixoto & Kirkley 2023 (implicit models, cheap lunches); Ghosh et al. HPEC 2019 (scaling and quality of modularity methods).

**Decision proposed.** adopt iNDL (or the per-level description length of T12) as the non-informative flag in E5.
