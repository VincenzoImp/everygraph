---
id: wheatman-2024-byo
title: "BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers"
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9) 2024, pp. 2307–2320
doi: 10.14778/3665844.3665859
record: crossref:10.14778/3665844.3665859
fulltext: https://www.vldb.org/pvldb/vol17/p2307-wheatman.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-wheatman-byo.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: BYO on top of GBBS (not cloned)
read: full
read_parts: [all sections §1–§7, Tables 1–6, figure captions]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [dhulipala-2019-aspen, dhulipala-2022-pactrees, pandey-2021-terrace, wheatman-2023-cpma]
cited_by: []
---
**Problem and contract.** An apples-to-apples comparison of graph *containers*, not
systems: the same 10 GBBS algorithms over 20+ containers and 10 graphs, through one
small API.

**How it works.** BYO implements the Ligra/GBBS interface on top of a minimal container
API (a few neighbourhood operations), so any container plugs in; optimizations such as
"inline" small neighbour sets are made available to all (§1–§2).

**Results, with their conditions.** Dual Xeon Gold 6338, 64 cores, 128 hyper-threads,
1 TiB (setup). Over 100 settings (10 algorithms × 10 graphs), the specialized dynamic
containers (PaC-trees, Terrace, DHB, CPMA, SSTGraph, Aspen) are 1.11–1.44× slower than
CSR on average; an off-the-shelf B-tree with the inline optimization is 1.22× slower;
the best is a vector of uncompressed PaC-trees + inline at 1.11× (§6, Table 5 text).
A reduced API costs 1.16× (abstract). Compression halves space; bytes per edge vary 2–10×
across graphs for one container (§6).

**Limits.** In memory (1 TiB host); no out-of-core case; compares against uncompressed CSR; undirected, unweighted graphs only.

**Takeaways for Everygraph.**
- *Anti-echo correction.* With many threads and a common algorithm layer, the read cost
  of good dynamic containers is 1.1–1.4× of CSR, not the 2.4–11× of the single-threaded
  `su-2025-revisiting`. The case for immutable compressed runs in Everygraph must
  therefore rest on space (compression, out of core), determinism (byte-identical runs,
  canonical order) and batch appends — not on a large read-speed gap. Correct the
  earlier report's framing (sota-dynamic § 2.1) in the synthesis.
- *A container layer costs little, if it keeps early exit and parallel maps.* The layer
  itself costs about 1.05× (BYO vs GBBS) and one indirection per list about 1.07×; a
  reduced API without early exit and parallel per-list maps costs 1.16× on average and up
  to 3.1× (Table 4). Evidence for Everygraph's edge-map `Source` design: a multi-run
  source should keep both operations.
- *Compression is for fit, not for in-memory speed*: 1.1–1.23× slower in memory (§ 6.5).
  Everygraph's compressed runs must be justified by space and out-of-core reads.

**Safe claims and do-not-claim.** Safe: "In BYO (64 cores, GBBS algorithms), dynamic
containers ran 1.11–1.44× slower than CSR on average." Do not quote it against
compressed or out-of-core formats.

**Citation leads.** CPMA/F-Graph; SSTGraph; DHB; GBBS.

**Full read (2026-11-30, continuation round).** Every section was read (§ 1–§ 7, Tables 1–6 as text, Figures 2,
3 and 6 captions). Two points of the partial card were too loose and are corrected here:
(1) *What 1.16× measures.* It is the cost of a **reduced API on top of CSR** (only
`map_neighbors`, `num_vertices`, `degree`, `num_edges`) against the full API with
early-exit and parallel maps (Table 4). The worst case is 3.1× (LDD on Kron, no early
exit) and k-core on Twitter loses 1.8× without parallel map (§ 6.3). The cost of the
abstraction layer itself is smaller: BYO is within about 1.05× of GBBS (§ 6.4), and a
vector of vectors (one indirection per list) is 1.07× slower than CSR (§ 6.5,
"Advantages of GraphContainer API"). So the evidence for a multi-run `Source` is: the
layer costs about 1.05×, an extra indirection per list about 1.07×, **and** the source
must offer early exit and parallel per-list maps or skewed graphs lose up to 2–3×.
(2) *Compression costs time in memory.* Compressed CSR, Aspen, PaC-trees and PMA were
1.1–1.23× slower than their uncompressed versions, and the paper says so against earlier
claims of speed-ups from compression (§ 6.5, "Effect of compression"); compression is
"important for feasibility", and halves space. This measures in-memory runs on a 1 TiB,
64-core host; it says nothing about out-of-core reads, where Everygraph's case for
compression rests. New detail: the GAP gap is 1.6× on average but mostly CC (Afforest
vs union-find); 1.15× without CC (§ 6.4). Batch inserts: semi-sorted batches are fastest
for large batches; the batch-parallel PMA is 2–5× faster than an Abseil B-tree on large
batches (§ 6.6). All graphs undirected and unweighted; 3 trials plus a warm-up (§ 6.2).
Takeaway 1 (read cost 1.11–1.44×) stands. Takeaway 2 is narrowed as above.

**Decision proposed.** adopt as the corrected evidence on read cost.
