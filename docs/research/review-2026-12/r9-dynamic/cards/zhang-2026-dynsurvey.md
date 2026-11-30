---
id: zhang-2026-dynsurvey
title: "A Comprehensive Survey on Dynamic Graph Processing: Storage and Analytics"
authors: Yuan Zhang, Huawei Cao, Yue Shen, Sibo Li, Yang Feng, Chunxiang Wang, Xuejun An, Xiaochun Ye
year: 2026
venue: IEEE TKDE 38(5):2488–2507, May 2026
doi: 10.1109/TKDE.2026.3667713
record: crossref:10.1109/tkde.2026.3667713
fulltext: owner download 2026-11-30 (IEEE Xplore, institutional access)
local: /home/tux/graphlab/papers/r9-dynamic/2026-zhang-dynsurvey-tkde.pdf sha256:3f49f8ea05e1efcf1ca29f3b5fea71341bce95cda54b892ca14504e6639b2908
code: https://github.com/yzhang610/DynGraphSurvey (reading list; not read)
read: full
read_parts: [§I–§VII, Tables I–III, Figs. 1–7; § IV-B (graph databases) read for the names it lists only]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, deleo-2021-teseo, yu-2024-lsmgraph, huang-2025-bach, kumar-2019-graphone, zhu-2020-livegraph, feng-2021-risgraph, fuchs-2022-sortledton, shi-2024-spruce, dhulipala-2019-aspen, dhulipala-2022-pactrees, iyer-2021-tegra, pandey-2021-terrace, qi-2024-lsgraph, deng-2025-bubble, wheatman-2023-cpma, liu-2023-mbfgraph, vora-2017-kickstarter, mariappan-2019-graphbolt, mariappan-2021-dzig, afarin-2023-commongraph, yu-2023-layph, gong-2021-ingress, chen-2024-mergegraph, besta-2023-streamingsurvey, su-2025-revisiting, wheatman-2024-byo]
cited_by: []
---
**Problem and contract.** A taxonomy of dynamic graph *storage* (CPU: CSR-like, AL-like,
other; GPU; graph databases) and dynamic graph *analytics* (CPU and GPU incremental
systems, streaming partitioners), plus design principles and open problems (§I, Fig. 2).
It is a catalogue: no measurements of its own.

**How it works.** §II defines evolving graphs (snapshots) and streaming graphs
(operation tuples with +, −, ∗). §III lists principles (space, locality, indexing,
consistency; latency, parallelism, scalability). §IV-A describes about 40 stores in one
paragraph each (Fig. 6 and Table III); §V-A about 25 incremental systems (Fig. 7); §V-B
three streaming partitioners (2PS-L, CUTTANA, SP5). §VI-A discusses how storage and
analytics constrain each other.

**Results, with their conditions.** None measured. Its summary claims (§IV-C, §V-D):
CSR-like stores favour reads, AL-like stores favour updates at a memory cost; GPU
dynamic storage is little explored; incremental analytics is "dominated by CPU-based
systems built on shared memory". §II-A.5 records the usual evaluation method: load 50–80%
of a static graph, then stream the rest in batches; benchmarks named are GBBS, BYO, the
GFE driver and LDBC.

**Limits.** Descriptive; no head-to-head numbers, no failures or negative results, and
no word on determinism, result keys or reproducibility. Several system descriptions are
one or two sentences from the abstracts. The § VI-A point that "logical graph views or
execution planners" can decouple storage from analytics is stated, not shown.

**Takeaways for Everygraph.**
- *Coverage check (the reason it was on missing.md).* Every store and incremental system
  it names already has a card or a queue row here, except Wind-Bell Index, GraphTau,
  QRelevant, Grapin and the GPU stores GPMA/LPMA. None of these bears on a format,
  result-key or capability-sheet decision (GPU-only, or single-edge index structures
  of the class `su-2025-revisiting` already covers). Where: synthesis § 1 and § 11.
  Cost: none. Test: none needed.
- *No new technique.* The survey's own open problems (heterogeneous hardware,
  concurrency, dynamic pattern matching, DGNNs) are outside Everygraph's scope.

**Safe claims and do-not-claim.** Safe: "a 2026 survey of dynamic graph storage and
analytics groups stores into CSR-like, adjacency-list-like and tree/hybrid classes and
reports no measurement of its own." Do not cite it for any speed or memory number.

**Citation leads.** Wind-Bell Index [93]; GraphTau [137]; QRelevant [141]; Grapin [149];
IncBoost [28] and ACGraph [140] (already queued); LSM-Community [80] (queued).

**Decision proposed.** monitor. It closes the coverage check; it changes no rule.
