---
id: montresor-2013-distkcore
title: Distributed k-Core Decomposition
authors: Alberto Montresor, Francesco De Pellegrini, Daniele Miorandi
year: 2013
venue: IEEE TPDS 24(2) (PODC'11 brief)
doi: 10.1109/TPDS.2012.124
arxiv: 1103.5320
record: crossref:10.1109/tpds.2012.124
fulltext: https://arxiv.org/pdf/1103.5320 (6-page version; the TPDS version is paywalled)
local: /home/tux/graphlab/papers/r2-kernels/2013-montresor-distkcore.pdf sha256:e2c4adf2039e10a0c465f9d0d34ef4df08a3f34e84d94b8690936ca22f6c784c
read: full
read_parts: [arXiv version: §1–5, Theorems 1–5, Corollaries 1–2, Tables 1–2, Figs. 3–4] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [wen-2016-semicore, khaouid-2015-kcore-pc]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Each node starts at its degree and recomputes the locality bound from neighbour estimates; estimates only decrease and stay ≥ the true core number.

**Results, with their conditions.** Rounds ≤ 1 + Σ(d(u) − k(u)) and ≤ N − K + 1, tight (a hub-plus-path graph needs N − 1 rounds). PeerSim, random order, 50 runs (Table 1): web-BerkStan 294–322 rounds, roadNet-TX 94–103, wiki-Talk 30–33.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Convergence proof and worst-case pass bound for the streamed k-core: never cap passes for an exact result; test the fixpoint.

**Safe claims and do-not-claim.** Safe: "converges to exact core numbers; worst case O(N) passes." Do not claim "tens of passes always".

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt as the theory reference for m3-03.
