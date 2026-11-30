---
id: pandey-2021-terrace
title: "Terrace: A Hierarchical Graph Container for Skewed Dynamic Graphs"
authors: Prashant Pandey, Brian Wheatman, Helen Xu, Aydin Buluç
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3457313
record: crossref:10.1145/3448016.3457313
fulltext: https://users.cs.utah.edu/~pandey/courses/cs6968/spring23/papers/terrace.pdf (course mirror of the authors' paper)
local: /home/tux/graphlab/papers/dynamic/2021-pandey-terrace.pdf sha256:c2a16d3f263a098627fa6e36fac99fc6e55cbad4e5b17322ebb76722efb372b0
code: https://github.com/PASSIONLab/terrace [BSD-3-Clause, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §2 design (inline, shared PMA, per-vertex B-trees by degree), §3 PMA and B-tree background]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen]
cited_by: [tench-2022-graphzeppelin, qi-2024-lsgraph]
---
**Problem and contract.** An in-memory container for streaming graphs whose degree
distribution is skewed; batch updates and analytics on the updated graph.

**How it works.** Three levels by degree: a few neighbours inline in the vertex
record; a shared packed memory array (PMA, an array with gaps) for medium degrees;
a per-vertex B-tree for high degrees (§2). Vertices move between levels as they grow.

**Results, with their conditions.** Faster batch inserts than Aspen for batches up to
1 M; analytics 1.7–2.6× faster than Aspen and 0.5–1.3× as fast as Ligra (abstract).

**Limits.** In memory; uncompressed; Ligra is up to 2× faster on some kernels.

**Takeaways for Everygraph.** Degree-adaptive containers help when updates are small and
frequent. Everygraph appends large batches into immutable runs, so the read path stays a
static compressed array; Terrace's own numbers (0.5–1.3× of Ligra) show the cost of
mutability even in the best design. No change.

**Safe claims and do-not-claim.** Safe: "Terrace's analytics ran at 0.5–1.3× of Ligra's
speed (SIGMOD 2021)." Do not claim it matches static systems.

**Citation leads.** BYO (2024, same group); CPMA; PCSR; PPMA.

**Decision proposed.** reject as a store.
