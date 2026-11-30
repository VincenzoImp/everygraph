---
id: psaroudakis-2018-smartarrays
title: "Analytics with smart arrays: adaptive and efficient language-independent data"
authors: Iraklis Psaroudakis, Stefan Kaestle, Matthias Grimmer, Daniel Goodman, Jean-Pierre Lozi, Tim Harris
year: 2018
venue: EuroSys 2018, article 17
doi: 10.1145/3190508.3190514
record: crossref:10.1145/3190508.3190514
fulltext: https://timharris.uk/papers/2018-eurosys.pdf (co-author copy)
local: /home/tux/graphlab/papers/r8-scale/2018-psaroudakis-smartarrays.pdf sha256:4da5ed607117ebbb13c5e32657658285652e7529e349355c665791ee47b3a93c
read: full
read_parts: [abstract, §1–8, Tables 1–2, Figs. 1–13, Functions 1–3; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: [kaestle-2015-shoal]
cited_by: []
---
**Problem and contract.** One array abstraction whose physical form (NUMA placement, bit
compression) adapts to the workload and machine, used from C++ and Java (PGX graph
analytics).

**How it works.** A smart array has a placement — single socket, interleaved, or
**replicated** (one copy per socket, reads go to the local copy) — and an optional bit
compression of its elements. Accessors hide the form, so algorithm code does not change
(§2–3).

**Results, with their conditions.** Fig. 1: replicating PGX's PageRank arrays on a
2-socket, 8-cores-per-socket Xeon improved performance and memory-bandwidth use by more
than 2×; the original was limited by the interconnect. Up to 4× overall on the
workloads tested (abstract).
- *The gain depends on the interconnect* (§5, Table 1, Figs. 10–12). Two Oracle X5-2
  machines: 2 × 8-core Xeon with one QPI link, and 2 × 18-core Xeon with three. PageRank
  on Twitter (42 M vertices, 1.5 B edges, 15 iterations): replication up to 2× on the
  one-link machine, "marginally better" on the three-link machine. On the three-link
  machine interleave beats single-socket placement; on the one-link machine it loses.
- Bit compression of the edge arrays raised CPU load and usually slowed PageRank; it
  helps scans that are bandwidth bound with spare cores (aggregation: up to 4× against
  the OS default, about 2× against other placements).
- Times exclude initialization; Linux AutoNUMA was disabled (§5).
- *Choosing the form from a model.* From one profiled run (interleaved, uncompressed)
  plus a machine description, a bandwidth/compute model picked the right placement in
  62 of 64 cases and the right compression choice in 86 of 96; on average within 0.2% of
  the best and 11.7% (abstract) better than the best static choice (§6).

**Limits.** Replication multiplies memory by the socket count and suits read-mostly
arrays. The 2× is for a weak interconnect (one QPI link); with three links the gain was
marginal. Current 2-socket servers have several links per socket, so expect the smaller
gain until E5 measures it. Initialization cost not counted. Two machines only.

**Takeaways for Everygraph.**
1. *This is the per-node array abstraction the audit asks us to decide before 0.1*
   (engine.txt: "one per-node array type for kernels … segmented under the hood"). Add
   placement as a property of that type: default, interleaved, replicated-read-only.
   Kernels keep one code path. Where: #169 (the type change), m9-13 (placements). Cost: the
   abstraction now; the placements later. Licence: idea only.
2. *Replicate the pull source vector.* In pull PageRank the contribution vector is read
   randomly and rewritten once per iteration; one copy per socket costs n·w per socket per
   iteration of writes and makes all random reads local. Test on a 2-socket server: PageRank
   with the source vector interleaved vs replicated.

**Safe claims and do-not-claim.** Safe: "replicated arrays doubled PGX PageRank speed on a
2-socket Xeon with one QPI link, and were only marginally better with three links
(Psaroudakis et al. 2018, §5.2, Fig. 12)". Do not claim a 2× gain for current servers, or
any gain on a single-socket desktop.

**Citation leads.** Shoal (kaestle-2015-shoal); Carrefour; PGX papers; Smart data
structures (Eastep et al.).

**Decision proposed.** adopt (placement as a property of the per-node array type);
experiment (replication) inside m9-13, expected small on servers with strong interconnects. The model-based choice of §6 is the shape for the planner's placement choice: profile one run, then choose.
