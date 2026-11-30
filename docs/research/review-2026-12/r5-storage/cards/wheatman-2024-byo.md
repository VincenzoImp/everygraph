---
id: wheatman-2024-byo
title: "BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers"
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9), 2307–2320
doi: 10.14778/3665844.3665859
record: crossref:10.14778/3665844.3665859
fulltext: https://www.vldb.org/pvldb/vol17/p2307-wheatman.pdf (publisher open copy; CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/storage/2024-wheatman-byo.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: https://github.com/wheatman/BYO (named in the paper; not cloned, not read)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 2–3, 6, reference list]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, chen-2023-compressgraph, dhulipala-2019-aspen, dhulipala-2022-pactrees, pandey-2021-terrace, wheatman-2024-cpma]
cited_by: []
---
**Problem and contract.** Measure what the graph *container* alone costs, with the
framework, algorithms, compiler and scheduler fixed. 27 containers (static CSR, compressed
CSR, Aspen, CPAM/PaC-trees, Terrace, SSTGraph, PMA/CPMA, DHB, std/Abseil sets) run the
same 10 GBBS algorithms (BFS, BC, Spanner, LDD, CC, ADS, k-core, coloring, MIS, PR;
Table 2) on 10 symmetrized, unweighted graphs up to 4.2 B edges (Table 3). In-memory only.
Separate test: batch-insert throughput (§6.6, Fig. 3).

**How it works.** A thin translation layer under GBBS. NeighborSet API: per-vertex set with
`map` and `size` (optional early-exit and parallel map, batch insert/delete); GraphContainer
API: `map_neighbors`, `num_vertices` (optional `degree`, `num_edges`, parallel and
early-exit maps) (§4.1–4.2). BYO keeps degrees when the container does not (§4.3). It adds
Terrace's "inline" trick (about 10 neighbours stored next to the vertex pointer; §4.1) to
every set container, and a bit-array dense frontier (§4.4). All compressed containers use
difference coding with byte codes (§3.1, last paragraph); "Compressed CSR" is that
Ligra+/GBBS byte format. Machine: 2 × Xeon Gold 6338, 64 cores / 128 threads, 1 TiB
(§6.2). 3 trials after 1 warm-up (§6.2).

**Results, with their conditions.** Table 5 (time normalized to uncompressed CSR, average
over 100 settings; bytes per edge min/avg/max over the graphs that report space):
- CSR 1.00; 4.1 / 5.1 / 10.6 B/edge. Compressed CSR 1.23 (95th 1.5, max 1.6);
  2.3 / 3.8 / 10.6 B/edge.
- Compressed CPAM 1.37 (max 1.9); 3.4 / 4.5 / 8.9. Compressed Aspen 1.44 (max 2.6);
  3.4 / 5.0 / 12.1. Compressed PMA, one array (CPMA) 1.31 (max 2.2); 3.1 / 5.6 / 17.7.
- Uncompressed dynamic: CPAM+inline 1.11, Aspen+inline 1.14, DHB 1.15, PMA 1.15,
  Terrace 1.20 (max 3.3; 9.3 / 17.7 / 47.8 B/edge), Abseil B-tree+inline 1.22 (max 2.6).
- "Compression does not help performance": compressed CSR, Aspen, PaC-trees and PMA are
  1.1–1.23× slower than their uncompressed versions (§6.5, "Effect of compression").
  Compressed structures use about 2× less space (§6.5, "Space usage").
- Bytes per edge vary 2–10× across graphs for one container; road (avg degree 2) is the
  worst case (§6.5).
- Batch inserts on Twitter (Fig. 3): the one-array PMA is 2–5× faster than the Abseil B-tree
  on large batches; Terrace is about 10× slower than the B-tree; CPAM+inline is 1.15× slower
  than the B-tree (§6.6).
What it counted: kernel time only, warm, all data in RAM. Left out: build/load time,
I/O, cold cache, NUMA placement, input vertex order (not stated; compression ratio depends
on it), weighted graphs, directed graphs, time-to-flat-snapshot for tree containers, and
any base-plus-delta (LSM, segment) container. No SIMD decoder (Stream VByte etc.) is tested.
Table 5's "max" bytes per edge is 10.6 for both CSR and compressed CSR; that looks like a
graph where the offsets dominate, but the paper does not say which graph.

**Limits.** Authors: billions of edges only; compression matters for feasibility at
hundreds of billions (§6.5, end). Ours: one 1 TiB machine with 64 cores and no memory
pressure, so the test cannot show the benefit of compression under a budget. The average
hides per-algorithm effects: Table 6 lists compressed CPAM fastest for k-core on RD and LJ.
Averages are of ratios over mixed graph sizes.

**Takeaways for Everygraph.**
- (c) static base plus segments. BYO is the cleanest evidence on what an updatable
  structure costs against a static array. The best compressed dynamic container is
  1.37/1.23 ≈ 1.11× slower and 4.5/3.8 ≈ 1.2× larger than compressed CSR (Table 5, ratios of
  averages). Uncompressed, the gap is 1.07–1.2×. So the gap is real but small. BYO does not
  test a static base with deltas. It supports this reading: a static compressed base is the
  fastest and smallest form, and a design that keeps nearly all edges in it and merges few
  small runs should stay near the static numbers. It does not prove that; the merge cost
  of k runs per neighbour list is untested. Where: m9-04 experiment (lj, orkut; base 90% +
  1% runs, PageRank and BFS on 1, 2, 4, 11 runs against compacted). Add compressed-CSR-
  versus-runs to that table so the result can be put next to Table 5.
- ADR 0004 (compressed default). BYO measures byte-code compression 1.1–1.23× *slower* in
  RAM (§6.5). Everygraph's Stream VByte with SIMD may differ, but the defensible reason for
  a compressed default is the memory budget, not speed. Cheapest test: lab run of PageRank
  and BFS on orkut, raw CSR tier against compressed, with no memory pressure, 16 threads.
- (a) container: says nothing. (b) property columns: says nothing (unweighted only).
- Determinism: says nothing.
- API: a minimal map + degree + num_edges API is 1.16× slower than the full API on CSR;
  early exit and parallel map matter on skewed graphs (Table 4). This supports a narrow
  `Source` trait with a parallel per-list map.

**Safe claims and do-not-claim.** Safe: "In one framework on one 64-core machine, the
fastest dynamic containers were 1.1–1.4× slower than CSR on 10 GBBS kernels, and byte-code
compression made each container 1.1–1.23× slower and about 2× smaller (BYO, Table 5,
§6.5)." Do not claim: that compression is slower in general (no SIMD codec, no memory
pressure); that base-plus-delta designs were tested; that the numbers hold for weighted
or directed graphs; any per-graph number from Table 5 (only aggregates are given).

**Citation leads.** CPMA (PPoPP 2024, carded: wheatman-2024-cpma); BP-CSR (HPEC 2024,
closed); DHB (SEA 2022); SSTGraph (BigData 2021); VCSR (CCGrid 2022); DGAP (SC 2023).
Citers: "Enabling Efficient Update on Rule-Based Compressed Graph" (PACMMOD 2026, closed
behind an anti-bot wall); DCSR (EDBT 2026); dynamic-graph survey (TKDE 2026).

**Decision proposed.** adopt as the reference numbers for m9-04 and for ADR 0004's
rationale (memory budget, not speed); no format change.
