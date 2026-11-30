---
id: macko-2015-llama
title: "LLAMA: Efficient graph analytics using Large Multiversioned Arrays"
authors: Peter Macko, Virendra J. Marathe, Daniel W. Margo, Margo I. Seltzer
year: 2015
venue: ICDE 2015
doi: 10.1109/ICDE.2015.7113298
record: crossref:10.1109/icde.2015.7113298; s2:c96bc5bc307d802f8dc6d1abb2ded9f2fc60109c (openAccessPdf CLOSED)
fulltext: none open (paper); code read instead
local: /home/tux/graphlab/scratch/competitors/llama (code, no PDF)
code: https://github.com/goatdb/llama @ cbc97393442d810d68cf9f92f238d9424586b45d (BSD-style, Harvard College and Oracle Labs, 2014)
read: code
read_parts: [README.txt, llama/include/llama/ll_mlcsr_helpers.h (edge and value encodings), ll_mlcsr_sp.h (multi-level CSR base: per-level vertex and edge tables, deletions), ll_mlcsr_graph.h (level creation, out/in edge translation)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph, su-2025-revisiting, dhulipala-2019-aspen]
---
**Problem and contract.** A mutable graph built on CSR that stays close to static CSR
speed in memory and works out of memory, with every batch of updates kept as a
read-only snapshot (README §0).

**How it works (from the code).** A multi-level CSR: each level (snapshot) has its own
vertex table (copy-on-write pages: node id → start of its adjacency fragment) and edge
table; a node's adjacency is a chain of fragments across levels (continuations).
Edge ids encode `(level, index)` (`LL_EDGE_CREATE`, ll_mlcsr_helpers.h:77). With
`LL_DELETIONS`, each edge value carries a "max visible level", and an edge is deleted for
snapshots at or above it — a deletion vector inside the edge record
(ll_mlcsr_helpers.h:95–107). Variants: in memory, persistent, and a single-level CSR for
comparison. The README says the persistent variant with deletions is "currently broken";
LSMGraph reports that LLAMA "cannot handle deletion operations correctly"
(`yu-2024-lsmgraph` §5.2). Writes go to a separate write-optimized store, then become
a new level.

**Results, with their conditions.** Not available: the paper is closed. Through others:
Aspen is 2.8–15.1× faster than LLAMA (`dhulipala-2019-aspen` §1); LSMGraph 3.1× on
analytics and LLAMA uses 4.2× LSMGraph's space (`yu-2024-lsmgraph`, introduction and
§5.4, 24%).

**Limits.** Reads walk fragment chains across levels; space grows with snapshots;
deletions are fragile in the released code.

**Takeaways for Everygraph.**
- *Positional edge ids that embed the run* (`(level, index)`) change meaning when runs
  merge. Everygraph must not make edge ids depend on run position: assign them once per
  append and copy them on merge (see `iceberg-2026-spec`, synthesis R3).
- *A deletion as "visible until version k"* in the edge record is the version-time
  analogue of an event's time; it is another form of retraction to compare with negative
  events and deletion bitmaps when m9-04 designs retractions.

**Safe claims and do-not-claim.** Safe: "LLAMA stores each batch as a CSR level and
chains a node's fragments across levels (code)." Do not cite the ICDE paper's numbers:
not read.

**Citation leads.** Macko's PhD thesis (Harvard 2015) — may be open on DASH; LSMGraph;
GraphOne.

**Decision proposed.** reject as a design; record in missing.md (paper closed).
