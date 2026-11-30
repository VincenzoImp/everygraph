---
id: dhulipala-2020-connectit
title: ConnectIt: A Framework for Static and Incremental Parallel Graph Connectivity Algorithms
authors: Laxman Dhulipala, Changwan Hong, Julian Shun
year: 2020
venue: PVLDB 14(4) (VLDB'21)
doi: PVLDB 14(4) DOI not verified (an earlier guess resolved to another work); arXiv extended version read
arxiv: 2008.03909
record: s2:7230bfd908ad47e0c4cfb4fe8b90637ac03cc153 (OpenAlex budget exhausted)
fulltext: https://arxiv.org/abs/2008.03909v4
local: /home/tux/graphlab/papers/kernels/2020-dhulipala-connectit.pdf sha256:ea77fc46ff46c7a31b6c7dd55b6f7e5da7a9599a41fb1f4fac0f61cc2c33737f
code: https://github.com/ParAlg/gbbs benchmarks/Connectivity/ConnectIt @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
read: full
read_parts: [§1–6, Tables 1–5, 7, 8, Figs. 1–5, App. C.5, C.5.1, C.6, Alg. 14; App. B, C.1–C.4, D skimmed] (delegated to the connectivity reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [sutton-2018-afforest, blelloch-2012-internaldet]
cited_by: [wang-2023-scc, fedorov-2023-detunionfind, liu-2024-kcore-batched]
---
**Problem and contract.** Static and incremental connectivity (and spanning forest) on multicores: sample, then finish while skipping the most frequent label.

**How it works.** Sampling by k-out (first edge + k−1 random), BFS or LDD; finish by union-find variants (UF-Rem-CAS, Async, Hooks, Early, JTB), Liu–Tarjan, SV or label propagation. Rem-CAS links the larger root under the smaller (Alg. 14), so roots are component minima.

**Results, with their conditions.** 4 × E7-8867 v4, 144 hyper-threads, loading not timed. com-Orkut (Table 3): UF-Rem-CAS without sampling 19.1 ms; with k-out 8.6 ms; LDD + Rem-CAS 8.5 ms; GAP Afforest on that machine 73.2 ms. Table 8: GatherEdges (one indirect read per edge) 16.5 ms, so sampled ConnectIt reads less than one indirect value per edge. k-out sampling: 1.4–3.9× over no sampling on low-diameter graphs. Hyperlink2012: 8.20 s. Our official same-machine run: ConnectIt 0.0190 s, GAP 0.0127, ours 0.0181 on orkut at 16 threads (R file) — GAP Afforest is the fastest here, unlike on the paper's 4-socket machine.

**Limits.** In RAM on one NUMA box; the semi-external variant is future work (§C.6); first-k sampling fails on lexicographically ordered web graphs; Rem splicing is not linearizable for mixed finds and unions.

**Takeaways for Everygraph.** Min-root linking gives canonical labels for free (D14 holds). Streamed: k-out needs two passes, no sampling one pass. Test: sampling phase alone vs GatherEdges on orkut on our machine; if WCC exceeds about 1.5× GatherEdges, the loss is in the finish phase.

**Safe claims and do-not-claim.** Safe: "ConnectIt-style k-out sampling + Rem-CAS union-find." Do not claim ConnectIt proves k-out bounds for k = 2 (Holm et al. need k = Ω(log n); a 2026 preprint claims k ≥ 2).

**Citation leads.** Holm et al. k-out; Jayanti–Tarjan concurrent union-find; "Two choices suffice" (arXiv 2610.42067); FastCC (TACO'26, missing).

**Decision proposed.** monitor (we follow it); experiment: a one-pass, no-sampling variant for the streamed source.
