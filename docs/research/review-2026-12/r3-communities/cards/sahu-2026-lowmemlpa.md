---
id: sahu-2026-lowmemlpa
title: νMG-LPA and νBM-LPA — Memory Efficient GPU-based Label Propagation Algorithms for Community Detection
authors: Subhajit Sahu
year: 2026
venue: HPDC 2026, pp. 509–520
doi: 10.1145/3806645.3807602
arxiv: 2411.19901 (v1, 2024, "Memory Efficient GPU-based Label Propagation Algorithm (LPA) for Community Detection on Large Graphs")
record: crossref:10.1145/3806645.3807602; openalex W7168051348
fulltext: owner download 2026-11-30 (ACM DL, CC BY 4.0); arXiv v1 read earlier
local: /home/tux/graphlab/papers/r3-communities/2026-sahu-lowmem-lpa-hpdc.pdf sha256:9d954401bc0af4c6039f7d4854be07e547c0c0df1303144b4e156565d8420d55; arXiv v1 /home/tux/graphlab/papers/r3-communities/2026-sahu-lowmem-lpa.pdf sha256:792cf1d8420e2fd60476dc7e7b84d6a007fa9d1dc7bf296505af8ce6a8cb45a8
code: https://github.com/puzzlef/rak-lowmem-communities-cuda (not read)
read: full
read_parts: [HPDC version: §1–§6, Algorithm 1, Table 1, Figs. 1–6; kernel launch tuning (§4.6) read but not checked]
retrieved: 2026-11-30
cites: [sahu-2024-sketches, traag-2023-flpa]
cited_by: []
area: r3-communities
---
**Problem and contract.** LPA on one GPU when per-vertex (ν-LPA, O(|E|)) or per-thread
(GVE-LPA, O(T·|V|)) label tables do not fit. Unweighted or weighted undirected graphs;
stop when fewer than τ = 5% of labels change, at most 20 iterations. Not deterministic:
lockstep execution, atomics on shared sketches, and a symmetry-breaking rule.

**How it works.** (§4.) Each vertex's neighbour-label table becomes a weighted
Misra–Gries sketch with k = 8 slots (νMG8-LPA) or a weighted Boyer–Moore vote with one
slot (νBM-LPA). One cooperative group of k threads owns a sketch in shared memory;
warp votes find a matching or free slot, else every slot is decremented by the edge
weight. High-degree vertices (degree > 128) use several partial sketches merged at the
end (1.7× faster than one shared sketch, same modularity). The HPDC version drops the
second scan that would compute exact weights for the k candidates: the sketch's
heaviest label is taken directly (§4.4: 1.3× faster, "nearly identical" modularity).
Pick-Less (move only to a smaller label id) every ρ = 8 iterations stops label swaps.

**Results, with their conditions.** A100 80 GB with an EPYC 7742 host; CPU baselines on
a 2-socket Xeon Gold 6226R with 64 threads; 13 SuiteSparse graphs up to sk-2005 (3.8 B
edges after symmetrising), unit weights, five runs (§5).
- Memory (algorithm state only, input excluded): 2.2×, 98× and 44× less than NetworKit
  PLP, GVE-LPA and ν-LPA; ν-LPA ran out of memory on sk-2005 (Fig. 6d).
- νMG8-LPA: 51× and 2.4× faster than NetworKit and GVE-LPA, 1.1× slower than ν-LPA;
  modularity 8.4%, 4.7% and 2.9% lower. νBM-LPA: fastest (3.7× νMG8) but 20–27% lower
  modularity.
- Quality depends on the graph class: νMG8 is good on web and social graphs and poor on
  road networks and protein k-mer graphs; the author recommends GVE-LPA for road graphs
  and NetworKit for k-mer graphs (§5.2).
- k = 8 is 2.2× faster than k = 32 for 1.6% lower modularity (Fig. 1).

**Limits.** GPU only; no determinism; quality measured by modularity only (no NMI or
ground truth); LPA, not Leiden.

**Takeaways for Everygraph.** (Unchanged in substance by the full read; two details
added.)
- Our per-worker exact tables grow with the largest degree a worker met (m4-19). A
  bounded sketch would make the peak independent of degree and threads, at a quality
  cost and with an approximate decision: that breaks "same decision as the exact gain",
  so it would be a different algorithm, not a strategy. Prefer the m4-19 fix (cap
  per-worker tables, or fall back to fewer threads).
- *New:* the published method skips even the exact re-scoring of the k candidates, and
  its quality loss is concentrated on road and k-mer graphs — exactly the low-degree,
  many-community graphs where a map preview (m4-09) would most need clean clusters.
  This strengthens "reject for the map preview" beyond the determinism argument.
- *New:* the 98× memory gap is against GVE-LPA's O(T·|V|) per-thread tables (102–205 GB
  for 200 M vertices at 64 threads, §3.2). The cheaper fix for a CPU is the one already
  proposed: per-worker tables sized to the degree, not to |V|.

**Safe claims and do-not-claim.** Safe: "8-slot Misra–Gries sketches cut LPA state 44–98×
against hash-table LPAs at 3–5% lower modularity on average, with larger losses on road
and k-mer graphs (HPDC 2026, §5.2)." Do not claim the method is deterministic or that the
chosen label equals the exact best label.

**Citation leads.** sahu-2024-sketches (Louvain/Leiden version); Misra–Gries 1982;
Agarwal et al., "Mergeable summaries" (TODS 2013) for the partial-sketch merge.

**Decision proposed.** reject for Leiden decisions and for the map preview; monitor.
