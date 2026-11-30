---
id: sahu-2026-lowmemlpa
title: νMG-LPA and νBM-LPA — Memory Efficient GPU-based Label Propagation Algorithms for Community Detection
authors: Subhajit Sahu
year: 2026
venue: HPDC 2026, pp. 509–520
doi: 10.1145/3806645.3807602
arxiv: 2411.19901 (v1, 2024, "Memory Efficient GPU-based Label Propagation Algorithm (LPA) for Community Detection on Large Graphs")
record: openalex W7168051348 (openalex (same author query as sahu-2026-tracking))
fulltext: https://arxiv.org/pdf/2411.19901
local: /home/tux/graphlab/papers/r3-communities/2026-sahu-lowmem-lpa.pdf sha256:792cf1d8420e2fd60476dc7e7b84d6a007fa9d1dc7bf296505af8ce6a8cb45a8
code: https://github.com/puzzlef/rak-lowmem-communities-cuda (not read)
read: partial
read_parts: [arXiv v1: abstract, §1, §2 related work (memory), §3.1–3.2; ACM version inaccessible]
retrieved: 2026-11-30
cites: [sahu-2024-sketches]
cited_by: []
area: r3-communities
---
**Problem and contract.** LPA on a GPU whose per-vertex hash tables do not fit VRAM. Not
deterministic; GPU only.

**How it works.** The per-vertex table of neighbour labels is replaced by a weighted
Boyer–Moore majority vote (one slot) or a weighted Misra–Gries sketch with k = 8 slots
(heavy hitters), with a Pick-Less rule against label swaps.

**Results, with their conditions.** Abstract: νMG8-LPA uses 98× and 44× less memory than
GVE-LPA and ν-LPA, with 4.7% and 2.9% lower modularity. §1: GVE-LPA-style tables need
about 64 GB of GPU memory for the tables alone on a 3.8 B-edge graph.

**Limits.** LPA, not Leiden; the sketch is approximate, so the chosen label is not always
the best one.

**Takeaways for Everygraph.** Our per-worker exact tables grow with the largest degree a
worker met (m4-19). A bounded sketch would make the peak independent of degree and
threads, at a quality cost and with an approximate decision: that breaks "same decision
as the exact gain", so it would be a different algorithm, not a strategy. Prefer the
m4-19 fix (cap per-worker tables, or fall back to fewer threads).

**Safe claims and do-not-claim.** Safe: "sketch-based neighbour tables cut LPA memory by
up to 98× at a few points of modularity (GPU, arXiv v1)". Do not claim the HPDC numbers.

**Citation leads.** sahu-2024-sketches (Louvain/Leiden version); Misra–Gries 1982.

**Decision proposed.** reject for Leiden decisions; monitor for a future LPA preview.
