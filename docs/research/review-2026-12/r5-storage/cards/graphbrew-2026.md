---
id: graphbrew-2026
title: "GraphBrew: composable vertex layouts (C++17/OpenMP framework, UVA LavaLab)"
authors: UVA-LavaLab (repository; no paper found)
year: 2026
venue: software (GitHub)
record: none (no paper found: arXiv API "all:GraphBrew" 0 hits; Crossref title query no match, 2026-11-30)
fulltext: https://github.com/UVA-LavaLab/GraphBrew
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/code/GraphBrew
code: https://github.com/UVA-LavaLab/GraphBrew @ f979a2089e430a7e81bed2df998b443fcfb92c6a (commit date 2026-09-01; BSD-3-Clause text with "Copyright (c) 2015, The Regents of the University of California", inherited from GAPBS)
read: code
read_parts: [README.md, LICENSE, wiki/Reordering-Algorithms.md, wiki/Benchmark-Suite.md (Amortization), wiki/FAQ.md, file list of bench/include/graphbrew/reorder/ (19 files, 27,877 lines), reorder_gorder.h header comment]
retrieved: 2026-11-30
area: r5-storage
cites: [arai-2016-rabbitorder, wei-2016-gorder, faldu-2019-dbg, chen-2022-corder, zhou-2024-gograph, balaji-2018-reordering]
cited_by: []
---
**Problem and contract.** A benchmark framework on GAPBS that builds a vertex permutation
from three explicit stages, `<P,B,L>`: a partitioner P (GVE-Leiden, Rabbit), a block order B
(identity, size-descending, super-graph order) and a local order L inside each block (BFS,
RCM, local Gorder). Final id: `pi(v) = block_offset(B(P(v))) + L[P(v)](v)` (README,
"Layout model"). Kernel answers do not change; the tool records a mapping fingerprint and
answer fingerprints (wiki/Reproducible-Experiments.md).

**How it works.** 17 order ids (wiki/Reordering-Algorithms.md, quick reference): ORIGINAL,
RANDOM (SplitMix64 Fisher–Yates, seed 0, "thread-independent"), degree SORT, HUBSORT,
HUBCLUSTER, DBG, two compact DBG variants, Rabbit (native CSR port and the original Boost
code), Gorder (CSR sliding window, w = 5, serial; a relaxed parallel "9:fast" variant),
Corder, RCM variants, the composable GraphBrewOrder (`-o 12`), MAP (load a permutation),
AdaptiveOrder (a policy dispatcher), LeidenOrder (GVE-Leiden plus a layout policy) and a
GoGraph core (`-o 16`, "diagnostic", its Rabbit clustering stage omitted). Orders can be
chained (`-o 12:leiden -o 16`). Break-even formula used by its analysis scripts:
`break-even reuse = T_m / (T_b − T_r)` (wiki/Benchmark-Suite.md, Amortization).

**Results, with their conditions.** No result tables in the repository read; results go to
`results/data/benchmarks.json`, which is not in the clone. The docs state that "no
graph-domain label determines the winner" and list why reordering can hurt: input order
already structured; too few kernel runs to amortise; layout does not match the access
pattern; ids change the executed work (wiki/FAQ.md). They state that standalone Rabbit
mappings are "schedule-sensitive" (wiki/Reordering-Algorithms.md, §Community-based) and
that the Rabbit CSR and Boost versions "can reverse order by graph".

**Limits.** No paper, so no peer-reviewed numbers. Large (27.9 K lines of reorder headers
alone). Its Leiden is GVE-Leiden (OpenMP, asynchronous), whose output depends on the
schedule; the docs pin fingerprints rather than claim determinism. It measures kernels
(cache and time), not compressed size.

**Takeaways for Everygraph.**
- The `<P,B,L>` model names exactly the design space m1-09 explored by hand: P = Leiden
  level-0 or the whole hierarchy, B = DFS of the dendrogram, L = id, degree or BFS (`flat`,
  `hier`, `hier-deg`, `hier-bfs`; `lab/m1-09-hierarchy-order/results/README.md`). m1-09
  found L changes size by ≤ 0.4% on lj and orkut and makes twitter-sym up to 1.5% worse, so
  "order by id inside a community" stays. GraphBrew adds L = local Gorder and L = RCM, which
  m1-09 did not try. Cheapest test: one `hier-rcm` arm in m1-09 (RCM per leaf community,
  deterministic start = smallest id), log-gap cost first (correlation 0.998 with our bits).
- The documentation's reporting rules match CLAUDE.md § 3: run ORIGINAL first, report
  mapping time and kernel time apart before amortised totals, use one pre-generated
  permutation for all kernels. m2-24's acceptance already does this; no change.
- Use as a lab reference harness only: BSD-3 allows reuse, but it is C++/OpenMP, which the
  core forbids. Read, do not link.

**Safe claims and do-not-claim.** Safe: GraphBrew composes partition, block order and local
order into one permutation and ships 17 order ids including Rabbit, Gorder, DBG, Corder,
RCM and a partial GoGraph (wiki/Reordering-Algorithms.md); its docs call standalone Rabbit
mappings schedule-sensitive. Do not claim: any speed-up number from GraphBrew (none read);
that its GoGraph is a faithful reimplementation (the docs say it is not); determinism of its
Leiden-based orders.

**Citation leads.** GVE-Leiden (Sahu 2023; not the local
`2023-sahu-gvel.pdf`, which is GVEL, the edge-list loader) for the partition stage;
"Practically Tackling Memory Bottlenecks of Graph-Processing Workloads" (IPDPS 2024, a
2023–2026 citer of Rabbit and Gorder; not read); HisOrder and FrontOrder as L candidates.

**Decision proposed.** monitor: a reference harness; at most one `hier-rcm` arm in m1-09.
