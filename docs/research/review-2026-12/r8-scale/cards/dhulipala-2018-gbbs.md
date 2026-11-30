---
id: dhulipala-2018-gbbs
title: "Theoretically efficient parallel graph algorithms can be fast and scalable"
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018
venue: SPAA 2018; journal version ACM TOPC 8(1), 2021 (read as arXiv 1805.05208v4)
doi: 10.1145/3210377.3210414
arxiv: 1805.05208
record: arXiv:1805.05208
fulltext: https://arxiv.org/abs/1805.05208v4
local: /home/tux/graphlab/papers/kernels/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlg/gbbs (clone at /home/tux/graphlab/scratch/competitors/gbbs)
read: partial
read_parts: [abstract, §1 (Table 1, Hyperlink2012 results), §5 experimental setup, compression paragraph of §1, graph table; kernels themselves are r2-kernels' scope]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [gill-2020-optane, dhulipala-2020-sage]
---
**Problem and contract.** Whether work-efficient, low-depth parallel algorithms process
the largest public graph (Hyperlink2012, 3.56 B nodes, 225.8 B symmetrized edges) on one
shared-memory machine. This card covers only the scale evidence; r2-kernels covers the
algorithms.

**How it works (scale parts).** Ligra+ parallel-byte compression extended so that map,
filter, pack and intersection work on compressed lists. The symmetrized Hyperlink2012
graph takes 330 GB compressed, "less than 1.5 bytes per edge", against over 900 GB
uncompressed edges (§1). Cilk Plus work stealing. `numactl -i all` interleaves every
allocation across the 4 sockets (§5).

**Results, with their conditions.** 72-core Dell R930, 4 × 18-core Xeon E7-8867 v4, 144
hyper-threads, 1 TB RAM (§5). Table 1, symmetrized Hyperlink2012, seconds on 72 cores
with hyper-threading: BFS 8.44, connectivity 25.0, spanning forest 35.8, SCC (directed)
185, PageRank iteration 13.1, triangle counting 1,168; self-relative speedups 43–74.
Connectivity in 25 s against 341 s on a 1,000-node cluster (Stergiou et al.).

**Limits.** One machine, warm graph in RAM; the 1 TB machine is far from our 61 GB host.
Not deterministic in general (randomized algorithms). Compression ratio is for one graph.

**Takeaways for Everygraph.**
1. *The in-RAM regime at web scale needs ~1.5 B/edge and interleaved memory on 4 sockets.*
   Our codec's bits per edge on web graphs is not measured (DESIGN D4 says "not validated:
   web graphs"). At 1.5 B/edge WDC page graph's 128.7 B directed arcs plus 128.7 B in-arcs
   would be ~386 GB (arithmetic, assumes our codec matches Ligra+ bytes). Where: m9-13,
   m9-14 feasibility. Test: encode the WDC host graph (2.0 B arcs) and uk-2007 with our
   codec and report bits per edge.
2. *Interleave-all is the simple baseline that GBBS used to scale to 72 cores.* Any
   NUMA-aware scheme must beat it in an A/B.
3. The sota-review "never compare" list stays: our times are not comparable with these.

**Safe claims and do-not-claim.** Safe: "GBBS ran one PageRank iteration on the
symmetrized Hyperlink2012 graph in 13.1 s on a 72-core, 1 TB machine (Table 1)". Do not
claim we would match this on any machine.

**Citation leads.** Ligra+ (r5-storage), Julienne, Sage (dhulipala-2020-sage),
ParlayLib, Stergiou et al. (Hyperlink connectivity), Slota et al. (supercomputer
k-core).

**Decision proposed.** adopt (as the reference for single-machine scale; nothing to build).
