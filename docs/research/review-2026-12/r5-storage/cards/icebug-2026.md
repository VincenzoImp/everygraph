---
id: icebug-2026
title: Icebug — NetworKit fork with a read-only graph over Arrow CSR arrays (GraphR)
authors: Ladybug Memory (fork of NetworKit; NetworKit contributors)
year: 2026
venue: software (GitHub, PyPI `icebug`)
record: none (software)
fulltext: https://github.com/Ladybug-Memory/icebug
local: /home/tux/graphlab/scratch/competitors/icebug (clone made by r6-systems)
code: https://github.com/Ladybug-Memory/icebug @ 3299989df9ec954285dffcfc90483fc2ce58bd0d, 2026-11-19 (MIT, License.txt)
read: code
read_parts: [README.md, docs/ICEBUG_DESIGN.md, include/networkit/graph/GraphR.hpp:30-120 and 295-330, networkit/cpp/graph/GraphR.cpp:1-75 and 140-175, networkit/graph.pyx:144-200 and 316-430]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** Run NetworKit's algorithms on a graph whose adjacency is held by
someone else, as Apache Arrow arrays, without building NetworKit's own vector-of-vectors
graph. The graph is immutable. Undirected graphs store each edge in both lists.

**How it works.** `GraphR` (`GraphR.hpp:41`) holds `std::shared_ptr<arrow::UInt64Array>`
for `indices` and `indptr` (out, and in for directed graphs) and optional
`arrow::DoubleArray` weights. A neighbour range is a pointer pair into
`indices->raw_values()` (`GraphR.hpp:51-65`): kernels read the Arrow buffer directly; the
iteration methods are templates, so there is no virtual call per edge
(`GraphR.hpp:117-205`). Edge lookup bisects the list (`GraphR.cpp:58-75`), because the class
declares `alwaysSortedNeighborhoods = true` (`GraphR.hpp:72`). The Python entry
`Graph.fromCSR` takes pyarrow arrays through the Arrow C data interface and keeps them alive
in a registry (`graph.pyx:144-200`, `ICEBUG_DESIGN.md` "Memory Management"). A higher-level
`fromIcebugMemGraph` picks the columns of an `IcebugMemGraph` (`graph.pyx:316-430`).

**What is true zero-copy and what is not** (code read, not run):
- Zero-copy only when each array is already one `uint64` chunk. Any other integer type is
  cast and multi-chunk columns are combined (`graph.pyx:322-324`, `:416-419`): a copy.
  A non-`UInt64Array` input to `fromCSR` is rebuilt with `pa.array(…, type=pa.uint64())`.
- Ids and offsets are 8 bytes each. The adjacency therefore costs 64 bits per entry,
  against Everygraph's raw tier at 32 (u32 targets) and codec 0 at 16–23.
- The constructor checks only lengths (`GraphR.cpp:24-45`). It does not check that offsets
  increase, that targets are below `n`, that lists are sorted (although lookups bisect on
  that assumption), that there are no duplicates, nor that an "undirected" input is
  symmetric. `m` is `indices.length / 2` for undirected input (`GraphR.cpp:27-28`). A bad
  offset or target is an out-of-bounds read in C++.

**Results, with their conditions.** The README claims "5x more CPU and 5x more memory
efficient when using columnar memory such as Apache Arrow"; the design note says CSR takes
"~40-50% less memory" than the vector form. Neither gives a measurement, a graph, or a
machine. No benchmark of GraphR against NetworKit's own `Graph` was found in the files read.
The r6-systems area owns the performance comparison.

**Limits.** No validation (above). 8-byte ids double the memory of a u32 CSR. Attribute
maps and edge ids are not supported on `GraphR` (`GraphR.cpp:138-142`). The in-memory
graph is plain CSR: no compression, no out-of-core regime.

**Takeaways for Everygraph.**
- *Interop target (m6-03).* The Icebug-memory layout is "two Arrow `uint64` arrays". To lend
  our graph to Icebug zero-copy, the raw tier would have to hold `u64` targets (8 B per
  entry; Friendster 28.9 GB, arithmetic). Lending our `u32` raw tier costs a widening copy
  of 8 B per entry, or Icebug must accept `uint32`. Cheapest test: export lj as
  `uint64` Arrow, call `nk.graph.Graph.fromCSR`, check that the buffer address is ours.
- *Consuming Icebug-memory in Everygraph.* Our `Csr<'a>` source borrows `&[u64]` offsets and
  `&[u32]` targets (`crates/everygraph-kernels/src/edge_map/source.rs:258-290`) and checks
  them in one parallel pass. Icebug's `uint64` indices cannot be borrowed as `&[u32]`: it is a
  narrowing copy (read 8, write 4 bytes per entry) or a second `Csr64` source. Both are
  cheap next to any kernel, but the copy doubles peak memory while the Arrow arrays live.
- *Validation is our advantage, not our cost.* Our `Csr::new` checks offsets and ranges; it
  does not check order or duplicates. A borrowed external CSR needs those checks too
  (graph-semantics: lists are strictly increasing pairs), plus a symmetry check for
  undirected input (see the synthesis: a multiset hash makes it one streaming pass).
- *Licence:* MIT; reading only.

**Safe claims and do-not-claim.** Citable from the code (commit 3299989): `GraphR` reads
uint64 Arrow `indices` and `indptr` buffers directly; non-uint64 or multi-chunk input is
cast or combined, which is a copy (`graph.pyx:322-324`, `:416-419`); the constructor checks
only lengths (`GraphR.cpp:24-45`). Do not claim: the README's "5x" CPU and memory figures
(no measurement found), or any speed comparison with NetworKit's own graph.

**Citation leads.** NetworKit papers (r6-systems owns them); the r6 card
on Icebug performance.

**Decision proposed.** monitor (as a competitor: r6) and experiment (as an interop target:
one zero-copy round trip in m6-03's acceptance). Do not adopt `u64` targets in our raw tier
for this: it doubles the tier's memory.
