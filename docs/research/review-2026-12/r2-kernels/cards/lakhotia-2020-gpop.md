---
id: lakhotia-2020-gpop
title: "GPOP: A Scalable Cache- and Memory-efficient Framework for Graph Processing over Parts"
authors: Kartik Lakhotia, Rajgopal Kannan, Sourav Pati, Viktor Prasanna
year: 2020
venue: ACM Transactions on Parallel Computing 7(1), 2020 (read as arXiv v3; a short version is PPoPP'19, DOI 10.1145/3293883.3299108)
doi: 10.1145/3380942
arxiv: 1806.08092v3 (2019-11-19)
fulltext: https://arxiv.org/abs/1806.08092v3
local: /home/tux/graphlab/papers/kernels/2018-lakhotia-gpop.pdf sha256:394b92e82d271097270efc642211c36d2c2a842eaada08aaf05ae844b550ddbe
code: https://github.com/souravpati/gpop @ 3feaee73f7c8c53fba01b5781d34e9790275605a (MIT)
read: full
read_parts: [arXiv v3 §1–8, Alg. 1–7, Tables 1–4, Figs. 1–7; code include/pcp.h, include/partition.h, include/gas.h (scatterPC, gatherPC, gatherDense, gather, densityCheck), include/graph.h (read_csr, types), pr/pr.cpp, pr/makefile]
retrieved: 2026-11-30
record: crossref:10.1145/3380942 (openalex:W3011374900)
cites: [lakhotia-2018-pcpm, beamer-2017-propagation, shun-2013-ligra, nguyen-2013-galois]
cited_by: []
area: r2-kernels
---
**Problem and contract.** A shared-memory framework for iterative graph algorithms
(PageRank, BFS with parents, Bellman-Ford SSSP, label-propagation connected components,
parallel Nibble). The goal is cache efficiency and sequential DRAM access without
reordering the graph. PageRank in the evaluation: f32 values, u32 ids (pr.cpp:20–63,
graph.h:20–30), 10 iterations, no convergence test. The PageRank formula in the code is
the unnormalized form `0.15 + 0.85·Σ` with no dangling-mass handling (pr.cpp:20, 43, 59).
It is not our S1 formula.

**How it works.**
- Vertices are cut by index into k equal parts ("partitions"). The partition width is a
  power of two, at most 256 KB of f32 values (65,536 nodes), and at least 4·threads parts
  (pcp.h:27, 109–117). No reordering and no graph partitioner (§3.1.1).
- Each iteration has a Scatter and a Gather phase. A thread owns one partition at a time,
  so neither phase uses atomics or locks (§3, Alg. 2).
- Messages go into bins, one bin per (source partition p, destination partition q).
- Two scatter modes, chosen per partition and per iteration by a cost model (§3.2,
  Eq. 1; code `densityCheck`, gas.h:164–168, constants 28, 10.5, 2.67, 4):
  - source-centric (SC): only active vertices write (value, destination id) pairs, the
    propagation-blocking form;
  - partition-centric (PC): every vertex of p writes one value per neighbouring partition
    q, in q order. The destination ids are written once in preprocessing and reused.
- The PC layout is the "PNG" (partition-node bipartite graph): for each (p, q), the list
  of sources in p that have at least one out-neighbour in q (partition.h:87–166). One
  value is written per PNG entry, not per edge. The paper calls the ratio
  edges/PNG entries the aggregation factor.
- Gather for partition q reads bin[0][q], bin[1][q], … in order. The destination id
  stream carries a flag bit (the MSB) that advances the value pointer at each new source
  (gas.h:322–345, partition.h:168–202). The values of q stay in L2.
- PageRank is compiled with `DENSE`: always PC mode, gather over all bins in index order
  (gas.h:384–425).
- A 2-level active list (partitions, then bins) keeps sparse iterations proportional to
  active edges (§3.1.3). An interleaved scatter-gather mode (ISG) gives asynchronous
  propagation for SSSP and CC (§3.3); it is off for PageRank and BFS.

**Order of summation (checked in code).** In DENSE mode, gather for partition q visits
the bins in ascending source-partition order (gas.h:392–394, `i = ptr`), and inside a bin
the entries are in ascending source order (writeDestIds iterates sources ascending,
partition.h:182–199). One thread owns q. So every destination receives its contributions
in ascending source id, whatever the thread count. **GPOP's PageRank is deterministic in
summation order.** It sums with one accumulator, not our 4 lanes.

**Memory (computed from the code, not measured).** Per edge, beside the CSR (4 B/edge u32
targets, u32 offsets unless `HUGE_EDGE`):
- `indUpdateBins` f32, `indDestIdBins` u32 and `sparseDestIdBins` u32 are each sized by
  the number of edges from p to q (pcp.h:181–199): 12 B/edge. The update bins are
  over-allocated: PC mode writes only one value per PNG entry. The sparse bins are not
  used by DENSE PageRank but are still allocated.
- The PNG: 4 B per entry, plus k × (k + 1) offsets.
- k² matrices of counters, pointers and flags (about 45 B per pair, an estimate).
For SNAP com-Friendster on this machine at 16 threads (k = 1,002 parts of 65,536 nodes;
PNG = 2,674,014,446 entries, our count, `counts/png-count.md`): CSR 14.7 GB + bins
43.3 GB + PNG 10.7 GB + matrices about 0.05 GB + per-node arrays about 1 GB ≈ **70 GB**
(arithmetic). That is more than this machine's 61 GB. So GPOP as written cannot run SNAP
Friendster here. The owner's earlier "57.8 GB" was a rough figure; this is the
arithmetic from the allocation sites. A lean form (update bins sized by the PNG, no sparse
bins, CSR freed after preprocessing) needs PNG ids 10.7 GB + values 10.7 GB + destination
ids 14.4 GB ≈ 36 GB (arithmetic).

**Results, with their conditions.**
- Machine M1: 2 × 18-core Xeon E5-2695 v4 (Broadwell), 36 threads, 256 KB L2 per core,
  45 MB L3 per socket, 1 TB DDR4, STREAM copy 55.1 GB/s (Table 1). M2: 2 × 8-core
  E5-2650 v2, 16 threads, 128 GB, 43.7 GB/s. The text says results use 36 threads on M1
  and 16 on M2 "unless stated", and does not say which machine Table 3 used. The Table 4
  caption names M2 for one missing Ligra row, so the L2-miss counts are at least partly
  from M2. **The machine of Table 3 is not certain.**
- Table 3, PageRank, 10 iterations, seconds: friend (68.35 M vertices, 2,568.14 M edges,
  Table 2: not the SNAP com-Friendster of 65.6 M / 3.61 B adjacencies) GPOP 8.05, Galois
  residual 28.7, Galois topological 33, Ligra 155; twitter (61.58 M / 1,468 M) GPOP 4.33,
  Galois 7.4, GraphMat 10.1, Ligra 29.9; sd1 (94.95 M / 1,937 M) GPOP 7.17.
  8.05 s / 10 iterations / 2,568 M edges = 3.19 G edges/s (arithmetic).
- Table 3 other kernels: GPOP is slower than Ligra on BFS for most graphs (no direction
  optimization), and uses Bellman-Ford and label-propagation CC. Its SSSP and CC wins are
  over weak Ligra variants; Galois delta-stepping wins on high-diameter uk.
- Table 4: L2 misses for PageRank on friend: GPOP 7.71 B, Galois 42.16 B, Ligra 35.18 B.
- Fig. 6: dual-mode communication gives 2–3× on PageRank and CC over source-centric only.
- §6.2.2: PageRank scales to 11.6× at 36 threads and "nearly saturates the bandwidth with
  about 20 threads".
- Third-party number (zhi-2024-corograph, Table 5): GPOP PageRank on Friendster with
  3,612 M edges (the SNAP edges, 125 M sparse ids) took 8.61 s at 16 threads and 7.66 s
  at 32 on a 2-socket Xeon Gold 6230R; the iteration count is inferred as 10, not stated.
- Not compared: GAP, GBBS, GraphIt, propagation blocking, PCPM. Preprocessing (PNG and
  bin construction) is outside the timer (pr.cpp:104–113 times only the iterations).
- Graph variant: friend in GPOP is not SNAP com-Friendster; it has 2.57 B directed edges
  (a directed crawl), so its time cannot be set against ours on 3.61 B adjacencies
  without saying so.

**Limits.**
- Theirs: speed bound by DRAM bandwidth for sequential access; partitions sized to L2.
- Ours:
  - memory of about 12–20 B per edge on top of the CSR (above); no budget, no chunking;
  - u32 everywhere; the PNG and bins are not compressed;
  - not a semi-external design: bins and the PNG live in RAM;
  - the PageRank formula is not S1, so a like-for-like run needs a patch;
  - preprocessing is not timed;
  - single accumulator per destination, not our 4-lane order.
- The gain depends on the aggregation factor. On SNAP Friendster in its input order the
  factor is poor: PNG/entries = 0.74 at 65,536-node parts and 0.50 at 262,144-node parts
  (our count). The twitter crawl in PCPM's Table 6 has 0.49 at 65,536 nodes.

**Takeaways for Everygraph.**
1. *A partition-centric PageRank is a physical strategy under our existing contract.*
   GPOP's gather adds contributions in ascending source order. Our pull adds them in
   ascending source order into 4 lanes chosen by list position (`pagerank.rs` `pull`:
   lane = position mod 4 for full quads, the tail into lane 0, then `(s0+s1)+(s2+s3)`).
   If the derived destination layout stores each entry's lane (2 bits, known at build
   time from the in-list position), gather can reproduce our bits exactly.
   - Where: #22 (m1-08), #47; a second strategy for `pagerank` beside pull.
   - Conditions: state ≫ L3 (Friendster-class); no gain where the state fits L3 (orkut,
     lj: our pull is level with GAP there).
   - Cost: a derived artifact (PNG source lists + destination local ids with lane bits)
     of roughly the size of a compressed CSR, built once; per-iteration value bins of
     4 B (f32) or 8 B (f64) per PNG entry, which can be cut into fixed source chunks to
     fit a budget without changing the order; 4 lanes per destination in cache (16 B per
     node for f32), which halves the partition width against GPOP's 4 B per node.
   - Risk: medium code; the artifact must be invalidated with the graph.
   - Licence: MIT; ideas only, no code copied.
   - Alternatives: propagation blocking (beamer-2017-propagation), CSR segmenting
     (zhang-2018-graphit), plain pull.
   - Cheapest falsifiable test: a lab prototype on SNAP Friendster at 16 threads,
     interleaved A/B against the product pull, f32 and f64, 10 iterations; partition
     widths 2^16 and 2^18; metric s/iteration and bit identity with the pull. Abandon if
     it is not at least 1.3× faster at the better width.
