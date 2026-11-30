---
id: su-2025-revisiting
title: "Revisiting the Design of In-Memory Dynamic Graph Storage"
authors: Jixian Su, Chiyu Hao, Shixuan Sun, Hao Zhang, Sen Gao, Jiaxin Jiang, Yao Chen, Chenyi Zhang, Bingsheng He, Minyi Guo
year: 2025
venue: Proc. ACM Manag. Data 3(1) (SIGMOD 2025), article 70
doi: 10.1145/3709720
arxiv: 2502.10959
record: crossref:10.1145/3709720; arxiv:2502.10959
fulltext: https://arxiv.org/abs/2502.10959
local: /home/tux/graphlab/papers/dynamic/2025-su-revisiting-dgs.pdf sha256:7eb807b94f4d683732cd46d8cebbd71fda1818f4f3576185f2393a5c7a4feeb4
code: https://github.com/SJTU-Liquid/DynamicGraphStorage [MIT, checked through the GitHub API] (not cloned in this pass)
read: partial
read_parts: [abstract, §1, §5.1, §5.2, §6.1 Tables 5–6 and summary, §6.3, §6.4 Table 9]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, dhulipala-2019-aspen, zhu-2020-livegraph, deleo-2021-teseo, fuchs-2022-sortledton]
cited_by: []
---
**Problem and contract.** A systematic study of in-memory dynamic graph stores (LLAMA,
Aspen, LiveGraph, Teseo, Sortledton) inside one abstraction (vertex index, neighbour
index, concurrency control), against two static baselines: CSR and a sorted adjacency
list (AdjLst).

**How it works.** A C++ test framework (about 7,800 lines) with adapters for the original
codes and a "sandbox" that re-implements each technique so that they can be combined
(§5.1). Analytic queries run single-threaded "to focus on the DGS's" cost (§5.2, line 725
of our text copy). Graphs from 16.5 M to 265 M edges; Friendster was omitted "since
existing DGS methods frequently run out of memory" (§5.2).

**Results, with their conditions.** AMD EPYC 7543, 32 cores, 128 GB. PageRank on lj
(Table 5): CSR 4.66 s, AdjLst 9.00 s, LiveGraph 11.88 s, Aspen 13.72 s, Teseo 13.19 s,
Sortledton 13.06 s (with its optimizations). On every graph, AdjLst — a plain vector per
vertex — is already 1.03–3.5× slower than CSR on PageRank (Table 5, dl 1.43/1.39 to ct
6.58/1.88). Segmented containers have more cache misses and up to 2.6× the instructions
of CSR (Table 6, Aspen with optimizations on lj: 21.36 vs 8.27 billion). Memory (Table 9,
RSS): Aspen 3.3–11.0× CSR (§6.4; the abstract says 3.3–10.8×); the best fine-grained
method 4.1–8.9× CSR. Batches (§6.3, Fig. 19): Aspen's single writer wins above 2^8
updates per batch; lock-based methods lose throughput as batches grow.

**Limits.** In-memory only; no compressed static baseline; single-threaded analytics, so
the gap with many threads is not shown; no out-of-core case; the largest graph is
265 M edges.

**Takeaways for Everygraph.**
- The read path of a batch-grown graph should stay a contiguous array format. Even an
  uncompressed vector per vertex costs about 2× CSR on PageRank (Table 5). This supports
  m9-04's "immutable runs in the D4 format" and rejects in-place containers for the
  analytic path. No change; evidence for the existing plan.
- Batched updates suit coarse-grained snapshots (whole-batch versions); single-edge
  transactions do not fit Everygraph's product. Consistent with segments committed per
  batch.
- Cheapest test of the residual risk (reads over k runs): the m9-04 lab experiment, not a
  re-run of this study.

**Safe claims and do-not-claim.** Safe: "In a single-threaded study on graphs up to
265 M edges, CSR was 2.4–11.0× faster on queries and 3.3–10.8× smaller than five
dynamic stores (Su et al. 2025)." Do not claim: that the gap holds with many threads, on
Friendster, or against compressed formats (not measured).

**Citation leads.** The DynamicGraphStorage repository; RapidStore (same group, 2025);
GTX; Spruce; VCSR/PCSR; LSMGraph (not in their study).

**Decision proposed.** adopt as evidence (keep static runs as the read path); monitor
the group's follow-ups (RapidStore).
