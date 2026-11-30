---
id: wheatman-2023-cpma
title: "CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers"
authors: Brian Wheatman, Randal Burns, Aydın Buluç, Helen Xu
year: 2024
venue: PPoPP 2024 (arXiv 2305.05055v3)
arxiv: 2305.05055
doi: 10.1145/3627535.3638492
record: crossref:10.1145/3627535.3638492; arxiv:2305.05055
fulltext: https://arxiv.org/pdf/2305.05055
local: /home/tux/graphlab/papers/r9-dynamic/2023-wheatman-cpma.pdf sha256:273f37b7ead06ea081bd22a3a6d80dcd40716eacf9adbdd8f4563499a44c5990
code: F-Graph (not cloned)
read: partial
read_parts: [abstract, §1 incl. F-Graph summary, PMA background]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2022-pactrees, dhulipala-2019-aspen]
cited_by: [wheatman-2024-byo]
---
**Problem and contract.** A compressed, dynamic, ordered set with batch-parallel updates
and fast scans, without pointers.

**How it works.** A packed memory array (array with gaps) whose segments are
difference-compressed, with batch-parallel insertion that rebalances by regions; F-Graph
is a dynamic graph system built on it (§1).

**Results, with their conditions.** 3× faster batch inserts and 4× faster range queries
than compressed PaC-trees on average; F-Graph 1.2× faster on graph algorithms and 2×
faster on batch inserts than compressed PaC-trees, and 1.3× / 2× against Aspen (abstract).

**Limits.** In memory.

**Takeaways for Everygraph.** The best compressed in-memory dynamic graphs are now within
a small factor of static ones, at about the bits of PaC-trees. If Everygraph ever needs
in-place growth inside one run (it does not today), a compressed PMA is the reference.
Not a decision now.

**Safe claims and do-not-claim.** Safe: "F-Graph (CPMA) is 1.2× faster than compressed
PaC-trees on graph algorithms (PPoPP 2024)." Do not compare its space with Everygraph's
without a common graph.

**Citation leads.** BYO; PCSR/PPCSR (Wheatman & Xu); VCSR.

**Decision proposed.** monitor.
