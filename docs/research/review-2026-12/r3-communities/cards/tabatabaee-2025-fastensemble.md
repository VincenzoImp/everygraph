---
id: tabatabaee-2025-fastensemble
title: FastEnsemble: scalable ensemble clustering on large networks
authors: Yasamin Tabatabaee, Eleanor Wedell, Minhyuk Park, Tandy Warnow
year: 2025
venue: PLOS Complex Systems
doi: 10.1371/journal.pcsy.0000069
arxiv: 2409.02077
record: openalex W4414721365 (arXiv 2409.02077 (v2, 2025-02-23))
fulltext: https://arxiv.org/pdf/2409.02077
local: /home/tux/graphlab/papers/r3-communities/2025-tabatabaee-fastensemble.pdf sha256:62e8b5a58c991965164ba97a1028a01c588a65af63eca519d053b4de76d687c3
code: not read
read: partial
read_parts: [abstract, author summary, Algorithm section, Experiment 1 (threshold), runtime passages on the large networks]
retrieved: 2026-11-30
cites: [lancichinetti-2012-consensus, park-2024-wellconnected, traag-2019-leiden]
cited_by: []
area: r3-communities
---
**Problem and contract.** Consensus clustering that scales to millions of nodes.

**How it works.** np partitions (default 10) of the same graph; each edge is weighted by
the share of partitions that keep its endpoints together; edges below t (default 0.8) are
removed; the result is clustered once more.

**Results, with their conditions.** More accurate than ECG and FastConsensus in many LFR
conditions; works with modularity and CPM; mitigates the resolution limit. Runtime: on
networks of 35 K–3.8 M nodes, 7–28 hours (their single-thread setting, 48 h limit). The
paper states O(n²) runtime.

**Limits.** Slow implementation; edge-support threshold tuned on LFR.

**Takeaways for Everygraph.** The edge-support weight is cheap to compute in our engine
(one scan per run with the partitions in RAM): 10 runs of deterministic Leiden with
different seeds give, per edge and per region, a stability measure for the map and the
quality protocol. Cost: about 10× one Leiden. Where: m4-05 (stability metric), a later
"uncertainty layer" in the map. Test: on lj, compare per-region mean edge support with
the region's seed-ARI.

**Safe claims and do-not-claim.** Safe: "edge co-classification across 10 runs, thresholded,
improves accuracy on LFR (FastEnsemble)". Do not quote its speed as ours.

**Citation leads.** ECG (Poulin and Théberge 2019); FastConsensus (Tandon et al. 2019).

**Decision proposed.** experiment (stability layer, offline first).
