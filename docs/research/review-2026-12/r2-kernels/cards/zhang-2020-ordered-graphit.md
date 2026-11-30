---
id: zhang-2020-ordered-graphit
title: Optimizing Ordered Graph Algorithms with GraphIt
authors: Yunming Zhang, Ajay Brahmakshatriya, Xinyi Chen, Laxman Dhulipala, Shoaib Kamil, Saman Amarasinghe, Julian Shun
year: 2020
venue: CGO 2020
doi: 10.1145/3368826.3377909
arxiv: 1911.07260
record: crossref:10.1145/3368826.3377909
local: /home/tux/graphlab/papers/kernels/2020-zhang-graphit-ordered.pdf sha256:d68dcc4334ec2d0bfc6aa4059e7ad734fb047a2414cfb160ad1f1b803231b727
code: https://github.com/GraphIt-DSL/graphit @ 2e0149719b10484ae4caf99257fa9448bc1aa9a9 (MIT)
read: full
read_parts: [§1–8, Tables 1–7, Figs. 2–11] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping, nguyen-2013-galois]
cited_by: [dong-2021-rho-stepping, zhang-2024-mbq, dantonio-2026-mind-the-gap]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Eager (thread-local) or lazy (Julienne-style) bucketing; bucket fusion: after a global round a thread keeps processing its own local current bucket without a barrier while it holds fewer items than a threshold.

**Results, with their conditions.** 2 × 12-core E5-2695 v3, 48 HT, integer weights [1, 1000) on social graphs. Table 4 SSSP: orkut GraphIt 0.106 s, GAP 0.107, Galois 0.234, Julienne 0.334; RoadUSA 0.224 / 0.765 / 0.276 / 3.685. Table 6, RoadUSA: fusion cuts rounds 48,407 → 1,069 and time 0.77 → 0.22 s; Twitter only 3.55 → 3.09. Table 7: eager beats lazy for SSSP (road 0.22 vs 9.48 s), lazy beats eager for k-core (Twitter 10.29 vs 44.43 s).

**Limits.** Δ autotuned per graph (300–5000 s); no parents; 2 sockets.

**Takeaways for Everygraph.** Fusion only changes which thread relaxes what, so distances stay bit-stable. Check that our SSSP fuses with a threshold of about 1000 (engine.txt: FIFO fusion of 1,024 exists). Lazy bucketing is right for k-core (ours follows Liu).

**Safe claims and do-not-claim.** Safe: "bucket fusion cut RoadUSA rounds 45× and time 3.4× (CGO'20, 24 cores)."

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt (verify ours matches).
