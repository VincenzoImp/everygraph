---
id: dantonio-2026-mind-the-gap
title: Mind the Gap: The Disconnect Between Synthetic and Natural Edge Weights in Parallel Single-Source Shortest Path
authors: Marco D'Antonio, Thai Son Mai, Hans Vandierendonck
year: 2026
venue: IISWC 2026
doi: 10.1109/IISWC71020.2026.00034
arxiv: 2607.26821
record: crossref:10.1109/IISWC71020.2026.00034
fulltext: https://arxiv.org/pdf/2607.26821v2
local: /home/tux/graphlab/papers/kernels/2026-mind-the-gap-sssp.pdf sha256:9a22cbdcc8700ca653cda23094ab81598d1fd827e5da39157cdb1bd1f452dde3
read: full
read_parts: [§I–VII, Tables I–III, Figs. 1–6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, meyer-1998-delta-stepping, zhang-2020-ordered-graphit, williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, nguyen-2013-galois, dantonio-2025-wasp]
cited_by: []
---
**Problem and contract.** Do synthetic weights give the same SSSP rankings and best Δ as natural weights? 17 natural-weight graphs: 8 OSM road graphs (up to planet: 412 M nodes, 532 M edges), protein similarity, mawi, coauthorship, colisten-spotify, moliere (6.7 B edges); mostly float32 weights.

**How it works.** Distribution fits (log-normal body for all 17); 7 implementations (GAP, GBBS, Δ*, ρ, Wasp, MultiQueue, Bellman–Ford), each tuned over Δ = 2^-20 … 2^25.

**Results, with their conditions.** 2 × EPYC 7713, 128 cores, 22 sources. Sensitivity between synthetic and natural (Fig. 3b): GAP 1.94–2.98×, Δ* 1.60–2.38×, ρ 1.46–2.29×, MultiQueue 1.25–1.37×. Mean penalty of a badly tuned Δ under natural weights (Fig. 5): Wasp 4.92×, Δ* 4.23×, ρ 3.95×, GAP 2.69×, GBBS 1.97×. Best ρ is 2^13 on planet, 2^12 on isolates-sg1. Rankings can invert. GBBS gave wrong results for Δ < 1 on natural road weights.

**Limits.** Figures only, no absolute table; one machine; no parents.

**Takeaways for Everygraph.** Our SSSP benchmarks and claims must include natural weights (OSM roads plus one skewed graph); our weight generator should offer a log-normal body; zero-weight edges (moliere) and a 99%-leaf hub (mawi) are test cases for parent selection and leaf pruning. Test: our SSSP on central-america (3.6 M nodes) with natural vs uniform weights, default vs best Δ.

**Safe claims and do-not-claim.** Safe: "uniform synthetic weights can move the best Δ by orders of magnitude and invert rankings (IISWC'26)." Do not claim Δ-stepping always beats MultiQueues.

**Citation leads.** Bu, Kang, Shin on topology and weights; Walzer–Williams MultiQueue analysis (arXiv 2410.08714).

**Decision proposed.** adopt for benchmark design (natural-weight inputs, log-normal generator, zero-weight tests).
