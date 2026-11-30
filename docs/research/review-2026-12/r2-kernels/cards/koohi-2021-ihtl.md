---
id: koohi-2021-ihtl
title: Exploiting In-Hub Temporal Locality in SpMV-based Graph Processing
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: ICPP 2021
doi: 10.1145/3472456.3472462
record: crossref:10.1145/3472456.3472462
fulltext: https://blogs.qub.ac.uk/DIPSA/wp-content/uploads/sites/14/2023/02/htl_8.pdf
local: /home/tux/graphlab/papers/r2-kernels/2021-koohi-ihtl.pdf sha256:4944e41d0f25296d8d2c2cbf380fc8a8a2a1d4a596af33cf7326e5bc339096e3
code: not public (LaganLighter at 137ac08825e5 has no iHTL)
read: full
read_parts: [§1–5, Alg. 3, Tables 2, 4, 5, Figs. 7–8] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [zhang-2018-graphit, sun-2017-graphgrind, nguyen-2013-galois]
cited_by: []
---
**Problem and contract.** SpMV-style PageRank (f64) where in-hubs cause most random reads.

**How it works.** Relabel: in-hubs first, then vertices with edges to hubs, then the rest. In-edges of hubs go into "flipped blocks" of H hubs (H = L2 / vertex size: 128 K for f64 on 1 MB) traversed in push direction into per-thread buffers, then merged; all other in-edges are pulled as usual. A new block is added only while it keeps half of the first block's source set (§3.3).

**Results, with their conditions.** 2 × Xeon Gold 6130 (32 cores, 1 MB L2, 22 MB L3 per socket). Friendster (65 M nodes, 1.8 B edges), per iteration (Fig. 7): iHTL 627 ms, GraphIt pull 858, Galois 885, GraphGrind 1149; relabel-then-pull (Fig. 8): Rabbit 652, GOrder 682. Table 5: 16 flipped blocks, minimum hub degree 192, flipped blocks hold 45% of edges and take 22% of time. Table 4: topology 7.5 → 10.7 GiB (+42%). Table 2: preprocessing about 9.3 iterations. On average 1.5–2.4× over pull.

**Limits.** Over Rabbit order plus pull the gain on Friendster is 1.04× (627 vs 652 ms, Fig. 8); preprocessing costs about 9 iterations; buffers per thread.

**Takeaways for Everygraph.** A hybrid that fits a compressed stream: the non-hub in-lists stay as today (same order, same lanes); hub sums become sums of per-chunk partials, deterministic if the source chunks are fixed by data and merged in chunk order, but their bits differ from today's (a new contract version for hubs, or lane-exact merging). It is the partial form of the partition-centric idea, applied only where the random reads concentrate.

**Safe claims and do-not-claim.** Safe: "iHTL ran a Friendster PageRank iteration in 627 ms against 858 ms for GraphIt's pull on 2 × Gold 6130 (Fig. 7)." Do not claim a large gain over a good order: 1.04× over Rabbit order plus pull.

**Citation leads.** LaganLighter; "Locality analysis of graph reordering" (IISWC'21, not obtained); Graptor (ICS'20, closed); soft-float formats (ICS'22, closed).

**Decision proposed.** experiment, as an arm of the #22 prototype (hub-only flipped blocks).
