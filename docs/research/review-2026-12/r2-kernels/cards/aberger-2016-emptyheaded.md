---
id: aberger-2016-emptyheaded
title: EmptyHeaded: A Relational Engine for Graph Processing
authors: Christopher R. Aberger, Susan Tu, Kunle Olukotun, Christopher Ré
year: 2016
venue: SIGMOD 2016 (TODS 2017 extension)
doi: 10.1145/2882903.2915213
arxiv: 1503.02368
record: crossref:10.1145/2882903.2915213
local: /home/tux/graphlab/papers/r2-kernels/2015-aberger-emptyheaded.pdf sha256:7364953a89f0376ed2730c32687100adcabc78e9cedca2b89c92056569d22724
code: https://github.com/HazyResearch/EmptyHeaded (not cloned)
read: full
read_parts: [§1–6, App. A.1, Tables 1–10, Figs. 4–7; TODS not read] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Worst-case-optimal joins over generalized hypertree decompositions; 95% of time in set intersection; sets as sorted u32 or bitsets, chosen per set; SIMD galloping above a 32:1 size ratio, else SIMD shuffling.

**Results, with their conditions.** 48-core E5-4657L v2, load excluded (Table 5): orkut 2.36 s, LJ 0.48, Twitter 56.81; order changes time up to 3×. No GAP/GBBS comparison.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Only the intersection policy matters for #51 (galloping threshold, optional bitset). Test merge vs merge+galloping on orkut; drop galloping below 5%.

**Safe claims and do-not-claim.** Do not claim faster than GAP or GBBS (never compared).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment with the intersection policy; reject the engine.