2. *The same layout is the m9-07 grid.* The PNG plus the destination lists are the
   adjacency cut into (source part, destination part) blocks. Read sequentially, with
   per-part state in cache, it is the fully external PageRank of the m9-07 design note.
   One artifact could serve both #22 (in RAM) and m9-07 (out of core). This is an
   inference; it needs its own design note.
3. *The cost model per partition is reusable.* GPOP's choice of SC or PC mode per part
   and per iteration from counted bytes (Eq. 1) is a model for a push/pull or
   sparse/dense choice for unique-answer kernels (BFS, WCC, SSSP). It never changes a
   result there.
4. *Do not copy the framework.* Its BFS, SSSP and CC algorithms are weaker than ours
   (Bellman-Ford, label propagation, no direction optimization). Only the PageRank
   layout matters.

**Safe claims and do-not-claim.**
- Safe: "GPOP's partition-centric PageRank sums each destination in ascending source
  order (code, gas.h:384–425), so it is deterministic in order."
- Safe: "GPOP reports 8.05 s for 10 f32 PageRank iterations on a 68.35 M-vertex,
  2.57 B-edge Friendster crawl, 3.6× faster than Galois there (Table 3)."
- Do not claim: "GPOP runs Friendster PageRank in 8 s" without the variant, the
  machine uncertainty and the f32/unnormalized formula; nor any ratio against our
  3.47 s/iteration (different graph variant, machine and precision).
- Do not claim: "GPOP needs 57.8 GB": the code's allocation sites give about 70 GB for
  SNAP Friendster at 16 threads (arithmetic), and a lean form about 36 GB.

**Citation leads.** PCPM (lakhotia-2018-pcpm); Azad & Buluç SpMSpV (IPDPS'17, ref. [3]);
Buono et al. SpMV for analytics (ICS'16, ref. [12]); PartitionedVC (out of core, ref.
[32]); Gluon (ref. [15], id memoization); later work by Lakhotia et al. (ReGraph? and
"Parallel Edge-Partitioned" PageRank follow-ups); citers of GPOP 2020–2026 (48 per
OpenAlex): to chase when the API budget returns.

**Decision proposed.** experiment. GPOP's PageRank layout is deterministic and the one
technique with a plausible 2–3× on Friendster-class graphs here (PCPM's 4.1× over its
pull on twitter; our pull moves about one cache line per entry). The memory cost and the
poor aggregation on SNAP Friendster are unknown in effect and must be measured.
