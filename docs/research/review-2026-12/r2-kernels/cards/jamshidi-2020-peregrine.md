---
id: jamshidi-2020-peregrine
title: Peregrine: A Pattern-Aware Graph Mining System
authors: Kasra Jamshidi, Rakesh Mahadasa, Keval Vora
year: 2020
venue: EuroSys 2020
doi: 10.1145/3342195.3387548
arxiv: 2004.02369
record: crossref:10.1145/3342195.3387548
local: /home/tux/graphlab/papers/r2-kernels/2020-jamshidi-peregrine.pdf sha256:fa45bdbc4a2ca802c2bb48736248b32dfb15abe08cd149548921f2186418e62b
code: https://github.com/pdclab/peregrine @ 0f68f0574280af165951ccda091a33dc6fad1333 (GPL-3.0)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 1, 4–13; core/DataGraph.cc:20–104, core/Peregrine.hh:60–200] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2015-triangles]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Pattern-aware DFS mining with symmetry breaking, vertex-cover core matching, completion by intersection or difference; graph in RAM.

**Results, with their conditions.** 8 cores: triangles orkut 13.75 s, Friendster 296.99 s. Sandslash Table 5 (56 threads): Peregrine orkut 7.3 s vs GAP 2.7 s.

**Limits.** A u32 adjacency cursor (DataGraph.cc:96) breaks above about 4.29 G entries (reading); early-stop results schedule-dependent.

**Takeaways for Everygraph.** Not a triangle baseline; pattern mining out of scope; GPL-3.0, ideas only.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
