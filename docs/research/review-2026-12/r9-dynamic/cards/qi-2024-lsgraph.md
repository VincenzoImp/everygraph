---
id: qi-2024-lsgraph
title: "LSGraph: A Locality-centric High-performance Streaming Graph Engine"
authors: Hao Qi, Yiyang Wu, Ligang He, Yu Zhang, Kang Luo, Minzhi Cai, Hai Jin, Zhan Zhang, Jin Zhao
year: 2024
venue: EuroSys 2024
doi: 10.1145/3627703.3650076
record: crossref:10.1145/3627703.3650076
fulltext: https://theqihao.github.io/files/LSGraph.pdf (author page)
local: /home/tux/graphlab/papers/dynamic/2024-qi-lsgraph.pdf sha256:61c114984a6826420f7ba1c6ed94e0c089efb28445b44f54d5de9dcbf8777fb9
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §3 representation (gapped arrays, redundant indexed array RIA), §6 summary of results]
retrieved: 2026-11-30
area: r9-dynamic
cites: [pandey-2021-terrace, dhulipala-2019-aspen, dhulipala-2022-pactrees]
cited_by: []
---
**Problem and contract.** An in-memory streaming graph engine with ordered neighbours,
fast updates and good locality for analytics.

**How it works.** Per-vertex ordered gapped arrays with a hierarchical index; a
"redundant indexed array" (RIA, learned-index style) locates insert positions; updates
bound how far data moves (§3).

**Results, with their conditions.** Against Terrace, Aspen and PaC-tree: update speedups
2.98–81.08×, 1.46–12.56×, 1.26–10.31×; analytics speedups 1.02–4.28×, 1.58–3.55×,
1.20–2.72× (abstract, §6).

**Limits.** No comparison with a static CSR or compressed format in the parts read;
in memory.

**Takeaways for Everygraph.** Faster dynamic containers keep appearing, but they compare
against each other, not against a static compressed baseline. Nothing here changes the
choice of immutable runs. Monitor only.

**Safe claims and do-not-claim.** Safe: "LSGraph reports 1.20–2.72× faster analytics than
PaC-trees (EuroSys 2024)." Do not infer its distance from static CSR.

**Citation leads.** RadixGraph; DCSR; Bubble.

**Decision proposed.** reject as a store; monitor.
