---
id: su-2025-revisiting
title: Revisiting the Design of In-Memory Dynamic Graph Storage
authors: Jixian Su, Chiyu Hao, Shixuan Sun, Hao Zhang, Sen Gao, Jiaxin Jiang, Yao Chen, Chenyi Zhang, Bingsheng He, Minyi Guo
year: 2025
venue: Proceedings of the ACM on Management of Data 3(1) (SIGMOD 2025), Article 70
doi: 10.1145/3709720
arxiv: 2502.10959
record: crossref:10.1145/3709720
fulltext: https://arxiv.org/abs/2502.10959v1 (full version with appendix)
local: /home/tux/graphlab/papers/dynamic/2025-su-revisiting-dgs.pdf sha256:7eb807b94f4d683732cd46d8cebbd71fda1818f4f3576185f2393a5c7a4feeb4
code: https://github.com/SJTU-Liquid/DynamicGraphStorage (not cloned)
read: full
read_parts: [§§1-8, Tables 1-9, Tables 14-15 (appendix), Figs. 1-8, 19-21; Figs. 9-18 read for captions and text only]
retrieved: 2026-11-30
area: r5-storage
cites: [fuchs-2022-sortledton, shun-2015-ligraplus]
cited_by: []
---
**Problem and contract.** An experimental study of in-memory dynamic graph stores (DGS)
that serve concurrent reads and single-edge writes with serializable isolation: LiveGraph,
Sortledton, Teseo, Aspen, LLAMA (Table 2). It splits each design into a vertex index, a
neighbour index and a concurrency scheme, re-implements the parts in one C++ framework
(about 7,800 lines, §5), and compares them with two static baselines, CSR and a sorted
adjacency list (AdjLst). No store in the study persists to disk.

**How it works.** A cost model T = T_CC + sum(alpha_p T_p) over the primitive operators
(Eq. 1, §3.2). Fine-grained stores keep a version per neighbour: element size 3 words
(id, timestamp, pointer) against 1 word for Aspen's coarse snapshots (§4.2, "Space").
Segmented neighbour sets use blocks of |B| = 256 (§5.1). Aspen keeps blocks delta-coded with
byte codes (§4.1.4).

**Results, with their conditions.** AMD EPYC 7543, 32 cores, 128 GB; g++ 10.5 -O3 (§5).
Analytics are run single-threaded (§5.2, "Workload Executor").
- Analytics, single thread, no concurrency control (Table 5, p. 17): CSR is 1.2x to 53.7x
  faster than the best segmented store per case. PR on lj: CSR 4.66 s, AdjLst 9.00 s,
  Teseo 13.19 s, Sortledton with adaptive index 13.06 s, Aspen flattened 13.72 s.
- Memory, OS resident set (Table 9, p. 23): lj (4.8 M nodes, 42.8 M edges, Table 3) CSR
  0.67 GB, Aspen 3.58 GB, Sortledton with versions 4.31 GB, LiveGraph 6.24 GB, Teseo
  30.98 GB. Abstract: Aspen 3.3-10.8x CSR; best fine-grained store 4.1-8.9x CSR. Teseo runs
  out of memory on ldbc, tw and nft. Friendster-size graphs were dropped because the stores
  "frequently run out of memory" (§5.2).
- Batches (Fig. 19): coarse snapshots (Aspen) win above batch size 2^8; fine-grained
  locking collapses as batches grow (§6.3).
What it counted and left out: CSR here is uncompressed, with ids "assumed 8 bytes" for the
synthetic sets (§5.2); the CSR memory is a process RSS, not a byte count. No compressed
static store (Ligra+, WebGraph) is measured. No LSM-style base-plus-runs store is in the
study. Graphs at most 265 M edges. Analytics single-threaded, so the parallel scan
bandwidth gap (Table 8) is measured only for micro-operations.

**Limits.** Authors: re-implementations (Teseo gets one PMA leaf per vertex and so more
memory than the original, Table 14); labels and properties are out of scope (§7). Ours: the
"CSR" baseline is a raw u64 CSR, so every ratio understates the gap to a compressed base.
The study covers in-memory mutable stores only; it does not test a design where the
mutable part is small and the base is immutable.

**Takeaways for Everygraph.**
(a) Container: says nothing (no files). (b) Property columns: says nothing; it names
columnar property storage as open work (§7). (c) Base plus segments: this is the strongest
recent evidence that a mutable per-neighbour store costs 3-11x the memory of a raw CSR
and 1.2-54x its analytics time (Tables 5, 9). It supports the m9-04 design: keep the base
static and compressed, put changes in small immutable runs, and version whole runs, not
neighbours (the authors' own "coarse-grained version" direction, §8). Coarse versions are
also the only kind that "can be effectively combined with data compression" (§4.2).
Where: m9-04 "why" paragraph and `docs/research/sota-dynamic.md`. Cost: none now.
Cheapest falsifiable test: the m9-04 experiment already planned (base 90% + runs of 1%,
PR and BFS on 1-11 runs against compacted) measures the run-count penalty that this study
did not.

**Safe claims and do-not-claim.** Safe: "in one framework on 8 graphs up to 265 M edges,
dynamic in-memory stores used 3.3-11x the resident memory of an uncompressed CSR and ran
single-threaded PageRank and triangle counting 1.2-54x slower (Su et al. 2025, Tables 5
and 9)". Do not claim the ratios against a compressed CSR, against multi-threaded
analytics, or for billion-edge graphs (not run). Do not cite it about persistence.

**Citation leads.** Teseo (De Leo, Boncz, PVLDB 14(6) 2021); Aspen (Dhulipala et al.,
PLDI 2019) for compressed C-trees with snapshots; Terrace (SIGMOD 2021); LiveGraph (PVLDB
2020); A+ indexes (Mhedhbi et al. 2021) for property layout next to adjacency; citers of
this paper in 2025-2026 (not chased: OpenAlex budget spent; pending).

**Decision proposed.** adopt as evidence for m9-04 (static compressed base + coarse
immutable runs; no per-edge versions). No code change.
