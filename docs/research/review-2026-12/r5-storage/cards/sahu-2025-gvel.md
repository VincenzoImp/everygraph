---
id: sahu-2025-gvel
title: "GVEL: Fast Graph Loading in Edgelist and Compressed Sparse Row (CSR) Formats"
authors: Subhajit Sahu, Kishore Kothapalli (published version); arXiv v5 read lists Subhajit Sahu alone
year: 2025
venue: Euro-Par 2024 Parallel Processing Workshops, LNCS, Springer, 2025, pp. 268–280 (not read); arXiv:2311.14650v5 (28 Jun 2024, read)
doi: 10.1007/978-3-031-90200-0_22
arxiv: 2311.14650
record: crossref:10.1007/978-3-031-90200-0_22; arxiv:2311.14650 (arXiv API, 2026-11-30: v5, journal_ref Euro-Par 2024 Workshops, LNCS 15385, pp. 268-280)
fulltext: https://arxiv.org/abs/2311.14650 (v5)
local: /home/tux/graphlab/papers/ingest-query/2023-sahu-gvel.pdf sha256:8de02c5b12983f7839b1ddb1de606dc2751b181c5e5f734f4ef7fcba8b19d50c
code: https://github.com/puzzlef/graph-csr-openmp @ 49f361bd306a496b9ed14787401aa259854cfc15 (MIT)
read: full
read_parts: [§1–6, Algorithms 1–2, Table 1, Figs. 1–9 (Figs. 5–8 read from a page render), main.cxx, inc/io.hxx:227–400, inc/_mman.hxx:25–35]
retrieved: 2026-11-30
area: r5-storage
cites: [gabert-2021-pigo]
cited_by: [koohiesfahani-2024-paragrapher]
---
**Problem and contract.** Read a Matrix Market / edge-list text file into per-thread edge
lists, then into one CSR in RAM, as fast as possible (§1, §4). 1-based ids are shifted to
0-based; no id dictionary (`N = max(rows, cols)` from the header, main.cxx:66). No sort, no
dedup, no validation beyond optional format checks, no output file. No memory budget.

**How it works.** `mmap(MAP_PRIVATE|MAP_NORESERVE)` + `madvise(MADV_WILLNEED)`
(_mman.hxx:30–32). One parse pass (Algorithm 1, io.hxx:227–260): the file is cut into
256 KiB blocks handed out with `schedule(dynamic)`; each thread appends to its own
source/target arrays and does `omp atomic ++degrees[t mod 4][u]`. CSR (Algorithm 2,
io.hxx:319–400): exclusive scan per partition, scatter into 4 partition CSRs with
`atomic capture` on per-partition cursors, sum the 4 degree arrays, global scan, then copy
each node's 4 partition slices into the global CSR (`schedule(dynamic, 2048)`). The "4
partitions" (t mod 4) cut atomic contention on hubs; Fig. 4 shows 4 is best and §4.2.4
gives 2.9× over one shared CSR. Custom integer parser; making the `weighted` flag a
template parameter gave 40–50% (§4.1.6, attributed to code-cache fit, not measured).

**Results, with their conditions.** Machine (§5.1): 2× Xeon Gold 6226R (2 × 16 cores,
2.9 GHz), 512 GB RAM, 12 × 10k-rpm SAS HDDs behind a MegaRAID SAS-3 3008, CentOS 8,
GCC 8.5; 64 threads (main.cxx `MAX_THREADS 64`); mean of 5 runs. Graphs from SuiteSparse
(Table 1).
- Edge-list read: 1.9 B edges/s on sk-2005 (1.95 B edges, 33 GB) (§5.3; Fig. 8 ~1.03 s).
  33 GB/s cannot come from 12 HDDs (≤ 12 × 241 MB/s ≈ 2.9 GB/s), so the file was in the
  page cache (our arithmetic; the paper does not state cache state).
- CSR read (edge list + CSR): sk-2005 ~4.3 s (≈ 450 M edges/s), com-Orkut ~0.48 s,
  com-LiveJournal ~0.12 s (Fig. 8, read from the render). On average 1.8× PIGO, 78× Hornet,
  112× Gunrock (Fig. 5–6); 2.6× PIGO for the edge-list read alone (Fig. 7). PIGO on sk-2005:
  ~2.6 s edge list, ~8 s CSR (Figs. 7, 6).
- Scaling: 25.0× (edge list) and 13.9× (CSR) at 32 threads over 1 thread; 27.2× and
  16.4× at 64 (§5.4, Fig. 9).
