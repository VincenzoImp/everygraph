---
id: sutton-2018-afforest
title: Optimizing Parallel Graph Connectivity Computation via Subgraph Sampling
authors: Michael Sutton, Tal Ben-Nun, Amnon Barak
year: 2018
venue: IPDPS 2018
doi: 10.1109/IPDPS.2018.00012
record: crossref:10.1109/ipdps.2018.00012
local: /home/tux/graphlab/papers/kernels/2018-sutton-afforest.pdf sha256:f14984c3833b7c8b9071688ac92645c9bf0aa8f633397e2d36ca3893d7a3d58e
code: https://github.com/michaelsutton/afforest (licence NOASSERTION); GAP cc.cc is the maintained version
read: full
read_parts: [§I–VII, Figs. 1–8, Tables I–III, Lemmas 1–5, Theorems 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dhulipala-2020-connectit]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** `link(u,v)` walks both endpoints to their roots and CASes the higher root to the lower; pointer-jumping compress; two neighbour rounds; the most frequent root is estimated by random probes, then all remaining edges are linked, skipping that component.

**Results, with their conditions.** 2 × 10-core Broadwell, POWER8, P100: 2.49–67.24× over SV; geomean 4.99× across architectures (figure-only, Fig. 8a). After two rounds on "web" (50.6 M, 1.95 B): about 83% linkage. Table II: 1.00–1.19 link iterations per edge.

**Limits.** No per-graph table; first-k sampling depends on vertex order; worst-case link walk O(|V|).

**Takeaways for Everygraph.** Theorem 1 (link is correct for any edge order and any partition into subsets) licenses a one-pass streamed union-find over an O(n) parent array. Invariant π(x) ≤ x makes every root its component's minimum id: canonical labels for any schedule (inference from the lemmas). Test: streamed WCC at budgets 64 MB and 4 GB and 1 and 16 threads must give identical labels on orkut and twitter.

**Safe claims and do-not-claim.** Safe: "link order-independence (Afforest Theorem 1)." Do not quote the 67× for CPUs in general.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the invariant as the written justification of the WCC label contract.