- **What is counted:** the timed region (main.cxx:88–91) excludes `mmap`, the header
  parse and all allocations; it includes page faults on the mapped file. The benchmark sets
  `symmetric = false` ("We don't want the reverse edges", main.cxx:87), so for the
  symmetric SNAP graphs (com-Orkut, com-LiveJournal; stored as one triangle in SuiteSparse)
  GVEL also loads only half the entries — the same thing §5.2 holds against PIGO.
- **Determinism:** none. Edge-list order depends on dynamic block assignment; CSR list order
  depends on atomics. Lists are not sorted or deduplicated.
- **Memory:** main.cxx:75–84 reserves source and target arrays of `size` entries for *each*
  of 64 threads (plus 4 partition arrays), relying on lazy `MAP_NORESERVE`-style
  overcommit; §1 says untouched pages are not mapped. Touched: about 8 B/edge of
  per-thread lists + 4 B/edge partition targets + 4 B/edge final targets + 4 × (n+1) ×
  (4+8) B of degrees and offsets. No figure in the paper.

**Limits.** Technical report quality: one machine, warm cache implied, no table of raw
times, no error bars, numbers only in bar charts. Speed-ups mix PIGO's and GVEL's
choices on symmetric inputs (see above). Virtual over-reservation of 2 × 64 × M entries
would fail under `vm.overcommit_memory=2` or a hard budget. The published Euro-Par
chapter (two authors) was not read; it may differ from v5.

**Takeaways for Everygraph.**
- Issue m2-08 (no-spill path): GVEL is the closer precedent to its pass 1 (degree count
  while parsing). Its per-thread edge lists are what m2-08 avoids by parsing twice; GVEL
  pays 8 B/edge of RAM for one parse. Under Everygraph's budget that is a planner choice:
  one parse + 8 B/edge buffered rows, or two parses + no buffer. Worth one A/B line in
  m3-22's Step 0 (Friendster at 32 GB: buffered rows fit; at 8 GB they do not).
- Contention: GVEL's "t mod 4" degree/cursor copies address hub contention for atomic
  scatters. Everygraph's `par::scatter` (m2-28) already gives each block its own range by
  a per-(block, bucket) prefix sum, with no atomics; GVEL adds nothing there, and its
  output order is not deterministic.
- Rates against ADR 0026 (not like with like: GVEL 64 threads on 32 cores, ours 32
  threads on 16 cores; GVEL bar values read from a chart, about ±10%). GVEL CSR of
  com-Orkut, 117 M entries unsorted, in RAM: ~0.48 s (≈ 244 M entries/s). Everygraph
  orkut: 0.781 s median for 117.2 M rows → 234 M entries, id-mapped, sorted,
  deduplicated, validated, persisted (ADR 0026 table): 150 M rows/s, 300 M entries/s.
  Per row ours is ~1.6× slower; per stored entry ~1.2× faster. lj: GVEL ~0.12 s
  (≈ 290 M rows/s) vs ours 0.386 s (90 M rows/s, 180 M entries/s): ~3.2× slower per row,
  ~1.6× per entry. Friendster not measured by GVEL; sk-2005 at
  ~450 M edges/s (64 threads, warm, unsorted) is the ceiling for an in-RAM unsorted CSR on
  that class of machine — about 7× our sustained 62 M rows/s, which is drive-bound.
- Pure Rust: no crate (crates.io search "gvel", 2026-11-30: no match). MIT code; restate,
  do not copy.

**Safe claims and do-not-claim.** Safe: "GVEL parses a 33 GB edge list at 1.9 B edges/s on
2×16 cores with the file in page cache and builds an unsorted CSR of 1.95 B edges in about
4.3 s (arXiv v5, §5.3, Fig. 8)." Do not claim: an HDD read rate (the data came from page
cache); sorted or deduplicated output; the 1.8× over PIGO as a like-for-like figure on
symmetric graphs; anything from the published chapter.

**Citation leads.** Citer: ParaGrapher (carded). Note for the coordinator: the
graphbrew-2026 card points to this PDF as "GVE-Leiden"; GVE-Leiden is a different Sahu
report (arXiv 2312.13936, not checked here). Sahu's other loaders/builders in puzzlef
(e.g. dynamic CSR updates) were not chased.

**Decision proposed.** experiment (small): add "single parse with per-thread row buffers"
as an arm of m3-22's Step 0 A/B where the buffer fits the budget; otherwise monitor.
